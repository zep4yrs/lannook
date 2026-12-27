//! A temporary loopback-only WebDAV redirector. The other computer exposes no
//! HTTP port. Every filesystem operation uses the same paired QUIC connection.
use super::{
    disk::{self, Entry},
    id,
    wire::Call,
    PeerHub, Result,
};
use axum::{
    extract::Request,
    http::{Method, StatusCode},
    response::IntoResponse,
    Router,
};
use bytes::{Buf, Bytes};
use dav_server::{
    davpath::DavPath,
    fs::{
        DavDirEntry, DavFile, DavFileSystem, DavMetaData, FsError, FsFuture, FsResult, FsStream,
        OpenOptions, ReadDirMeta,
    },
    DavHandler, DavMethodSet,
};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fmt,
    io::SeekFrom,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::{net::TcpListener, task::JoinHandle};

type Observed = Arc<Mutex<HashMap<String, (String, String)>>>;
#[derive(Clone)]
struct Remote {
    hub: PeerHub,
    generation: u64,
    share: String,
    editable: bool,
    observed: Observed,
}
impl Remote {
    fn current(&self) -> FsResult<()> {
        let desk = self
            .hub
            .session(self.generation)
            .map_err(|_| FsError::Forbidden)?;
        if desk.remote.share_id.as_deref() != Some(self.share.as_str()) || desk.phase != "ready" {
            return Err(FsError::Forbidden);
        }
        Ok(())
    }
    async fn stat(&self, path: &str) -> FsResult<Entry> {
        self.current()?;
        let data = self
            .hub
            .rpc(
                self.generation,
                Call::Stat {
                    share: self.share.clone(),
                    path: path.into(),
                },
            )
            .await
            .map_err(|_| FsError::NotFound)?;
        serde_json::from_value(data).map_err(|_| FsError::GeneralFailure)
    }
    fn remember(&self, path: &str, rev: &str, hash: String) -> FsResult<()> {
        let mut items = self.observed.lock().map_err(|_| FsError::GeneralFailure)?;
        if items.len() >= 2048 {
            items.clear();
        }
        items.insert(path.to_owned(), (rev.to_owned(), hash));
        Ok(())
    }
}
fn relative(path: &DavPath) -> FsResult<String> {
    let name = std::str::from_utf8(path.as_bytes())
        .map_err(|_| FsError::Forbidden)?
        .trim_matches('/');
    disk::validate_relative(name).map_err(|_| FsError::Forbidden)?;
    Ok(name.to_owned())
}
impl DavMetaData for Entry {
    fn len(&self) -> u64 {
        self.size
    }
    fn modified(&self) -> FsResult<SystemTime> {
        UNIX_EPOCH
            .checked_add(Duration::from_millis(self.modified))
            .ok_or(FsError::GeneralFailure)
    }
    fn is_dir(&self) -> bool {
        self.directory
    }
    fn is_symlink(&self) -> bool {
        false
    }
    fn etag(&self) -> Option<String> {
        Some(self.revision.clone())
    }
}
impl DavDirEntry for Entry {
    fn name(&self) -> Vec<u8> {
        self.name.as_bytes().to_owned()
    }
    fn metadata(&self) -> FsFuture<'_, Box<dyn DavMetaData>> {
        Box::pin(async move { Ok(Box::new(self.clone()) as Box<dyn DavMetaData>) })
    }
}
impl DavFileSystem for Remote {
    fn metadata<'a>(&'a self, path: &'a DavPath) -> FsFuture<'a, Box<dyn DavMetaData>> {
        Box::pin(
            async move { Ok(Box::new(self.stat(&relative(path)?).await?) as Box<dyn DavMetaData>) },
        )
    }
    fn symlink_metadata<'a>(&'a self, path: &'a DavPath) -> FsFuture<'a, Box<dyn DavMetaData>> {
        self.metadata(path)
    }
    fn read_dir<'a>(
        &'a self,
        path: &'a DavPath,
        _: ReadDirMeta,
    ) -> FsFuture<'a, FsStream<Box<dyn DavDirEntry>>> {
        Box::pin(async move {
            self.current()?;
            let data = self
                .hub
                .rpc(
                    self.generation,
                    Call::List {
                        share: self.share.clone(),
                        path: relative(path)?,
                    },
                )
                .await
                .map_err(|_| FsError::NotFound)?;
            let rows: Vec<Entry> =
                serde_json::from_value(data).map_err(|_| FsError::GeneralFailure)?;
            let entries = rows
                .into_iter()
                .filter(|e| disk::leaf(&e.name).is_ok())
                .map(|e| Ok(Box::new(e) as Box<dyn DavDirEntry>));
            Ok(Box::pin(futures_util::stream::iter(entries)) as FsStream<Box<dyn DavDirEntry>>)
        })
    }
    fn open<'a>(
        &'a self,
        path: &'a DavPath,
        options: OpenOptions,
    ) -> FsFuture<'a, Box<dyn DavFile>> {
        Box::pin(async move {
            let name = relative(path)?;
            let entry = self.stat(&name).await?;
            if entry.directory || options.create_new || options.append {
                return Err(FsError::Forbidden);
            }
            let write = if options.write {
                if !self.editable || !options.truncate || entry.size > disk::MAX_EDIT as u64 {
                    return Err(FsError::Forbidden);
                }
                let expected = options.size.ok_or(FsError::Forbidden)?;
                if expected > disk::MAX_EDIT as u64 {
                    return Err(FsError::TooLarge);
                }
                let (rev, digest) = self
                    .observed
                    .lock()
                    .map_err(|_| FsError::GeneralFailure)?
                    .get(&name)
                    .cloned()
                    .ok_or(FsError::Forbidden)?;
                if rev != entry.revision {
                    return Err(FsError::Exists);
                }
                Some(Pending {
                    expected,
                    digest,
                    bytes: Vec::new(),
                })
            } else {
                if self.editable && entry.size == 0 {
                    self.remember(&name, &entry.revision, format!("{:x}", Sha256::digest([])))?;
                }
                None
            };
            Ok(Box::new(Handle {
                fs: self.clone(),
                name,
                entry,
                write,
                cursor: 0,
                digest: Some(Sha256::new()),
            }) as Box<dyn DavFile>)
        })
    }
}
struct Pending {
    expected: u64,
    digest: String,
    bytes: Vec<u8>,
}
struct Handle {
    fs: Remote,
    name: String,
    entry: Entry,
    write: Option<Pending>,
    cursor: u64,
    digest: Option<Sha256>,
}
impl fmt::Debug for Handle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LanNook remote file")
    }
}
impl Handle {
    fn append(&mut self, mut buf: impl Buf) -> FsResult<()> {
        let pending = self.write.as_mut().ok_or(FsError::Forbidden)?;
        if pending.bytes.len().saturating_add(buf.remaining()) as u64 > pending.expected {
            return Err(FsError::TooLarge);
        }
        while buf.has_remaining() {
            let block = buf.chunk();
            pending.bytes.extend_from_slice(block);
            buf.advance(block.len());
        }
        Ok(())
    }
}
impl DavFile for Handle {
    fn metadata(&mut self) -> FsFuture<'_, Box<dyn DavMetaData>> {
        Box::pin(async move { Ok(Box::new(self.entry.clone()) as Box<dyn DavMetaData>) })
    }
    fn write_buf(&mut self, buf: Box<dyn Buf + Send>) -> FsFuture<'_, ()> {
        Box::pin(async move { self.append(buf) })
    }
    fn write_bytes(&mut self, buf: Bytes) -> FsFuture<'_, ()> {
        Box::pin(async move { self.append(buf) })
    }
    fn seek(&mut self, pos: SeekFrom) -> FsFuture<'_, u64> {
        Box::pin(async move {
            if self.write.is_some() {
                return Err(FsError::Forbidden);
            }
            let next = match pos {
                SeekFrom::Start(n) => Some(n),
                SeekFrom::Current(n) => self.cursor.checked_add_signed(n),
                SeekFrom::End(n) => self.entry.size.checked_add_signed(n),
            }
            .ok_or(FsError::Forbidden)?;
            if self.cursor != next {
                self.digest = if next == 0 { Some(Sha256::new()) } else { None };
            }
            self.cursor = next;
            Ok(next)
        })
    }
    fn read_bytes(&mut self, count: usize) -> FsFuture<'_, Bytes> {
        Box::pin(async move {
            self.fs.current()?;
            if self.cursor >= self.entry.size || count == 0 {
                return Ok(Bytes::new());
            }
            let bytes = self
                .fs
                .hub
                .range(
                    self.fs.generation,
                    self.fs.share.clone(),
                    self.name.clone(),
                    self.entry.revision.clone(),
                    self.cursor,
                    count.min(1024 * 1024),
                )
                .await
                .map_err(|_| FsError::GeneralFailure)?;
            if bytes.is_empty() {
                return Err(FsError::GeneralFailure);
            }
            self.cursor += bytes.len() as u64;
            if self.fs.editable && self.entry.size <= disk::MAX_EDIT as u64 {
                if let Some(hash) = &mut self.digest {
                    hash.update(&bytes);
                    if self.cursor == self.entry.size {
                        self.fs.remember(
                            &self.name,
                            &self.entry.revision,
                            format!("{:x}", hash.clone().finalize()),
                        )?;
                    }
                }
            }
            Ok(bytes.into())
        })
    }
    fn flush(&mut self) -> FsFuture<'_, ()> {
        Box::pin(async move {
            let Some(write) = self.write.take() else {
                return Ok(());
            };
            self.fs.current()?;
            if write.expected != write.bytes.len() as u64 {
                return Err(FsError::GeneralFailure);
            }
            let digest = format!("{:x}", Sha256::digest(&write.bytes));
            let new = self
                .fs
                .hub
                .write_remote(
                    self.fs.generation,
                    self.fs.share.clone(),
                    self.name.clone(),
                    self.entry.revision.clone(),
                    Some(write.digest),
                    write.bytes,
                )
                .await
                .map_err(|_| FsError::Exists)?;
            self.entry = serde_json::from_value(new).map_err(|_| FsError::GeneralFailure)?;
            self.fs.remember(&self.name, &self.entry.revision, digest)
        })
    }
}

