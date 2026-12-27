//! All peer requests are typed, size bounded and evaluated against this session's grants.
//! Only serialized metadata and file bytes cross the channel, never an OS path.
use super::{disk, err, Features, FileInfo, PeerHub, Result};
use iroh::endpoint::{Connection, RecvStream, SendStream};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs::File, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncSeekExt},
    time::timeout,
};

const META_LIMIT: usize = 384 * 1024;
const LIST_LIMIT: usize = 6 * 1024 * 1024;
const BLOCK: usize = 192 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(25);

#[derive(Serialize, Deserialize)]
#[serde(tag = "op", deny_unknown_fields, rename_all = "camelCase")]
pub(super) enum Call {
    Ping,
    Capabilities {
        local: Features,
    },
    Offer {
        id: String,
        files: Vec<FileInfo>,
        clipboard: bool,
    },
    Withdraw {
        id: String,
    },
    Receipt {
        id: String,
        ok: bool,
    },
    List {
        share: String,
        path: String,
    },
    Stat {
        share: String,
        path: String,
    },
    Read {
        share: String,
        path: String,
        revision: String,
        offset: u64,
        length: Option<u64>,
    },
    Pull {
        id: String,
        index: usize,
    },
    Save {
        share: String,
        path: String,
        revision: String,
        digest: Option<String>,
        size: usize,
    },
}

#[derive(Serialize, Deserialize)]
struct Reply {
    data: Option<Value>,
    error: Option<String>,
}

pub(super) async fn frame<T: Serialize>(out: &mut SendStream, value: &T) -> Result<()> {
    let bytes = serde_json::to_vec(value).map_err(err)?;
    if bytes.len() > LIST_LIMIT {
        return Err("Metadata exceeds the session limit".into());
    }
    out.write_all(&(bytes.len() as u32).to_be_bytes())
        .await
        .map_err(err)?;
    out.write_all(&bytes).await.map_err(err)
}
pub(super) async fn read_frame<T: DeserializeOwned>(
    input: &mut RecvStream,
    limit: usize,
) -> Result<T> {
    let mut header = [0u8; 4];
    input.read_exact(&mut header).await.map_err(err)?;
    let len = u32::from_be_bytes(header) as usize;
    if len > limit || len == 0 {
        return Err("Invalid frame size".into());
    }
    let mut body = vec![0u8; len];
    input.read_exact(&mut body).await.map_err(err)?;
    serde_json::from_slice(&body).map_err(err)
}

struct StreamSource {
    file: File,
    offset: u64,
    len: u64,
    share: Option<disk::Share>,
    job: Option<(String, usize)>,
}
enum Response {
    Meta(Value),
    Bytes(StreamSource),
}
impl PeerHub {
    pub(super) fn update_remote(&self, g: u64, remote: Features) -> Result<()> {
        if let Some(name) = &remote.folder {
            disk::leaf(name)?;
        }
        if remote
            .share_id
            .as_ref()
            .is_some_and(|value| !super::exchange::valid_id(value))
            || remote.folder.is_some() != remote.share_id.is_some()
        {
            return Err("Invalid shared folder".into());
        }
        let mut desk = self.session(g)?;
        if desk.remote.version >= remote.version {
            return Ok(());
        }
        if desk.remote.clipboard != remote.clipboard {
            desk.clipboard_baseline = self.board_version();
            desk.last_clipboard.clear();
            if !remote.clipboard {
                for r in &mut desk.receipts {
                    if r.via == "clipboard" && r.active() {
                        r.status = "cancelled".into();
                        r.paths.clear();
                    }
                }
            }
        }
        if desk.remote.share_id != remote.share_id || desk.remote.editable != remote.editable {
            desk.drive.take();
        }
        desk.remote = remote;
        Ok(())
    }

    pub(super) async fn serve(&self, g: u64, conn: Connection) -> Result<()> {
        loop {
            let (mut send, mut recv) = conn.accept_bi().await.map_err(err)?;
            let Ok(slot) = self.requests.clone().try_acquire_owned() else {
                drop(send);
                drop(recv);
                continue;
            };
            let hub = self.clone();
            tokio::spawn(async move {
                let _slot = slot;
                let reply = timeout(REQUEST_TIMEOUT, async {
                    let request = read_frame::<Call>(&mut recv, META_LIMIT).await?;
                    hub.process(g, request, &mut recv).await
                })
                .await;
                let response = match reply {
                    Ok(Ok(Response::Bytes(source))) => {
                        let _ = hub.stream(g, &mut send, source).await;
                        let _ = send.finish();
                        return;
                    }
                    Ok(Ok(Response::Meta(data))) => Reply {
                        data: Some(data),
                        error: None,
                    },
                    Ok(Err(message)) => {
                        // Keep host-specific IO paths and platform diagnostics off the wire.
                        let public = if message.starts_with("File changed") {
                            "File changed. Reload before saving."
                        } else if message.starts_with("Too many") {
                            "Too many outstanding transfers"
                        } else if message.starts_with("Share has") {
                            "Share has ended"
                        } else if message.starts_with("Open a smaller") {
                            "Folder contains more than 5000 items"
                        } else {
                            "Request is unavailable or no longer permitted"
                        };
                        Reply {
                            data: None,
                            error: Some(public.into()),
                        }
                    }
                    Err(_) => Reply {
                        data: None,
                        error: Some("Operation timed out".into()),
                    },
                };
                let _ = timeout(REQUEST_TIMEOUT, frame(&mut send, &response)).await;
                let _ = send.finish();
            });
        }
    }

