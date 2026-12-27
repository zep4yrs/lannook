use serde::Serialize;
use tauri::State;

use crate::server::{FileInfo, SharedState, WsEvent};
use crate::storage::{TransferFileRecord, TransferRecord};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandResult {
    pub success: bool,
    pub error: Option<String>,
}

/// The result returned after the desktop has created a transfer invitation.
/// Creating an invitation is intentionally distinct from completing the file
/// download on the receiving device.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SendTransferResult {
    pub success: bool,
    pub transfer_id: String,
    pub status: String,
    pub total_bytes: i64,
    pub file_count: usize,
}

/// Metadata used by the desktop UI after a native file picker or a native
/// drag-and-drop operation returns local paths.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PickedFile {
    pub path: String,
    pub name: String,
    pub size: i64,
}

#[tauri::command]
pub async fn get_file_metadata(
    state: State<'_, SharedState>,
    file_paths: Vec<String>,
) -> Result<Vec<PickedFile>, String> {
    let max_file_size = {
        let s = state.lock().await;
        s.db.get_settings()
            .map(|settings| settings.max_file_size)
            .unwrap_or(0)
    };

    file_paths
        .into_iter()
        .map(|path_str| {
            let path = std::path::Path::new(&path_str);
            let metadata = std::fs::metadata(path)
                .map_err(|e| format!("Failed to read file '{}': {}", path_str, e))?;
            if !metadata.is_file() {
                return Err(format!("'{}' is not a file", path_str));
            }

            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .ok_or_else(|| format!("'{}' has no file name", path_str))?;

            let size = i64::try_from(metadata.len())
                .map_err(|_| "File is too large to transfer".to_string())?;
            if max_file_size > 0 && size > max_file_size {
                return Err(format!(
                    "'{}' exceeds the configured max file size",
                    path_str
                ));
            }

            Ok(PickedFile {
                path: path_str,
                name,
                size,
            })
        })
        .collect()
}

