use super::{
    err, id, now,
    wire::{frame, read_frame, Call},
    Desk, PeerHub, Result,
};
use iroh::{
    endpoint::{presets, RecvStream, SendStream},
    Endpoint, EndpointAddr, EndpointId, RelayMode,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    net::{IpAddr, SocketAddr},
    path::PathBuf,
    time::Duration,
};
use tokio::time::{sleep, timeout};

const ALPN: &[u8] = b"lannook/paired-desktop/1";
const INVITE_SECS: u64 = 300;
const REVIEW_SECS: u64 = 90;

#[derive(Serialize, Deserialize)]
struct Hello {
    version: u8,
    alias: String,
    invitation: String,
}
#[derive(Serialize, Deserialize)]
struct Approval {
    allow: bool,
}

fn valid_alias(value: &str) -> Result<()> {
    if value.trim().is_empty()
        || value.chars().count() > 48
        || value
            .chars()
            .any(|c| c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
    {
        return Err("Use a device name of 1 to 48 characters".into());
    }
    Ok(())
}

fn private(addr: SocketAddr, allow_loop: bool) -> bool {
    if addr.port() == 0 {
        return false;
    }
    match addr.ip() {
        IpAddr::V4(ip) => ip.is_private() || (allow_loop && ip.is_loopback()),
        IpAddr::V6(ip) => ip.is_unique_local() || (allow_loop && ip.is_loopback()),
    }
}

fn make_ticket(ep: &Endpoint, key: &str, internet: bool, local_only: bool) -> Result<String> {
    let suffix = if internet {
        String::new()
    } else {
        let mut addrs: Vec<_> = ep
            .addr()
            .ip_addrs()
            .copied()
            .filter(|addr| private(*addr, local_only))
            .take(12)
            .collect();
        if local_only {
            addrs = ep
                .bound_sockets()
                .into_iter()
                .filter(|a| a.ip().is_loopback())
                .collect();
        }
        if addrs.is_empty() {
            return Err("No private network address available".into());
        }
        addrs
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    };
    Ok(format!(
        "LN1.{}.{}.{}.{}",
        if internet { "R" } else { "L" },
        ep.id(),
        key,
        suffix
    ))
}

fn parse_ticket(raw: &str, internet: bool, local_only: bool) -> Result<(EndpointAddr, String)> {
    if raw.len() > 1400 {
        return Err("Invalid invitation".into());
    }
    let data: Vec<_> = raw.trim().splitn(5, '.').collect();
    if data.len() != 5
        || data[0] != "LN1"
        || data[1] != if internet { "R" } else { "L" }
        || data[3].len() != 32
        || !data[3].bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err("Check invitation and network mode".into());
    }
    let endpoint: EndpointId = data[2].parse().map_err(|_| "Invalid endpoint")?;
    let mut addr = EndpointAddr::new(endpoint);
    if !internet {
        if data[4].split(',').count() > 12 {
            return Err("Invalid invitation".into());
        }
        for raw in data[4].split(',') {
            let ip: SocketAddr = raw.parse().map_err(|_| "Invalid private address")?;
            if !private(ip, local_only) {
                return Err("Only local addresses are accepted in LAN mode".into());
            }
            addr = addr.with_ip_addr(ip);
        }
    } else if !data[4].is_empty() {
        return Err("Unexpected addresses in invitation".into());
    }
    Ok((addr, data[3].into()))
}

fn compare_code(a: EndpointId, b: EndpointId, key: &str) -> String {
    // A human comparison code, not an authentication secret. Iroh verifies
    // both endpoint identities at the QUIC layer.
    let mut parties = [a.to_string(), b.to_string()];
    parties.sort();
    let digest = Sha256::digest(format!("lannook-1|{}|{}|{}", parties[0], parties[1], key));
    let n = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]);
    format!("{:06}", n % 1_000_000)
}

impl PeerHub {
    pub(super) fn begin(
        &self,
        old: u64,
        alias: String,
        internet: bool,
        invite: Option<String>,
        root: PathBuf,
        local_only: bool,
    ) -> Result<()> {
        valid_alias(&alias)?;
        if internet && local_only {
            return Err("Invalid endpoint mode".into());
        }
        let peer = invite
            .map(|value| parse_ticket(&value, internet, local_only))
            .transpose()?;
        let g = {
            let mut d = self.session(old)?;
            if !matches!(d.phase, "idle" | "ended") {
                return Err("Close the current connection first".into());
            }
            let generation = old.wrapping_add(1);
            *d = Desk {
                alias: alias.trim().into(),
                internet,
                phase: "starting",
                root,
                generation,
                ..Default::default()
            };
            generation
        };
        let hub = self.clone();
        tokio::spawn(async move {
            let result = hub.run(g, internet, peer, local_only).await;
            hub.end(
                g,
                Some(result.err().unwrap_or_else(|| "Connection closed".into())),
            );
        });
        Ok(())
    }