    fn share(&self, g: u64, id: &str) -> Result<disk::Share> {
        self.session(g)?
            .share
            .clone()
            .filter(|s| s.id == id && s.active())
            .ok_or_else(|| "Share has ended".into())
    }
    async fn process(&self, g: u64, call: Call, input: &mut RecvStream) -> Result<Response> {
        self.live(g)?;
        let data = match call {
            Call::Ping => json!(self.session(g)?.features()),
            Call::Capabilities { local } => {
                self.update_remote(g, local)?;
                json!({})
            }
            Call::Offer {
                id,
                files,
                clipboard,
            } => {
                self.incoming(g, id, files, clipboard)?;
                json!({})
            }
            Call::Withdraw { id } => {
                self.withdraw(g, &id)?;
                json!({})
            }
            Call::Receipt { id, ok } => {
                self.acknowledge(g, &id, ok)?;
                json!({})
            }
            Call::List { share, path } => {
                let folder = self.share(g, &share)?;
                let entries = tokio::task::spawn_blocking(move || folder.list(&path))
                    .await
                    .map_err(err)??;
                self.share(g, &share)?;
                json!(entries)
            }
            Call::Stat { share, path } => {
                let folder = self.share(g, &share)?;
                json!(tokio::task::spawn_blocking(move || folder.stat(&path))
                    .await
                    .map_err(err)??)
            }
            Call::Read {
                share,
                path,
                revision,
                offset,
                length,
            } => {
                let folder = self.share(g, &share)?;
                let copy = folder.clone();
                let file = tokio::task::spawn_blocking(move || copy.open(&path, &revision))
                    .await
                    .map_err(err)??;
                let size = file.metadata().map_err(err)?.len();
                if offset > size {
                    return Err("Invalid range".into());
                }
                return Ok(Response::Bytes(StreamSource {
                    file,
                    offset,
                    len: length.unwrap_or(size).min(size - offset),
                    share: Some(folder),
                    job: None,
                }));
            }
            Call::Pull { id, index } => {
                let (file, size) = self.offered_file(g, &id, index)?;
                return Ok(Response::Bytes(StreamSource {
                    file,
                    offset: 0,
                    len: size,
                    share: None,
                    job: Some((id, index)),
                }));
            }
            Call::Save {
                share,
                path,
                revision,
                digest,
                size,
            } => {
                let folder = self.share(g, &share)?;
                if !folder.editable || size > disk::MAX_EDIT {
                    return Err("Read only".into());
                }
                let mut bytes = vec![0u8; size];
                input.read_exact(&mut bytes).await.map_err(err)?;
                if !input.read_to_end(1).await.map_err(err)?.is_empty() {
                    return Err("Bad save length".into());
                }
                self.share(g, &share)?;
                json!(tokio::task::spawn_blocking(move || folder.write(
                    &path,
                    &revision,
                    &bytes,
                    digest.as_deref()
                ))
                .await
                .map_err(err)??)
            }
        };
        Ok(Response::Meta(data))
    }

    async fn stream(&self, g: u64, out: &mut SendStream, source: StreamSource) -> Result<()> {
        let mut file = tokio::fs::File::from_std(source.file);
        if source.offset > 0 {
            file.seek(std::io::SeekFrom::Start(source.offset))
                .await
                .map_err(err)?;
        }
        let mut sent = 0u64;
        let mut hash = Sha256::new();
        let mut block = vec![0u8; BLOCK];
        frame(
            out,
            &Reply {
                data: Some(json!({"bytes":source.len})),
                error: None,
            },
        )
        .await?;
        while sent < source.len {
            self.live(g)?;
            if source.share.as_ref().is_some_and(|s| !s.active()) {
                return Err("Share has ended".into());
            }
            if let Some((id, index)) = &source.job {
                self.report(g, id, *index, sent, false)?;
            }
            let n = (source.len - sent).min(BLOCK as u64) as usize;
            file.read_exact(&mut block[..n]).await.map_err(err)?;
            hash.update(&block[..n]);
            timeout(REQUEST_TIMEOUT, out.write_all(&block[..n]))
                .await
                .map_err(|_| "Write timeout")?
                .map_err(err)?;
            sent += n as u64;
        }
        if let Some((id, index)) = &source.job {
            self.report(g, id, *index, sent, false)?;
        }
        out.write_all(&hash.finalize()).await.map_err(err)?;
        Ok(())
    }