/// Send files from the desktop to a target device.
///
/// Reads file metadata from disk, creates a "download_from_host" transfer
/// record, and broadcasts a `transfer.requested` event so the target device
/// can prompt the user to accept.
#[tauri::command]
pub async fn send_files_to_device(
    state: State<'_, SharedState>,
    file_paths: Vec<String>,
    target_device_id: String,
) -> Result<SendTransferResult, String> {
    let mut result =
        create_invitations(state.inner(), file_paths, vec![target_device_id], None).await?;
    result
        .members
        .pop()
        .ok_or_else(|| "没有创建发送请求。".to_string())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DispatchResult {
    pub dispatch_id: Option<String>,
    pub members: Vec<SendTransferResult>,
}

#[tauri::command]
pub async fn send_files_to_devices(
    state: State<'_, SharedState>,
    file_paths: Vec<String>,
    target_device_ids: Vec<String>,
) -> Result<DispatchResult, String> {
    if target_device_ids.len() < 2 {
        return Err("请选择至少两台接收设备。".into());
    }
    create_invitations(state.inner(), file_paths, target_device_ids, None).await
}

#[tauri::command]
pub async fn resend_dispatch_member(
    state: State<'_, SharedState>,
    transfer_id: String,
) -> Result<DispatchResult, String> {
    resend_member(state.inner(), &transfer_id).await
}

struct Retry {
    previous: String,
    dispatch: String,
    attempt: i64,
    digests: Vec<String>,
}

async fn resend_member(state: &SharedState, transfer_id: &str) -> Result<DispatchResult, String> {
    // The desktop can only reissue the last unsuccessful invitation to the
    // original peer. No persisted client-supplied paths or replacement ids.
    let (group, attempt, target, files) = {
        let s = state.lock().await;
        let (group, attempt) =
            s.db.latest_dispatch_member(transfer_id)
                .map_err(|e| e.to_string())?
                .ok_or("这条邀请已更新，或不支持补发。")?;
        let target =
            s.db.get_transfer(transfer_id)
                .map_err(|e| e.to_string())?
                .and_then(|t| t.target_device_id)
                .ok_or("原接收设备已不存在。")?;
        let files =
            s.db.get_transfer_files(transfer_id)
                .map_err(|e| e.to_string())?;
        (group, attempt, target, files)
    };
    let mut paths = Vec::new();
    let mut digests = Vec::new();
    for file in files {
        let path = file.save_path.ok_or("找不到原来的文件，请重新选择。")?;
        let digest = file
            .sha256
            .ok_or("校验信息尚未就绪。请稍后重试，或重新选择文件。")?;
        let fresh = crate::transfer::compute_sha256(std::path::Path::new(&path))
            .await
            .map_err(|_| format!("无法读取“{}”，请重新选择文件。", file.name))?;
        if fresh != digest {
            return Err(format!("“{}”已改变。请重新选择，确认后再发送。", file.name));
        }
        paths.push(path);
        digests.push(digest);
    }
    create_invitations(
        state,
        paths,
        vec![target],
        Some(Retry {
            previous: transfer_id.into(),
            dispatch: group,
            attempt,
            digests,
        }),
    )
    .await
}

async fn create_invitations(
    state: &SharedState,
    paths: Vec<String>,
    targets: Vec<String>,
    retry: Option<Retry>,
) -> Result<DispatchResult, String> {
    if paths.is_empty() {
        return Err("请至少选择一个要发送的文件。".into());
    }
    if targets.is_empty()
        || targets
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len()
            != targets.len()
    {
        return Err("接收设备为空或重复。".into());
    }
    let mut files = Vec::new();
    let mut total_bytes = 0i64;
    for path in &paths {
        let source = std::path::Path::new(path);
        let meta = tokio::fs::metadata(source)
            .await
            .map_err(|e| format!("无法读取文件“{path}”：{e}"))?;
        if !meta.is_file() {
            return Err(format!("“{path}”不是普通文件。"));
        }
        let name = source
            .file_name()
            .ok_or("无法读取文件名。")?
            .to_string_lossy()
            .to_string();
        let size = i64::try_from(meta.len()).map_err(|_| "文件过大。")?;
        total_bytes = total_bytes
            .checked_add(size)
            .ok_or("文件总大小超出范围。")?;
        files.push((name, size));
    }

    let s = state.lock().await;
    let limit =
        s.db.get_settings()
            .map_err(|e| e.to_string())?
            .max_file_size;
    if let Some((name, _)) = files.iter().find(|(_, size)| limit > 0 && *size > limit) {
        return Err(format!("文件“{name}”超过设置的文件大小上限。"));
    }
    // Check every approval again just before publishing, including expiry.
    for id in &targets {
        let device =
            s.db.get_device_by_id(id)
                .map_err(|e| e.to_string())?
                .ok_or("找不到目标设备，请重新选择。")?;
        if !device.approved
            || s.db
                .revoke_device_if_expired(&device)
                .map_err(|e| e.to_string())?
        {
            return Err(format!("{} 尚未授权，请先在设备页面批准。", device.name));
        }
        if !s.connected_devices.contains_key(id) {
            return Err(format!("{} 已离线。请重新连接或取消勾选。", device.name));
        }
    }

    let (dispatch_id, attempt) = match &retry {
        Some(old) => {
            let current =
                s.db.latest_dispatch_member(&old.previous)
                    .map_err(|e| e.to_string())?;
            if current != Some((old.dispatch.clone(), old.attempt)) {
                return Err("邀请状态已更新，请刷新后查看。".into());
            }
            (Some(old.dispatch.clone()), old.attempt + 1)
        }
        None if targets.len() > 1 => (Some(uuid::Uuid::new_v4().to_string()), 0),
        None => (None, 0),
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs()
        .to_string();
    let mut batch = Vec::new();
    for target in targets {
        let id = uuid::Uuid::new_v4().to_string();
        let transfer = TransferRecord {
            id: id.clone(),
            device_id: "desktop".into(),
            direction: "download_from_host".into(),
            status: "pending".into(),
            total_bytes,
            transferred_bytes: 0,
            file_count: files.len() as i32,
            save_path: None,
            created_at: now.clone(),
            completed_at: None,
            target_device_id: Some(target),
            relay_stage: None,
            accepted_at: None,
            expires_at: None,
            paused_at: None,
        };
        let records = files
            .iter()
            .enumerate()
            .map(|(index, (name, size))| TransferFileRecord {
                id: uuid::Uuid::new_v4().to_string(),
                transfer_id: id.clone(),
                name: name.clone(),
                size: *size,
                mime_type: String::new(),
                chunk_size: crate::transfer::CHUNK_SIZE,
                total_chunks: 0,
                completed_chunks: 0,
                sha256: retry.as_ref().map(|s| s.digests[index].clone()),
                save_path: Some(paths[index].clone()),
                status: "pending".into(),
            })
            .collect::<Vec<_>>();
        batch.push((transfer, records));
    }
    s.db.insert_desktop_invitations(&batch, dispatch_id.as_deref().map(|id| (id, attempt)))
        .map_err(|e| e.to_string())?;
    let mut members = Vec::new();
    for (request, entries) in &batch {
        let _ = s.event_tx.send(WsEvent::TransferRequested {
            transfer_id: request.id.clone(),
            source_device_name: s.device_name.clone(),
            files: entries
                .iter()
                .map(|f| FileInfo {
                    id: f.id.clone(),
                    name: f.name.clone(),
                    size: f.size,
                })
                .collect(),
            total_bytes,
            target_device_id: request.target_device_id.clone().unwrap_or_default(),
        });
        members.push(SendTransferResult {
            success: true,
            transfer_id: request.id.clone(),
            status: request.status.clone(),
            total_bytes,
            file_count: entries.len(),
        });
    }
    let db = s.db.clone();
    let events = s.event_tx.clone();
    drop(s);
    // Each physical file is read once, irrespective of the number of peers.
    // A retry has already matched every source digest before publication.
    if retry.is_none() {
        tokio::spawn(async move {
            for (index, path) in paths.iter().enumerate() {
                let sum = crate::transfer::compute_sha256_with_progress(
                    std::path::Path::new(path),
                    |progress| {
                        for (request, entries) in &batch {
                            let _ = events.send(WsEvent::TransferChecksumProgress {
                                transfer_id: request.id.clone(),
                                file_id: entries[index].id.clone(),
                                progress,
                            });
                        }
                    },
                )
                .await;
                match sum {
                    Ok(checksum) => {
                        for (request, entries) in &batch {
                            let file_id = &entries[index].id;
                            if let Err(error) = db.update_transfer_file_checksum(file_id, &checksum)
                            {
                                tracing::warn!("Cannot save desktop file checksum: {error}");
                                continue;
                            }
                            let _ = events.send(WsEvent::TransferChecksumReady {
                                transfer_id: request.id.clone(),
                                file_id: file_id.clone(),
                                checksum: checksum.clone(),
                            });
                        }
                    }
                    Err(err) => tracing::warn!("Cannot verify desktop file: {err}"),
                }
            }
        });
    }
    Ok(DispatchResult {
        dispatch_id,
        members,
    })
}

/// Get transfers that are waiting for the desktop user to act on (e.g.
/// incoming transfers from phones that need approval).
#[tauri::command]
pub async fn get_pending_transfers(state: State<'_, SharedState>) -> Result<String, String> {
    let s = state.lock().await;

    // Pending transfers are those with status "pending" regardless of direction.
    let all = s.db.list_transfers().map_err(|e| e.to_string())?;
    let pending: Vec<&TransferRecord> = all.iter().filter(|t| t.status == "pending").collect();

    let mut result: Vec<serde_json::Value> = Vec::new();
    for t in &pending {
        let files = s.db.get_transfer_files(&t.id).map_err(|e| e.to_string())?;
        let file_names: Vec<String> = files.iter().map(|f| f.name.clone()).collect();

        let device_name =
            s.db.get_device_by_id(&t.device_id)
                .ok()
                .flatten()
                .map(|d| d.name)
                .unwrap_or_default();

        result.push(serde_json::json!({
            "id": t.id,
            "deviceId": t.device_id,
            "deviceName": device_name,
            "direction": t.direction,
            "status": t.status,
            "totalBytes": t.total_bytes,
            "fileCount": t.file_count,
            "fileNames": file_names,
            "targetDeviceId": t.target_device_id,
            "createdAt": t.created_at,
        }));
    }

    serde_json::to_string(&serde_json::json!({ "transfers": result })).map_err(|e| e.to_string())
}

/// Pause an active transfer from the desktop UI.
#[tauri::command]
pub async fn pause_transfer(
    state: State<'_, SharedState>,
    transfer_id: String,
) -> Result<CommandResult, String> {
    let _upload = crate::server::lock_upload(state.inner(), &transfer_id).await;
    let s = state.lock().await;

    let transfer =
        s.db.get_transfer(&transfer_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Transfer '{}' not found", transfer_id))?;

    if transfer.status == "completed" {
        return Ok(CommandResult {
            success: false,
            error: Some("Transfer already completed".to_string()),
        });
    }
    if transfer.status == "cancelled" {
        return Ok(CommandResult {
            success: false,
            error: Some("Transfer already cancelled".to_string()),
        });
    }

    match s.db.pause_transfer(&transfer_id) {
        Ok(()) => {
            let _ = s.event_tx.send(WsEvent::TransferPaused {
                transfer_id: transfer_id.clone(),
            });
            Ok(CommandResult {
                success: true,
                error: None,
            })
        }
        Err(e) => Ok(CommandResult {
            success: false,
            error: Some(e.to_string()),
        }),
    }
}

/// Resume a paused transfer from the desktop UI.
#[tauri::command]
pub async fn resume_transfer(
    state: State<'_, SharedState>,
    transfer_id: String,
) -> Result<CommandResult, String> {
    let _upload = crate::server::lock_upload(state.inner(), &transfer_id).await;
    let s = state.lock().await;

    let transfer =
        s.db.get_transfer(&transfer_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Transfer '{}' not found", transfer_id))?;

    // Retrying a failed transfer is allowed: the phone side resumes from its
    // completed chunks, so a verification failure or a dropped connection
    // never forces the user to restart from zero.
    if transfer.status != "paused" && transfer.status != "failed" {
        return Ok(CommandResult {
            success: false,
            error: Some(format!(
                "Transfer is not paused or failed (status: {})",
                transfer.status
            )),
        });
    }

    match s.db.resume_transfer(&transfer_id) {
        Ok(_) => {
            let _ = s.event_tx.send(WsEvent::TransferResumed {
                transfer_id: transfer_id.clone(),
            });
            Ok(CommandResult {
                success: true,
                error: None,
            })
        }
        Err(e) => Ok(CommandResult {
            success: false,
            error: Some(e.to_string()),
        }),
    }
}

#[cfg(test)]
mod dispatch_tests {
    use super::*;
    use crate::server::AppState;
    use crate::storage::{Database, DeviceRecord};
    use std::{path::Path, sync::Arc};
    use tokio::sync::Mutex;

    fn fixture() -> SharedState {
        let db = Arc::new(Database::open(Path::new(":memory:")).unwrap());
        let mut state = AppState::new(db.clone());
        for name in ["one", "two", "offline", "not-approved"] {
            db.insert_device(&DeviceRecord {
                id: name.into(),
                name: name.into(),
                platform: "ios".into(),
                device_type: "phone".into(),
                user_agent: "test".into(),
                client_id: name.into(),
                session_token: format!("token-{name}"),
                approved: name != "not-approved",
                trusted: false,
                ip: "192.0.2.1".into(),
                created_at: "1".into(),
                last_seen: "1".into(),
                approved_until: None,
            })
            .unwrap();
            if name != "offline" {
                state.connected_devices.insert(name.into(), 1);
            }
        }
        Arc::new(Mutex::new(state))
    }

    #[tokio::test]
    async fn distribution_is_all_or_none_and_retry_is_bound_to_the_original_recipient() {
        let state = fixture();
        let file =
            std::env::temp_dir().join(format!("lannook-dispatch-{}.txt", uuid::Uuid::new_v4()));
        std::fs::write(&file, b"initial").unwrap();
        let paths = vec![file.display().to_string()];
        for other in ["offline", "not-approved", "one", "missing"] {
            assert!(create_invitations(
                &state,
                paths.clone(),
                vec!["one".into(), other.into()],
                None
            )
            .await
            .is_err());
            assert!(state.lock().await.db.list_transfers().unwrap().is_empty());
        }
        let sent = create_invitations(&state, paths, vec!["one".into(), "two".into()], None)
            .await
            .unwrap();
        let db = state.lock().await.db.clone();
        let members = db.desktop_dispatches().unwrap();
        assert_eq!(members.len(), 2);
        assert!(members
            .values()
            .all(|(id, n)| Some(id) == sent.dispatch_id.as_ref() && *n == 0));
        let first = &sent.members[0].transfer_id;
        let second = &sent.members[1].transfer_id;
        tokio::time::timeout(std::time::Duration::from_secs(5), async {
            while db.get_transfer_files(second).unwrap()[0].sha256.is_none() {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
        assert_eq!(
            db.get_transfer_files(first).unwrap()[0].sha256,
            db.get_transfer_files(second).unwrap()[0].sha256
        );
        assert!(resend_member(&state, first).await.is_err());
        db.update_transfer_status(second, "rejected").unwrap();
        assert!(resend_member(&state, second).await.is_err());
        db.update_transfer_status(second, "cancelled").unwrap();
        std::fs::write(&file, b"changed").unwrap();
        assert!(resend_member(&state, second).await.is_err());
        std::fs::write(&file, b"initial").unwrap();
        let (a, b) = tokio::join!(resend_member(&state, second), resend_member(&state, second));
        assert_ne!(a.is_ok(), b.is_ok());
        let retried = a.or(b).unwrap();
        assert_eq!(retried.dispatch_id, sent.dispatch_id);
        let next_id = &retried.members[0].transfer_id;
        assert_eq!(db.desktop_dispatches().unwrap()[next_id].1, 1);
        assert_eq!(
            db.get_transfer(next_id)
                .unwrap()
                .unwrap()
                .target_device_id
                .as_deref(),
            Some("two")
        );
        assert_eq!(db.get_transfer(first).unwrap().unwrap().status, "pending");
        assert_eq!(db.list_transfers().unwrap().len(), 3);
        std::fs::remove_file(file).unwrap();
    }
}
