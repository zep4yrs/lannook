use super::{disk, err, id, now, wire::Call, FileInfo, PeerHub, Receipt, Result};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

const MAX_BATCH: u64 = 4 * 1024 * 1024 * 1024 * 1024;
const MAX_AUTO: u64 = 256 * 1024 * 1024;
const MAX_FILES: usize = 256;

pub(super) fn valid_id(value: &str) -> bool {
    value.len() == 32 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn job(id: String, files: Vec<FileInfo>, incoming: bool, via: &str) -> Result<Receipt> {
    if !valid_id(&id) || files.is_empty() || files.len() > MAX_FILES {
        return Err("Select 1 to 256 files".into());
    }
    let mut total = 0u64;
    let mut names = HashSet::new();
    for file in &files {
        disk::leaf(&file.name)?;
        if !names.insert(file.name.to_lowercase()) {
            return Err("Choose files with distinct names".into());
        }
        total = total
            .checked_add(file.size)
            .filter(|v| *v <= MAX_BATCH)
            .ok_or("Transfer is too large")?;
    }
    Ok(Receipt {
        id,
        files,
        incoming,
        via: via.into(),
        status: "offered".into(),
        total,
        bytes: 0,
        created_at: now(),
        message: None,
        paths: Vec::new(),
        stamps: Vec::new(),
    })
}

pub(super) fn outgoing(paths: Vec<PathBuf>, clipboard: bool) -> Result<Receipt> {
    if paths.is_empty() || paths.len() > MAX_FILES {
        return Err("Select 1 to 256 files".into());
    }
    let mut stamps = Vec::new();
    let mut files = Vec::new();
    for path in &paths {
        disk::check_local(path)?;
        let meta = disk::safe_file(path)?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("Invalid file name")?
            .to_owned();
        stamps.push(disk::rev(&meta));
        files.push(FileInfo {
            name,
            size: meta.len(),
        });
    }
    let mut next = job(
        id(),
        files,
        false,
        if clipboard { "clipboard" } else { "direct" },
    )?;
    next.paths = paths;
    next.stamps = stamps;
    Ok(next)
}

fn auto_type(file: &FileInfo) -> bool {
    let extension = Path::new(&file.name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        extension.as_str(),
        "txt"
            | "png"
            | "jpg"
            | "jpeg"
            | "webp"
            | "gif"
            | "mp4"
            | "mov"
            | "webm"
            | "mp3"
            | "wav"
            | "flac"
            | "heic"
            | "pdf"
    )
}

pub(super) fn automatic_files(paths: &[PathBuf]) -> bool {
    if paths.is_empty() || paths.len() > MAX_FILES {
        return false;
    }
    let mut size = 0;
    for path in paths {
        let Ok(meta) = disk::safe_file(path) else {
            return false;
        };
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            return false;
        };
        if !auto_type(&FileInfo {
            name: name.into(),
            size: meta.len(),
        }) || meta.len() > MAX_AUTO - size
        {
            return false;
        }
        size += meta.len();
    }
    true
}

impl PeerHub {
    pub(super) async fn offer(
        &self,
        g: u64,
        paths: Vec<PathBuf>,
        clipboard: bool,
    ) -> Result<String> {
        self.live(g)?;
        let receipt = tokio::task::spawn_blocking(move || outgoing(paths, clipboard))
            .await
            .map_err(err)??;
        let id = receipt.id.clone();
        let call = Call::Offer {
            id: id.clone(),
            files: receipt.files.clone(),
            clipboard,
        };
        {
            let mut d = self.session(g)?;
            if clipboard && !(d.clipboard && d.remote.clipboard) {
                return Err("Enable file clipboard on both devices".into());
            }
            d.push(receipt)?;
        }
        if let Err(error) = self.rpc(g, call).await {
            self.fail(g, &id, &error);
            return Err(error);
        }
        Ok(id)
    }

