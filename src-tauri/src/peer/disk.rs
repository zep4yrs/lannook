//! Operations on one explicitly selected directory. A peer never supplies a host path.
use super::{err, id, Result};
use cap_std::fs::{Dir, OpenOptions};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::UNIX_EPOCH,
};

const BACKUPS: &str = ".lannook-revisions";
pub const MAX_EDIT: usize = 16 * 1024 * 1024;
pub const MAX_TEXT: usize = 1024 * 1024;
pub const MAX_ENTRIES: usize = 5000;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub name: String,
    pub directory: bool,
    pub size: u64,
    pub modified: u64,
    pub revision: String,
}

#[derive(Clone, Debug)]
pub struct Share {
    pub id: String,
    pub title: String,
    pub editable: bool,
    dir: Arc<Dir>,
    alive: Arc<AtomicBool>,
    writer: Arc<Mutex<()>>,
}

pub fn leaf(name: &str) -> Result<()> {
    let stem = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    let reserved = matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ((stem.starts_with("COM") || stem.starts_with("LPT"))
        && stem.len() == 4
        && stem.as_bytes()[3].is_ascii_digit());
    let invalid = name.is_empty()
        || name.encode_utf16().count() > 230
        || name.ends_with(['.', ' '])
        || name.starts_with('.')
        || name.starts_with(' ')
        || name.starts_with('~')
        || name.chars().any(|ch| {
            ch.is_control()
                || "\\/:*?\"<>|".contains(ch)
                || matches!(ch,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        });
    if invalid || reserved {
        return Err("File name not permitted".into());
    }
    Ok(())
}

pub fn safe_file(path: &Path) -> Result<fs::Metadata> {
    let meta = fs::symlink_metadata(path).map_err(err)?;
    if !meta.is_file() || meta.file_type().is_symlink() || is_reparse(&meta) {
        return Err("Only regular local files are supported".into());
    }
    Ok(meta)
}

pub fn check_local(path: &Path) -> Result<()> {
    if !path.is_absolute() {
        return Err("Choose an absolute local path".into());
    }
    #[cfg(windows)]
    {
        if !matches!(path.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_)))
        {
            return Err("Network and device paths are not supported".into());
        }
    }
    for part in path.ancestors() {
        let meta = fs::symlink_metadata(part).map_err(err)?;
        if is_reparse(&meta) || meta.file_type().is_symlink() {
            return Err("Linked paths cannot be shared".into());
        }
    }
    Ok(())
}
fn is_reparse(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        let _ = meta;
        false
    }
}

pub(super) fn rev(meta: &fs::Metadata) -> String {
    let time = meta
        .modified()
        .ok()
        .and_then(|v| v.duration_since(UNIX_EPOCH).ok())
        .map(|v| v.as_nanos())
        .unwrap_or(0);
    format!("{:x}-{:x}", meta.len(), time)
}
fn meta(name: String, file: &File) -> Result<Entry> {
    let m = file.metadata().map_err(err)?;
    if is_reparse(&m) || (!m.is_file() && !m.is_dir()) {
        return Err("Unsupported item".into());
    }
    Ok(Entry {
        name,
        directory: m.is_dir(),
        size: if m.is_dir() { 0 } else { m.len() },
        modified: m
            .modified()
            .ok()
            .and_then(|v| v.duration_since(UNIX_EPOCH).ok())
            .map(|v| v.as_millis() as u64)
            .unwrap_or_default(),
        revision: rev(&m),
    })
}

pub fn validate_relative(path: &str) -> Result<()> {
    if path.len() > 3000 || path.split('/').count() > 64 {
        return Err("Path too long".into());
    }
    if path.is_empty() {
        return Ok(());
    }
    for value in path.split('/') {
        leaf(value)?;
    }
    Ok(())
}