pub(super) struct Bridge {
    pub(super) port: u16,
    pub(super) nonce: String,
    task: JoinHandle<()>,
}
impl Drop for Bridge {
    fn drop(&mut self) {
        self.task.abort();
    }
}
pub(super) struct Mount {
    pub(super) label: String,
    #[cfg(windows)]
    _mapping: windows::Mapping,
    _bridge: Bridge,
}
pub(super) async fn bridge(
    hub: PeerHub,
    generation: u64,
    share: String,
    editable: bool,
) -> Result<Bridge> {
    let listener = TcpListener::bind("127.0.0.1:0").await.map_err(super::err)?;
    let port = listener.local_addr().map_err(super::err)?.port();
    let nonce = id();
    let prefix = format!("/{nonce}");
    let host = format!("127.0.0.1:{port}");
    let remote = Remote {
        hub,
        generation,
        share,
        editable,
        observed: Default::default(),
    };
    let mut methods = vec!["options", "propfind", "get", "head"];
    if editable {
        methods.push("put");
    }
    let dav = DavHandler::builder()
        .filesystem(Box::new(remote))
        .strip_prefix(prefix.clone())
        .hide_symlinks(true)
        .methods(DavMethodSet::from_vec(methods).map_err(|_| "Invalid method")?)
        .read_buf_size(512 * 1024)
        .build_handler();
    let router = Router::new().fallback(move |req: Request| {
        let handler = dav.clone();
        let host = host.clone();
        let prefix = prefix.clone();
        async move {
            let h = req.headers();
            if h.get("host").and_then(|v| v.to_str().ok()) != Some(&host)
                || h.contains_key("origin")
                || h.contains_key("sec-fetch-site")
                || req.uri().query().is_some()
            {
                return StatusCode::FORBIDDEN.into_response();
            }
            let path = req.uri().path();
            if path == "/" && req.method() == Method::OPTIONS {
                return (StatusCode::OK, [("dav", "1"), ("ms-author-via", "DAV")]).into_response();
            }
            if path != prefix
                && !path
                    .strip_prefix(&prefix)
                    .is_some_and(|tail| tail.starts_with('/'))
            {
                return StatusCode::NOT_FOUND.into_response();
            }
            if req.method() == Method::PUT
                && (h.contains_key("content-range")
                    || h.contains_key("range")
                    || !h.contains_key("content-length"))
            {
                return StatusCode::BAD_REQUEST.into_response();
            }
            if h.get("depth").is_some_and(|v| v != "0" && v != "1") {
                return StatusCode::FORBIDDEN.into_response();
            }
            let mut response = handler.handle(req).await.into_response();
            response.headers_mut().insert(
                "cache-control",
                axum::http::HeaderValue::from_static("no-store"),
            );
            response
        }
    });
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    Ok(Bridge { port, nonce, task })
}
impl PeerHub {
    #[cfg(windows)]
    pub(super) async fn mount(&self, g: u64, share: String) -> Result<()> {
        self.live(g)?;
        let editable = {
            let desk = self.session(g)?;
            if desk.drive.is_some() || desk.remote.share_id.as_deref() != Some(&share) {
                return Err("Shared folder changed".into());
            }
            desk.remote.editable
        };
        let service = bridge(self.clone(), g, share.clone(), editable).await?;
        let target = format!(r"\\127.0.0.1@{}\DavWWWRoot\{}", service.port, service.nonce);
        let mapping = tokio::task::spawn_blocking(move || windows::Mapping::connect(target))
            .await
            .map_err(super::err)??;
        let mut desk = self.session(g)?;
        if desk.drive.is_some() || desk.remote.share_id.as_deref() != Some(&share) {
            return Err("Shared folder changed".into());
        }
        desk.drive = Some(Mount {
            label: mapping.letter.clone(),
            _mapping: mapping,
            _bridge: service,
        });
        Ok(())
    }
    #[cfg(not(windows))]
    pub(super) async fn mount(&self, _: u64, _: String) -> Result<()> {
        Err("Windows drive mapping is not available".into())
    }
}
#[cfg(windows)]
mod windows {
    use std::ptr::null;
    use windows_sys::Win32::{NetworkManagement::WNet::*, Storage::FileSystem::GetLogicalDrives};
    pub(super) struct Mapping {
        pub(super) letter: String,
        target: String,
    }
    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain([0]).collect()
    }
    impl Mapping {
        pub(super) fn connect(target: String) -> super::Result<Self> {
            // Both arguments are generated locally. Do not remember credentials or reconnect at sign-in.
            let used = unsafe { GetLogicalDrives() };
            if used == 0 {
                return Err("Unable to list drives".into());
            }
            let mut remote = wide(&target);
            for byte in (b'D'..=b'Z').rev() {
                if used & (1 << (byte - b'A')) != 0 {
                    continue;
                }
                let letter = format!("{}:", byte as char);
                let mut local = wide(&letter);
                let resource = NETRESOURCEW {
                    dwType: RESOURCETYPE_DISK,
                    lpLocalName: local.as_mut_ptr(),
                    lpRemoteName: remote.as_mut_ptr(),
                    ..Default::default()
                };
                // SAFETY: pointers reference NUL-terminated buffers alive for the entire synchronous call.
                let result =
                    unsafe { WNetAddConnection2W(&resource, null(), null(), CONNECT_TEMPORARY) };
                if result == 0 {
                    return Ok(Self { letter, target });
                }
                if result != 85 && result != 1202 {
                    return Err(format!("Windows WebClient unavailable ({result}). Open the folder in LanNook instead."));
                }
            }
            Err("No free drive letters".into())
        }
    }
    impl Drop for Mapping {
        fn drop(&mut self) {
            let letter = wide(&self.letter);
            let target = self.target.clone();
            // Redirector calls may block. Never block the peer state lock or detach a reused letter.
            let _ = std::thread::Builder::new()
                .name("lannook-unmount".into())
                .spawn(move || {
                    let mut output = vec![0u16; 1024];
                    let mut size = output.len() as u32;
                    let result = unsafe {
                        WNetGetConnectionW(letter.as_ptr(), output.as_mut_ptr(), &mut size)
                    };
                    let len = output.iter().position(|&c| c == 0).unwrap_or(output.len());
                    if result == 0
                        && String::from_utf16_lossy(&output[..len])
                            .trim_end_matches('\\')
                            .eq_ignore_ascii_case(&target)
                    {
                        unsafe {
                            WNetCancelConnection2W(letter.as_ptr(), 0, 0);
                        }
                    }
                });
        }
    }
}