    pub(super) fn incoming(
        &self,
        g: u64,
        id: String,
        files: Vec<FileInfo>,
        clipboard: bool,
    ) -> Result<()> {
        let receipt = job(
            id.clone(),
            files,
            true,
            if clipboard { "clipboard" } else { "direct" },
        )?;
        let auto = {
            let mut d = self.session(g)?;
            if clipboard && !(d.clipboard && d.remote.clipboard) {
                return Err("Clipboard disabled".into());
            }
            let permitted = cfg!(windows)
                && clipboard
                && d.remote.clipboard
                && d.clipboard
                && receipt.total <= MAX_AUTO
                && receipt.files.iter().all(auto_type);
            d.push(receipt)?;
            permitted
        };
        if auto {
            self.receive(g, id, true)?;
        }
        Ok(())
    }
    pub(super) fn offered_file(&self, g: u64, id: &str, index: usize) -> Result<(File, u64)> {
        let (path, stamp, size) = {
            let d = self.session(g)?;
            let r = d
                .receipts
                .iter()
                .find(|r| r.id == id && r.active() && !r.incoming)
                .ok_or("Offer expired")?;
            if r.via == "clipboard" && !(d.clipboard && d.remote.clipboard) {
                return Err("Clipboard disabled".into());
            }
            let path = r.paths.get(index).ok_or("Invalid file index")?;
            (path.clone(), r.stamps[index].clone(), r.files[index].size)
        };
        disk::check_local(&path)?;
        disk::safe_file(&path)?;
        let file = File::open(&path).map_err(err)?;
        if disk::rev(&file.metadata().map_err(err)?) != stamp {
            self.fail(g, id, "File changed after selection");
            return Err("File changed after selection".into());
        }
        Ok((file, size))
    }
    pub(super) fn report(
        &self,
        g: u64,
        id: &str,
        index: usize,
        bytes: u64,
        incoming: bool,
    ) -> Result<()> {
        let mut d = self.session(g)?;
        let r = d
            .receipts
            .iter_mut()
            .find(|r| r.id == id && r.active() && r.incoming == incoming)
            .ok_or("Transfer stopped")?;
        let prefix = r.files.iter().take(index).map(|f| f.size).sum::<u64>();
        r.bytes = r.bytes.max(prefix.saturating_add(bytes).min(r.total));
        r.status = if incoming { "receiving" } else { "sending" }.into();
        Ok(())
    }