fn dir_entry(dir: &Dir, name: &str) -> Result<Entry> {
    let m = dir.symlink_metadata(name).map_err(err)?;
    if m.is_symlink() {
        return Err("Linked items are not shared".into());
    }
    #[cfg(windows)]
    {
        use cap_std::fs::MetadataExt;
        if m.file_attributes() & (0x400 | 0x2 | 0x4) != 0 {
            return Err("System, hidden or linked item".into());
        }
    }
    if !m.is_dir() && !m.is_file() {
        return Err("Not a regular item".into());
    }
    if m.is_dir() {
        let stamp = m
            .modified()
            .map(|v| v.into_std())
            .ok()
            .and_then(|v| v.duration_since(UNIX_EPOCH).ok());
        return Ok(Entry {
            name: name.into(),
            directory: true,
            size: 0,
            modified: stamp.map(|v| v.as_millis() as u64).unwrap_or(0),
            revision: format!("d-{:x}", stamp.map(|v| v.as_nanos()).unwrap_or(0)),
        });
    }
    let modified = m
        .modified()
        .map(|v| v.into_std())
        .ok()
        .and_then(|v| v.duration_since(UNIX_EPOCH).ok());
    Ok(Entry {
        name: name.into(),
        directory: false,
        size: m.len(),
        modified: modified.map(|v| v.as_millis() as u64).unwrap_or(0),
        revision: format!(
            "{:x}-{:x}",
            m.len(),
            modified.map(|v| v.as_nanos()).unwrap_or(0)
        ),
    })
}

impl Share {
    pub fn new(root: &Path, editable: bool) -> Result<Self> {
        if root.parent().is_none() || !root.is_dir() {
            return Err("Choose a folder, not an entire drive".into());
        }
        check_local(root)?;
        #[cfg(unix)]
        {
            if [
                "/System",
                "/Library",
                "/Applications",
                "/bin",
                "/sbin",
                "/usr",
                "/etc",
                "/private/etc",
                "/proc",
                "/sys",
                "/dev",
                "/boot",
                "/root",
            ]
            .iter()
            .any(|dir| root.starts_with(dir))
                || matches!(
                    root.to_str(),
                    Some(
                        "/Users"
                            | "/home"
                            | "/var"
                            | "/private"
                            | "/private/var"
                            | "/Volumes"
                            | "/mnt"
                            | "/opt"
                    )
                )
            {
                return Err("Choose a dedicated document folder".into());
            }
        }
        let title = root
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or("Invalid folder name")?
            .to_owned();
        leaf(&title)?;
        for protected in [
            "SystemRoot",
            "ProgramFiles",
            "ProgramFiles(x86)",
            "ProgramData",
            "USERPROFILE",
            "HOME",
        ] {
            if let Some(value) = std::env::var_os(protected) {
                let protected_dir = PathBuf::from(value);
                if root == protected_dir
                    || (!matches!(protected, "HOME" | "USERPROFILE")
                        && root.starts_with(protected_dir))
                {
                    return Err("Choose a dedicated document folder".into());
                }
            }
        }
        let dir = Dir::open_ambient_dir(root, cap_std::ambient_authority()).map_err(err)?;
        Ok(Self {
            id: id(),
            title,
            editable,
            dir: Arc::new(dir),
            alive: Arc::new(AtomicBool::new(true)),
            writer: Arc::new(Mutex::new(())),
        })
    }
    pub fn permission(&self, editable: bool) -> Self {
        Self {
            id: id(),
            title: self.title.clone(),
            editable,
            dir: self.dir.clone(),
            alive: Arc::new(AtomicBool::new(true)),
            writer: self.writer.clone(),
        }
    }
    pub fn stop(&self) {
        self.alive.store(false, Ordering::SeqCst);
    }
    pub fn active(&self) -> bool {
        self.alive.load(Ordering::SeqCst)
    }
    fn check(&self) -> Result<()> {
        if !self.active() {
            return Err("Share has ended".into());
        }
        Ok(())
    }
    fn folder(&self, path: &str) -> Result<Dir> {
        self.check()?;
        validate_relative(path)?;
        let mut parent = self.dir.try_clone().map_err(err)?;
        if !path.is_empty() {
            for part in path.split('/') {
                let m = dir_entry(&parent, part)?;
                if !m.directory {
                    return Err("Expected a folder".into());
                }
                parent = parent.open_dir(part).map_err(err)?;
            }
        }
        Ok(parent)
    }

