//! Paired desktop sessions. This service is dormant until an explicit user action.
//! The LAN browser service and the remote desktop transport do not share credentials.
mod clipboard;
mod disk;
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
mod drive;
mod exchange;
mod link;
#[cfg(test)]
mod tests;
mod wire;

use crate::server::SharedState;
use iroh::{endpoint::Connection, Endpoint};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::State;
use tokio::sync::{oneshot, Semaphore};

type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[derive(Clone, Default, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Features {
    version: u64,
    folder: Option<String>,
    share_id: Option<String>,
    editable: bool,
    clipboard: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct FileInfo {
    name: String,
    size: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Receipt {
    id: String,
    incoming: bool,
    files: Vec<FileInfo>,
    via: String,
    status: String,
    bytes: u64,
    total: u64,
    created_at: u64,
    message: Option<String>,
    #[serde(skip)]
    paths: Vec<PathBuf>,
    #[serde(skip)]
    stamps: Vec<String>,
}
impl Receipt {
    fn active(&self) -> bool {
        matches!(self.status.as_str(), "offered" | "receiving" | "sending")
    }
}

#[derive(Default)]
struct Desk {
    generation: u64,
    endpoint: Option<Endpoint>,
    connection: Option<Connection>,
    decision: Option<oneshot::Sender<bool>>,
    phase: &'static str,
    internet: bool,
    alias: String,
    partner: String,
    invite: String,
    confirmation: String,
    expires: u64,
    problem: String,
    root: PathBuf,
    share: Option<disk::Share>,
    remote: Features,
    version: u64,
    clipboard: bool,
    clipboard_warning: String,
    clipboard_epoch: u64,
    clipboard_baseline: u32,
    last_clipboard: Vec<PathBuf>,
    receipts: Vec<Receipt>,
    drive: Option<drive::Mount>,
}

impl Desk {
    fn features(&self) -> Features {
        Features {
            version: self.version,
            folder: self.share.as_ref().map(|s| s.title.clone()),
            share_id: self.share.as_ref().map(|s| s.id.clone()),
            editable: self.share.as_ref().is_some_and(|s| s.editable),
            clipboard: self.clipboard,
        }
    }
    fn push(&mut self, item: Receipt) -> Result<()> {
        if self.receipts.iter().any(|r| r.id == item.id) {
            return Err("Duplicate transfer".into());
        }
        if self.receipts.iter().filter(|r| r.active()).count() >= 16 {
            return Err("Too many outstanding transfers".into());
        }
        if self.receipts.len() >= 80 {
            if let Some(i) = self.receipts.iter().rposition(|r| !r.active()) {
                self.receipts.remove(i);
            }
        }
        self.receipts.insert(0, item);
        Ok(())
    }
    fn clear_session(&mut self) -> Option<Endpoint> {
        self.generation = self.generation.wrapping_add(1);
        if let Some(share) = self.share.take() {
            share.stop();
        }
        if let Some(channel) = self.connection.take() {
            channel.close(0u32.into(), b"session ended");
        }
        self.drive.take();
        self.decision.take();
        self.phase = "idle";
        self.confirmation.clear();
        self.invite.clear();
        self.partner.clear();
        self.expires = 0;
        self.problem.clear();
        self.remote = Features::default();
        self.clipboard = false;
        self.clipboard_warning.clear();
        self.last_clipboard.clear();
        self.clipboard_epoch += 1;
        for job in &mut self.receipts {
            if job.active() {
                job.status = "cancelled".into();
            }
            if !job.incoming {
                job.paths.clear();
            }
        }
        self.endpoint.take()
    }
}

#[derive(Clone)]
pub struct PeerHub {
    desk: Arc<Mutex<Desk>>,
    transfers: Arc<Semaphore>,
    requests: Arc<Semaphore>,
    #[cfg(test)]
    board: Arc<Mutex<(u32, Vec<PathBuf>)>>,
}
impl Default for PeerHub {
    fn default() -> Self {
        Self {
            #[cfg(test)]
            board: Arc::new(Mutex::new((1, vec![]))),
            desk: Arc::new(Mutex::new(Desk {
                phase: "idle",
                ..Default::default()
            })),
            transfers: Arc::new(Semaphore::new(3)),
            requests: Arc::new(Semaphore::new(12)),
        }
    }
}
impl PeerHub {
    fn lock(&self) -> MutexGuard<'_, Desk> {
        self.desk.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn session(&self, generation: u64) -> Result<MutexGuard<'_, Desk>> {
        let d = self.lock();
        if d.generation != generation {
            return Err("This connection is no longer active".into());
        }
        Ok(d)
    }
    fn live(&self, generation: u64) -> Result<Connection> {
        let d = self.session(generation)?;
        if d.phase != "ready" {
            return Err("Not connected".into());
        }
        d.connection.clone().ok_or_else(|| "Not connected".into())
    }
    fn view(&self) -> Value {
        let d = self.lock();
        let mut route = "pending";
        let mut millis = None;
        if let Some(conn) = &d.connection {
            let paths = conn.paths();
            if let Some(path) = paths.iter().find(|p| p.is_selected()) {
                route = if path.is_relay() { "relay" } else { "direct" };
                millis = Some(path.rtt().as_millis());
            }
        }
        json!({"generation":d.generation,"phase":d.phase,"internet":d.internet,"invite":d.invite,
          "expires":d.expires,"alias":d.alias,"partner":d.partner,"confirmation":d.confirmation,
          "problem":d.problem,"receiveFolder":if d.phase=="ready" {d.root.to_string_lossy().into_owned()} else {String::new()},"local":d.features(),"remote":d.remote,"receipts":d.receipts,
          "route":route,"latency":millis,"clipboardWarning":d.clipboard_warning,
          "watchSupported":cfg!(windows),"mappingSupported":cfg!(windows),
          "mounted":d.drive.as_ref().map(|m|m.label.clone())})
    }
    fn end(&self, stage: u64, problem: Option<String>) {
        let old_end = if let Ok(mut d) = self.session(stage) {
            let ep = d.clear_session();
            if let Some(reason) = problem {
                d.problem = reason;
                d.phase = "ended";
            }
            ep
        } else {
            None
        };
        if let Some(ep) = old_end {
            tokio::spawn(async move {
                ep.close().await;
            });
        }
    }
    fn respond(&self, generation: u64, ok: bool) -> Result<()> {
        let mut d = self.session(generation)?;
        let sender = d.decision.take().ok_or("Confirmation expired")?;
        d.phase = "confirming";
        sender
            .send(ok)
            .map_err(|_| "Confirmation expired".to_owned())
    }
    async fn publish_share(
        &self,
        generation: u64,
        path: Option<PathBuf>,
        editable: bool,
    ) -> Result<()> {
        self.live(generation)?;
        let next = match path {
            Some(dir) => Some(
                tokio::task::spawn_blocking(move || disk::Share::new(&dir, editable))
                    .await
                    .map_err(err)??,
            ),
            None => None,
        };
        {
            let mut d = self.session(generation)?;
            if let Some(old) = d.share.take() {
                old.stop();
            }
            d.share = next;
            d.version += 1;
        }
        self.advertise(generation).await
    }
    async fn advertise(&self, generation: u64) -> Result<()> {
        let local = self.session(generation)?.features();
        self.rpc(generation, wire::Call::Capabilities { local })
            .await?;
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Action {
    Status,
    Invite {
        alias: String,
        internet: bool,
    },
    Join {
        alias: String,
        invite: String,
        internet: bool,
    },
    Decide {
        allow: bool,
    },
    Disconnect,
    Send {
        paths: Vec<PathBuf>,
    },
    Accept {
        id: String,
    },
    Decline {
        id: String,
    },
    Cancel {
        id: String,
    },
    SetClipboard {
        enabled: bool,
    },
    CopyFiles {
        id: String,
    },
    InspectClipboard,
    SendClipboard {
        version: String,
    },
    Share {
        path: Option<PathBuf>,
        editable: bool,
    },
    Permission {
        share: String,
        editable: bool,
    },
    List {
        share: String,
        path: String,
    },
    Fetch {
        share: String,
        path: String,
        revision: String,
    },
    ReadText {
        share: String,
        path: String,
        revision: String,
    },
    SaveText {
        share: String,
        path: String,
        revision: String,
        digest: String,
        text: String,
    },
    Mount {
        share: String,
    },
    Unmount,
    Reveal {
        id: String,
    },
}

#[tauri::command]
pub async fn peer_action(
    hub: State<'_, PeerHub>,
    state: State<'_, SharedState>,
    generation: Option<u64>,
    action: Action,
) -> Result<Value> {
    let hub = hub.inner().clone();
    if matches!(action, Action::Status) {
        return Ok(hub.view());
    }
    let g = generation.ok_or("Refresh the connection state")?;
    drop(hub.session(g)?);
    match action {
        Action::Status => {}
        Action::Invite { alias, internet } => {
            let root = state.lock().await.receive_folder.clone();
            hub.begin(g, alias, internet, None, root.into(), false)?;
        }
        Action::Join {
            alias,
            invite,
            internet,
        } => {
            let root = state.lock().await.receive_folder.clone();
            hub.begin(g, alias, internet, Some(invite), root.into(), false)?;
        }
        Action::Decide { allow } => hub.respond(g, allow)?,
        Action::Disconnect => hub.end(g, None),
        Action::Send { paths } => {
            hub.offer(g, paths, false).await?;
        }
        Action::Accept { id } => hub.receive(g, id, false)?,
        Action::Decline { id } | Action::Cancel { id } => hub.cancel(g, id).await?,
        Action::SetClipboard { enabled } => hub.clipboard(g, enabled).await?,
        Action::CopyFiles { id } => hub.copy_files(g, &id, None).await?,
        Action::InspectClipboard => return hub.inspect_clipboard(g).await,
        Action::SendClipboard { version } => hub.send_clipboard(g, &version).await?,
        Action::Share { path, editable } => hub.publish_share(g, path, editable).await?,
        Action::Permission { share, editable } => {
            {
                let mut d = hub.session(g)?;
                let old = d
                    .share
                    .as_ref()
                    .filter(|s| s.id == share)
                    .ok_or("Share has ended")?;
                let next = old.permission(editable);
                old.stop();
                d.share = Some(next);
                d.version += 1;
            }
            hub.advertise(g).await?;
        }
        Action::List { share, path } => return hub.rpc(g, wire::Call::List { share, path }).await,
        Action::ReadText {
            share,
            path,
            revision,
        } => return hub.remote_text(g, share, path, revision).await,
        Action::SaveText {
            share,
            path,
            revision,
            digest,
            text,
        } => {
            if text.len() > disk::MAX_TEXT {
                return Err("Document too large".into());
            }
            use sha2::{Digest, Sha256};
            let current = format!("{:x}", Sha256::digest(text.as_bytes()));
            let updated = hub
                .write_remote(g, share, path, revision, Some(digest), text.into_bytes())
                .await?;
            return Ok(json!({"entry":updated,"digest":current}));
        }
        Action::Fetch {
            share,
            path,
            revision,
        } => hub.fetch_shared(g, share, path, revision).await?,
        Action::Mount { share } => hub.mount(g, share).await?,
        Action::Unmount => {
            hub.session(g)?.drive.take();
        }
        Action::Reveal { id } => {
            let folder = hub
                .session(g)?
                .receipts
                .iter()
                .find(|row| row.id == id && row.incoming && row.status == "completed")
                .and_then(|r| r.paths.first())
                .cloned()
                .ok_or("No saved files")?;
            crate::commands::server_cmd::reveal_in_folder(folder.to_string_lossy().into_owned())
                .await?;
        }
    }
    Ok(hub.view())
}