    pub(super) fn acknowledge(&self, g: u64, id: &str, ok: bool) -> Result<()> {
        let mut d = self.session(g)?;
        let r = d
            .receipts
            .iter_mut()
            .find(|r| r.id == id && !r.incoming && r.active())
            .ok_or("Unknown transfer")?;
        if ok && (r.status != "sending" || r.bytes != r.total) {
            return Err("Transfer is incomplete".into());
        }
        r.status = if ok { "completed" } else { "failed" }.into();
        r.paths.clear();
        r.stamps.clear();
        Ok(())
    }
    fn fail(&self, g: u64, id: &str, message: &str) {
        if let Ok(mut d) = self.session(g) {
            if let Some(r) = d.receipts.iter_mut().find(|r| r.id == id && r.active()) {
                r.status = "failed".into();
                r.message = Some(message.chars().take(250).collect());
                r.paths.clear();
                r.stamps.clear();
            }
        }
    }
    pub(super) fn withdraw(&self, g: u64, id: &str) -> Result<()> {
        let mut d = self.session(g)?;
        if let Some(r) = d.receipts.iter_mut().find(|r| r.id == id && r.active()) {
            r.status = if r.status == "offered" {
                "declined"
            } else {
                "cancelled"
            }
            .into();
            r.paths.clear();
            r.stamps.clear();
        }
        Ok(())
    }
    pub(super) async fn cancel(&self, g: u64, id: String) -> Result<()> {
        self.withdraw(g, &id)?;
        self.rpc(g, Call::Withdraw { id }).await?;
        Ok(())
    }
    pub(super) fn receive(&self, g: u64, id: String, auto: bool) -> Result<()> {
        self.live(g)?;
        let offer = {
            let mut d = self.session(g)?;
            let r = d
                .receipts
                .iter_mut()
                .find(|r| r.id == id && r.incoming && r.status == "offered")
                .ok_or("Invitation expired")?;
            r.status = "receiving".into();
            r.clone()
        };
        self.start_download(g, offer, None, auto);
        Ok(())
    }
    pub(super) async fn fetch_shared(
        &self,
        g: u64,
        share: String,
        path: String,
        revision: String,
    ) -> Result<()> {
        let entry: disk::Entry = serde_json::from_value(
            self.rpc(
                g,
                Call::Stat {
                    share: share.clone(),
                    path: path.clone(),
                },
            )
            .await?,
        )
        .map_err(err)?;
        if entry.directory
            || entry.revision != revision
            || Some(entry.name.as_str()) != path.split('/').next_back()
        {
            return Err("The file changed, refresh your view".into());
        }
        let mut receipt = job(
            id(),
            vec![FileInfo {
                name: entry.name,
                size: entry.size,
            }],
            true,
            "drive",
        )?;
        receipt.status = "receiving".into();
        self.session(g)?.push(receipt.clone())?;
        self.start_download(
            g,
            receipt,
            Some(Call::Read {
                share,
                path,
                revision,
                offset: 0,
                length: None,
            }),
            false,
        );
        Ok(())
    }
    fn start_download(&self, g: u64, job: Receipt, shared: Option<Call>, auto: bool) {
        let hub = self.clone();
        let baseline = if auto { self.board_version() } else { 0 };
        tokio::spawn(async move {
            let Ok(_permit) = hub.transfers.acquire().await else {
                return;
            };
            let result = hub.download(g, &job, shared).await;
            if let Err(e) = &result {
                hub.fail(g, &job.id, e);
            }
            if job.via != "drive" {
                let _ = hub
                    .rpc(
                        g,
                        Call::Receipt {
                            id: job.id.clone(),
                            ok: result.is_ok(),
                        },
                    )
                    .await;
            }
            if auto && result.is_ok() {
                if let Err(message) = hub.copy_files(g, &job.id, Some(baseline)).await {
                    if let Ok(mut d) = hub.session(g) {
                        d.clipboard_warning = message;
                    }
                }
            }
        });
    }

    async fn download(&self, g: u64, job: &Receipt, mut shared: Option<Call>) -> Result<()> {
        let folder = self.session(g)?.root.clone();
        if folder.as_os_str().is_empty() {
            return Err("Choose a receive folder first".into());
        }
        fs::create_dir_all(&folder).map_err(err)?;
        disk::check_local(&folder)?;
        let stage = tempfile::Builder::new()
            .prefix(".lannook-incoming-")
            .tempdir_in(&folder)
            .map_err(err)?;
        for (index, file) in job.files.iter().enumerate() {
            self.report(g, &job.id, index, 0, true)?;
            let call = shared.take().unwrap_or_else(|| Call::Pull {
                id: job.id.clone(),
                index,
            });
            let mut output = File::create_new(stage.path().join(&file.name)).map_err(err)?;
            let received = self
                .read_body(g, call, file.size, |bytes, position| {
                    self.report(g, &job.id, index, position, true)?;
                    output.write_all(bytes).map_err(err)
                })
                .await?;
            if received != file.size {
                return Err("Incomplete file".into());
            }
            output.sync_all().map_err(err)?;
        }
        // The unguessable directory name avoids collisions. Move the whole verified batch
        // into view together; partial files stay in the private staging directory.
        let name = format!(
            "LanNook {} {}",
            chrono::Local::now().format("%Y-%m-%d %H%M%S"),
            &id()[..12]
        );
        let dest = folder.join(name);
        let mut d = self.session(g)?;
        let row = d
            .receipts
            .iter_mut()
            .find(|r| r.id == job.id && r.status == "receiving")
            .ok_or("Transfer cancelled")?;
        if dest.try_exists().map_err(err)? {
            return Err("Destination is occupied".into());
        }
        fs::rename(stage.path(), &dest).map_err(err)?;
        let _ = stage.keep();
        row.paths = job.files.iter().map(|file| dest.join(&file.name)).collect();
        row.status = "completed".into();
        row.bytes = row.total;
        Ok(())
    }
}