    fn parent<'a>(&self, path: &'a str) -> Result<(Dir, &'a str)> {
        validate_relative(path)?;
        let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
        leaf(name)?;
        Ok((self.folder(parent)?, name))
    }

    pub fn list(&self, path: &str) -> Result<Vec<Entry>> {
        let dir = self.folder(path)?;
        let mut entries = Vec::new();
        for e in dir.entries().map_err(err)? {
            self.check()?;
            let raw = e.map_err(err)?.file_name();
            let Some(name) = raw.to_str() else {
                continue;
            };
            if leaf(name).is_err() {
                continue;
            }
            if let Ok(item) = dir_entry(&dir, name) {
                entries.push(item);
            }
            if entries.len() > MAX_ENTRIES {
                return Err("Open a smaller folder (maximum 5000 entries)".into());
            }
        }
        entries.sort_by(|a, b| {
            b.directory
                .cmp(&a.directory)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        Ok(entries)
    }

    pub fn stat(&self, path: &str) -> Result<Entry> {
        self.check()?;
        if path.is_empty() {
            return Ok(Entry {
                name: self.title.clone(),
                directory: true,
                size: 0,
                modified: 0,
                revision: self.id.clone(),
            });
        }
        let (parent, name) = self.parent(path)?;
        dir_entry(&parent, name)
    }

    pub fn open(&self, path: &str, revision: &str) -> Result<File> {
        let (parent, name) = self.parent(path)?;
        let expected = dir_entry(&parent, name)?;
        if expected.directory || expected.revision != revision {
            return Err("File changed. Refresh the directory.".into());
        }
        let file = parent.open(name).map_err(err)?.into_std();
        if meta(name.to_owned(), &file)? != expected {
            return Err("The source changed while opening".into());
        }
        self.check()?;
        Ok(file)
    }

    /// Edits replace only an existing revision, keep the previous bytes locally,
    /// and never expose the revision directory through the share.
    pub fn write(
        &self,
        path: &str,
        revision: &str,
        bytes: &[u8],
        hash: Option<&str>,
    ) -> Result<Entry> {
        if !self.editable || bytes.len() > MAX_EDIT || revision.is_empty() {
            return Err("Saving this file is not permitted".into());
        }
        let _guard = self.writer.lock().map_err(|_| "Write queue unavailable")?;
        let (dir, name) = self.parent(path)?;
        let mut file = self.open(path, revision)?;
        let md = file.metadata().map_err(err)?;
        if md.permissions().readonly() || md.len() > MAX_EDIT as u64 {
            return Err("The original is read-only or too large".into());
        }
        let mut previous = Vec::new();
        std::io::Read::by_ref(&mut file)
            .take(MAX_EDIT as u64 + 1)
            .read_to_end(&mut previous)
            .map_err(err)?;
        if previous.len() != md.len() as usize
            || hash.is_some_and(|expected| format!("{:x}", Sha256::digest(&previous)) != expected)
        {
            return Err("File changed. Reload before saving.".into());
        }
        drop(file);
        if !dir.try_exists(BACKUPS).map_err(err)? {
            dir.create_dir(BACKUPS).map_err(err)?;
        }
        if dir.symlink_metadata(BACKUPS).map_err(err)?.is_symlink() {
            return Err("Invalid revision folder".into());
        }
        let revisions = dir.open_dir(BACKUPS).map_err(err)?;
        let backup = format!(
            "{}-{}.bak",
            id(),
            name.chars().take(116).collect::<String>()
        );
        let mut create = OpenOptions::new();
        #[cfg(unix)]
        {
            use cap_std::fs::OpenOptionsExt;
            // Backups and pending replacements start private, independent of umask.
            create.mode(0o600);
        }
        create.write(true).create_new(true);
        let mut back = revisions.open_with(&backup, &create).map_err(err)?;
        back.write_all(&previous).map_err(err)?;
        back.sync_all().map_err(err)?;
        drop(back);
        let temp = format!(".lannook-{}.part", id());
        let mut staging = dir.open_with(&temp, &create).map_err(err)?;
        let result = (|| -> Result<Entry> {
            staging.write_all(bytes).map_err(err)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                // Keep ordinary mode bits, never revive setuid / setgid bits.
                staging
                    .set_permissions(cap_std::fs::Permissions::from_std(
                        fs::Permissions::from_mode(md.permissions().mode() & 0o777),
                    ))
                    .map_err(err)?;
            }
            staging.sync_all().map_err(err)?;
            drop(staging);
            let mut current = self.open(path, revision)?;
            let mut latest = Vec::new();
            std::io::Read::by_ref(&mut current)
                .take(MAX_EDIT as u64 + 1)
                .read_to_end(&mut latest)
                .map_err(err)?;
            if latest != previous {
                return Err("File changed before save".into());
            }
            drop(current);
            self.check()?;
            dir.rename(&temp, &dir, name).map_err(err)?;
            dir_entry(&dir, name)
        })();
        if result.is_err() {
            let _ = dir.remove_file(&temp);
        }
        result
    }
}