    async fn run(
        &self,
        g: u64,
        internet: bool,
        peer: Option<(EndpointAddr, String)>,
        local_only: bool,
    ) -> Result<()> {
        let mut builder = if internet {
            Endpoint::builder(presets::N0)
        } else {
            Endpoint::builder(presets::Minimal)
                .relay_mode(RelayMode::Disabled)
                .clear_address_lookup()
        };
        if local_only {
            builder = builder
                .clear_ip_transports()
                .bind_addr("127.0.0.1:0")
                .map_err(err)?;
        }
        let ep = builder
            .alpns(vec![ALPN.to_vec()])
            .bind()
            .await
            .map_err(err)?;
        self.session(g)?.endpoint = Some(ep.clone());
        if internet && peer.is_none() {
            timeout(Duration::from_secs(22), ep.online())
                .await
                .map_err(|_| "Rendezvous network unavailable")?;
        }
        let alias = self.session(g)?.alias.clone();
        let (conn, send, recv, partner, key) = if let Some((addr, key)) = peer {
            self.session(g)?.phase = "connecting";
            let conn = timeout(Duration::from_secs(30), ep.connect(addr, ALPN))
                .await
                .map_err(|_| "Pairing timed out")?
                .map_err(err)?;
            let (mut send, mut recv) = conn.open_bi().await.map_err(err)?;
            frame(
                &mut send,
                &Hello {
                    alias,
                    invitation: key.clone(),
                    version: 1,
                },
            )
            .await?;
            let info: Hello = timeout(Duration::from_secs(12), read_frame(&mut recv, 1024))
                .await
                .map_err(|_| "No reply from peer")??;
            valid_alias(&info.alias)?;
            if info.version != 1 {
                return Err("Unsupported peer version".into());
            }
            (conn, send, recv, info.alias, key)
        } else {
            let key = id();
            let ticket = make_ticket(&ep, &key, internet, local_only)?;
            {
                let mut d = self.session(g)?;
                d.phase = "inviting";
                d.invite = ticket;
                d.expires = now() + INVITE_SECS * 1000;
            }
            let (conn, mut send, recv, info) = timeout(Duration::from_secs(INVITE_SECS), async {
                loop {
                    let incoming = ep.accept().await.ok_or("Invitation withdrawn")?;
                    let candidate = timeout(Duration::from_secs(5), async {
                        let conn = incoming.await.map_err(err)?;
                        let (send, mut recv) = conn.accept_bi().await.map_err(err)?;
                        let hello: Hello = read_frame(&mut recv, 1024).await?;
                        if hello.version != 1
                            || hello.invitation != key
                            || valid_alias(&hello.alias).is_err()
                        {
                            conn.close(1u32.into(), b"invalid invitation");
                            return Err("Invalid invitation".to_owned());
                        }
                        Ok::<_, String>((conn, send, recv, hello))
                    })
                    .await;
                    if let Ok(Ok(value)) = candidate {
                        return Ok::<_, String>(value);
                    }
                }
            })
            .await
            .map_err(|_| "Invitation expired")??;
            frame(
                &mut send,
                &Hello {
                    version: 1,
                    invitation: String::new(),
                    alias,
                },
            )
            .await?;
            (conn, send, recv, info.alias, key)
        };
        let code = compare_code(ep.id(), conn.remote_id(), &key);
        let (decide, decision) = tokio::sync::oneshot::channel();
        {
            let mut d = self.session(g)?;
            d.invite.clear();
            d.partner = partner;
            d.phase = "review";
            d.confirmation = code;
            d.connection = Some(conn.clone());
            d.decision = Some(decide);
            d.expires = now() + REVIEW_SECS * 1000;
        }
        tokio::select! {
            _=conn.closed()=>return Err("The other device left".into()),
            outcome=timeout(Duration::from_secs(REVIEW_SECS),confirm_both(send,recv,decision))=>{
                outcome.map_err(|_|"Confirmation expired")??;
            }
        }
        {
            let mut d = self.session(g)?;
            d.phase = "ready";
            d.expires = 0;
            d.confirmation.clear();
        }
        let hub = self.clone();
        let heartbeat = async move {
            loop {
                sleep(Duration::from_secs(4)).await;
                let reply = hub.rpc(g, Call::Ping).await?;
                hub.update_remote(g, serde_json::from_value(reply).map_err(err)?)?;
            }
            #[allow(unreachable_code)]
            Ok::<(), String>(())
        };
        tokio::select! {
            closed=conn.closed()=>Err(format!("Connection closed: {closed}")),
            result=self.serve(g,conn.clone())=>result,
            result=heartbeat=>result,
        }
    }
}

async fn confirm_both(
    mut send: SendStream,
    mut recv: RecvStream,
    choice: tokio::sync::oneshot::Receiver<bool>,
) -> Result<()> {
    let local = async {
        let allow = choice.await.unwrap_or(false);
        frame(&mut send, &Approval { allow }).await?;
        send.finish().map_err(err)?;
        if !allow {
            return Err("Connection declined".into());
        }
        Ok::<(), String>(())
    };
    let remote = async {
        let choice: Approval = read_frame(&mut recv, 256).await?;
        if !choice.allow {
            return Err("Connection declined by peer".into());
        }
        Ok::<(), String>(())
    };
    tokio::try_join!(local, remote)?;
    Ok(())
}