    async fn request(
        &self,
        g: u64,
        call: Call,
        upload: Option<Vec<u8>>,
    ) -> Result<(Value, RecvStream)> {
        let conn = self.live(g)?;
        timeout(REQUEST_TIMEOUT, async {
            let (mut send, mut recv) = conn.open_bi().await.map_err(err)?;
            frame(&mut send, &call).await?;
            if let Some(data) = upload {
                send.write_all(&data).await.map_err(err)?;
            }
            send.finish().map_err(err)?;
            let reply: Reply = read_frame(&mut recv, LIST_LIMIT).await?;
            if let Some(message) = reply.error {
                return Err(message.chars().take(180).collect());
            }
            self.live(g)?;
            Ok((reply.data.ok_or("Missing reply")?, recv))
        })
        .await
        .map_err(|_| "Peer response timed out".to_owned())?
    }
    pub(super) async fn rpc(&self, g: u64, call: Call) -> Result<Value> {
        self.request(g, call, None).await.map(|(value, _)| value)
    }
    pub(super) async fn write_remote(
        &self,
        g: u64,
        share: String,
        path: String,
        revision: String,
        digest: Option<String>,
        bytes: Vec<u8>,
    ) -> Result<Value> {
        if bytes.len() > disk::MAX_EDIT {
            return Err("Changes exceed 16 MB".into());
        }
        self.request(
            g,
            Call::Save {
                share,
                path,
                revision,
                digest,
                size: bytes.len(),
            },
            Some(bytes),
        )
        .await
        .map(|(value, _)| value)
    }
    pub(super) async fn read_body<F>(
        &self,
        g: u64,
        call: Call,
        limit: u64,
        mut accept: F,
    ) -> Result<u64>
    where
        F: FnMut(&[u8], u64) -> Result<()> + Send,
    {
        let (value, mut stream) = self.request(g, call, None).await?;
        let size = value["bytes"]
            .as_u64()
            .filter(|size| *size <= limit)
            .ok_or("Unexpected file size")?;
        let mut part = vec![0u8; BLOCK.min(size as usize)];
        let mut position = 0u64;
        let mut digest = Sha256::new();
        while position < size {
            self.live(g)?;
            let len = (size - position).min(BLOCK as u64) as usize;
            timeout(REQUEST_TIMEOUT, stream.read_exact(&mut part[..len]))
                .await
                .map_err(|_| "Transfer stalled")?
                .map_err(err)?;
            position += len as u64;
            digest.update(&part[..len]);
            accept(&part[..len], position)?;
        }
        let trailer = timeout(REQUEST_TIMEOUT, stream.read_to_end(32))
            .await
            .map_err(|_| "Missing integrity check")?
            .map_err(err)?;
        if digest.finalize()[..] != trailer[..] {
            return Err("File verification failed".into());
        }
        self.live(g)?;
        Ok(size)
    }
    pub(super) async fn range(
        &self,
        g: u64,
        share: String,
        path: String,
        revision: String,
        offset: u64,
        length: usize,
    ) -> Result<Vec<u8>> {
        if length > disk::MAX_EDIT {
            return Err("Range too large".into());
        }
        let mut data = Vec::new();
        self.read_body(
            g,
            Call::Read {
                share,
                path,
                revision,
                offset,
                length: Some(length as u64),
            },
            length as u64,
            |part, _| {
                data.extend_from_slice(part);
                Ok(())
            },
        )
        .await?;
        Ok(data)
    }
    pub(super) async fn remote_text(
        &self,
        g: u64,
        share: String,
        path: String,
        revision: String,
    ) -> Result<Value> {
        let bytes = self
            .range(g, share, path, revision.clone(), 0, disk::MAX_TEXT + 1)
            .await?;
        if bytes.len() > disk::MAX_TEXT || bytes.contains(&0) {
            return Err("Choose a UTF-8 document up to 1 MB".into());
        }
        let digest = format!("{:x}", Sha256::digest(&bytes));
        let text = String::from_utf8(bytes).map_err(|_| "Only UTF-8 documents are supported")?;
        Ok(json!({"revision":revision,"digest":digest,"text":text}))
    }
}
