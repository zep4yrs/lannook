//! File-list clipboard handoff. No text, screenshots, passwords or clipboard history.
use super::{disk, err, PeerHub, Result};
use std::path::PathBuf;
use std::time::Duration;

impl PeerHub {
    pub(super) fn board_version(&self) -> u32 {
        #[cfg(test)]
        {
            self.board.lock().unwrap().0
        }
        #[cfg(all(windows, not(test)))]
        // SAFETY: GetClipboardSequenceNumber has no pointer arguments.
        unsafe {
            windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber()
        }
        #[cfg(all(not(windows), not(test)))]
        {
            0
        }
    }
    fn read_files(&self) -> Result<Vec<PathBuf>> {
        #[cfg(test)]
        {
            Ok(self.board.lock().unwrap().1.clone())
        }
        #[cfg(not(test))]
        arboard::Clipboard::new()
            .map_err(err)?
            .get()
            .file_list()
            .map_err(|_| "Copy files in the file manager first".into())
    }
    fn set_files(&self, paths: &[PathBuf]) -> Result<()> {
        #[cfg(test)]
        {
            let mut board = self.board.lock().unwrap();
            board.0 += 1;
            board.1 = paths.into();
            Ok(())
        }
        #[cfg(all(target_os = "linux", not(test)))]
        {
            // X11 owns clipboard contents through a live connection. Dropping the
            // final handle here would lose file URLs before the user can paste.
            static OWNER: std::sync::Mutex<Option<arboard::Clipboard>> =
                std::sync::Mutex::new(None);
            let mut owner = OWNER.lock().map_err(|_| "Clipboard busy")?;
            if owner.is_none() {
                *owner = Some(arboard::Clipboard::new().map_err(err)?);
            }
            owner
                .as_mut()
                .ok_or("Clipboard unavailable")?
                .set()
                .file_list(paths)
                .map_err(err)
        }
        #[cfg(all(not(target_os = "linux"), not(test)))]
        arboard::Clipboard::new()
            .map_err(err)?
            .set()
            .file_list(paths)
            .map_err(err)
    }
    pub(super) async fn clipboard(&self, g: u64, enabled: bool) -> Result<()> {
        self.live(g)?;
        let epoch = {
            let mut d = self.session(g)?;
            if d.clipboard == enabled {
                return Ok(());
            }
            d.clipboard = enabled;
            d.clipboard_epoch += 1;
            d.version += 1;
            d.clipboard_baseline = self.board_version();
            d.clipboard_warning.clear();
            d.last_clipboard.clear();
            if !enabled {
                for r in &mut d.receipts {
                    if r.via == "clipboard" && r.active() {
                        r.status = "cancelled".into();
                        r.paths.clear();
                    }
                }
            }
            d.clipboard_epoch
        };
        if cfg!(windows) && enabled {
            let hub = self.clone();
            tokio::spawn(async move {
                loop {
                    tokio::time::sleep(Duration::from_millis(440)).await;
                    let current = hub.board_version();
                    {
                        let Ok(mut d) = hub.session(g) else { break };
                        if !d.clipboard || d.clipboard_epoch != epoch {
                            break;
                        }
                        if current == 0 || current == d.clipboard_baseline {
                            continue;
                        }
                        d.clipboard_baseline = current;
                        if !d.remote.clipboard {
                            continue;
                        }
                    }
                    let reader = hub.clone();
                    let Ok(Ok(paths)) =
                        tokio::task::spawn_blocking(move || reader.read_files()).await
                    else {
                        continue;
                    };
                    if paths.is_empty() || hub.board_version() != current {
                        continue;
                    }
                    {
                        let Ok(mut d) = hub.session(g) else {
                            break;
                        };
                        if d.clipboard_epoch != epoch || !d.clipboard {
                            break;
                        }
                        if paths == d.last_clipboard {
                            d.last_clipboard.clear();
                            continue;
                        }
                        d.last_clipboard.clear();
                    }
                    if !super::exchange::automatic_files(&paths) {
                        if let Ok(mut d) = hub.session(g) {
                            d.clipboard_warning = "manualOnly".into();
                        }
                        continue;
                    }
                    if let Err(e) = hub.offer(g, paths, true).await {
                        if let Ok(mut d) = hub.session(g) {
                            d.clipboard_warning = e;
                        }
                    }
                }
            });
        }
        self.advertise(g).await
    }
    async fn clipboard_selection(&self, g: u64) -> Result<(String, super::Receipt)> {
        use sha2::{Digest, Sha256};
        self.live(g)?;
        {
            let d = self.session(g)?;
            if !d.clipboard || !d.remote.clipboard {
                return Err("Turn on handoff on both devices".into());
            }
        }
        let reader = self.clone();
        tokio::task::spawn_blocking(move || {
            let number = reader.board_version();
            let files = super::exchange::outgoing(reader.read_files()?, true)?;
            if number != reader.board_version() {
                return Err("Clipboard changed. Copy again.".into());
            }
            let fingerprint =
                serde_json::to_vec(&(number, &files.paths, &files.stamps)).map_err(err)?;
            Ok((format!("{:x}", Sha256::digest(fingerprint)), files))
        })
        .await
        .map_err(err)?
    }
    pub(super) async fn inspect_clipboard(&self, g: u64) -> Result<serde_json::Value> {
        let (version, receipt) = self.clipboard_selection(g).await?;
        Ok(serde_json::json!({"version":version,"files":receipt.files,"total":receipt.total}))
    }
    pub(super) async fn send_clipboard(&self, g: u64, expected: &str) -> Result<()> {
        let (version, receipt) = self.clipboard_selection(g).await?;
        if version != expected {
            return Err("Clipboard selection changed. Copy again.".into());
        }
        self.offer(g, receipt.paths, true).await?;
        Ok(())
    }
    pub(super) async fn copy_files(&self, g: u64, job: &str, baseline: Option<u32>) -> Result<()> {
        let paths = {
            let d = self.session(g)?;
            d.receipts
                .iter()
                .find(|r| r.incoming && r.id == job && r.status == "completed")
                .map(|r| r.paths.clone())
                .ok_or("Only received files can be copied")?
        };
        if paths.is_empty() {
            return Err("No files to copy".into());
        }
        let hub = self.clone();
        let job = job.to_owned();
        tokio::task::spawn_blocking(move || {
            for path in &paths {
                disk::check_local(path)?;
                disk::safe_file(path)?;
            }
            let mut d = hub.session(g)?;
            if let Some(original) = baseline {
                if !d.clipboard || !d.remote.clipboard {
                    return Err("Clipboard sharing was turned off".into());
                }
                if original == 0 || hub.board_version() != original {
                    return Err("The clipboard changed. Copy the saved files when ready.".into());
                }
            }
            hub.set_files(&paths)?;
            d.clipboard_baseline = hub.board_version();
            d.last_clipboard = paths;
            d.clipboard_warning.clear();
            if let Some(receipt) = d.receipts.iter_mut().find(|r| r.id == job) {
                receipt.message = Some("clipboardReady".into());
            }
            Ok(())
        })
        .await
        .map_err(err)?
    }
}
