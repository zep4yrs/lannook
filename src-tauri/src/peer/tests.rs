//! All transport tests bind exclusively to loopback. No real clipboard, mounted
//! drive, discovery service or public relay is used in these tests.
use super::*;
use sha2::{Digest, Sha256};
use std::{env, fs, path::Path, time::Duration};
use tokio::time::{sleep, timeout};

fn workspace() -> tempfile::TempDir {
    #[cfg(target_os = "macos")]
    {
        // macOS exposes /var as an alias of /private/var. Select the real
        // temporary root so these fixtures test the same no-symlinks policy.
        let root = std::env::temp_dir().canonicalize().unwrap();
        tempfile::tempdir_in(root).unwrap()
    }
    #[cfg(not(target_os = "macos"))]
    {
        tempfile::tempdir().unwrap()
    }
}

async fn eventually(mut check: impl FnMut() -> bool) {
    timeout(Duration::from_secs(15), async {
        while !check() {
            sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .expect("peer did not reach expected state");
}
async fn phase(hub: &PeerHub, target: &str) {
    eventually(|| {
        let d = hub.lock();
        if d.phase == "ended" && target != "ended" {
            panic!("{} while waiting for {target}", d.problem);
        }
        d.phase == target
    })
    .await
}
async fn receipt(hub: &PeerHub, id: &str, status: &str) -> Receipt {
    eventually(|| {
        hub.lock()
            .receipts
            .iter()
            .any(|r| r.id == id && r.status == status)
    })
    .await;
    hub.lock()
        .receipts
        .iter()
        .find(|r| r.id == id)
        .unwrap()
        .clone()
}
async fn pairing(root: &Path) -> (PeerHub, PeerHub) {
    let (a, b) = (PeerHub::default(), PeerHub::default());
    a.begin(0, "临时电脑 A".into(), false, None, root.join("A"), true)
        .unwrap();
    phase(&a, "inviting").await;
    let ticket = a.lock().invite.clone();
    assert!(ticket.contains("127.0.0.1:"));
    assert!(b
        .begin(
            0,
            "B".into(),
            true,
            Some(ticket.clone()),
            root.join("B"),
            false
        )
        .is_err());
    assert!(b
        .begin(
            0,
            "B".into(),
            false,
            Some(ticket.clone()),
            root.join("B"),
            false
        )
        .is_err());
    b.begin(
        0,
        "临时电脑 B".into(),
        false,
        Some(ticket),
        root.join("B"),
        true,
    )
    .unwrap();
    phase(&a, "review").await;
    phase(&b, "review").await;
    assert_eq!(a.lock().confirmation, b.lock().confirmation);
    assert_eq!(a.lock().confirmation.len(), 6);
    assert!(a.lock().invite.is_empty());
    assert!(a.live(1).is_err());
    (a, b)
}
async fn connected(root: &Path) -> (PeerHub, PeerHub) {
    let (a, b) = pairing(root).await;
    a.respond(1, true).unwrap();
    assert!(a.live(1).is_err());
    b.respond(1, true).unwrap();
    phase(&a, "ready").await;
    phase(&b, "ready").await;
    assert_eq!(b.view()["route"], "direct");
    (a, b)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn decline_revokes_old_generation_and_invitation() {
    let t = workspace();
    let (a, b) = pairing(t.path()).await;
    b.respond(1, false).unwrap();
    phase(&a, "ended").await;
    phase(&b, "ended").await;
    assert!(a.respond(1, true).is_err());
    assert!(b.live(1).is_err());
    assert!(a.lock().confirmation.is_empty());
    assert!(b.lock().invite.is_empty());
}

#[test]
fn directory_policy_and_local_conflicts() {
    for bad in [
        "..",
        ".",
        "../file",
        "a/../b",
        "name:ads",
        "a//b",
        "a/",
        "dir\\file",
        "/etc",
        "con.txt",
        "NUL",
        "x.",
        "secret\u{202e}txt",
        ".lannook-revisions/x",
        "name?",
        "~temp.docx",
    ] {
        assert!(disk::validate_relative(bad).is_err(), "permitted {bad}");
    }
    let t = workspace();
    let root = t.path().join("项目资料");
    fs::create_dir(&root).unwrap();
    let path = root.join("记要.txt");
    fs::write(&path, "原文").unwrap();
    fs::write(root.join(".env"), "secret").unwrap();
    let ro = disk::Share::new(&root, false).unwrap();
    let row = ro.stat("记要.txt").unwrap();
    assert_eq!(ro.list("").unwrap(), std::slice::from_ref(&row));
    assert!(ro
        .write("记要.txt", &row.revision, b"blocked", None)
        .is_err());
    assert!(ro.stat(".env").is_err());
    assert!(ro.open("记要.txt", "stale").is_err());
    ro.stop();
    assert!(ro.stat("").is_err());
    assert!(ro.list("").is_err());
    let share = disk::Share::new(&root, true).unwrap();
    assert!(share
        .write(
            "记要.txt",
            &row.revision,
            b"overwrite",
            Some("stale digest")
        )
        .is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "原文");
    let new = share
        .write("记要.txt", &row.revision, b"new", None)
        .unwrap();
    assert_ne!(new.revision, row.revision);
    assert_eq!(share.list("").unwrap().len(), 1);
    let backup = fs::read_dir(root.join(".lannook-revisions"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(fs::read_to_string(backup).unwrap(), "原文");
    assert!(share
        .write("记要.txt", &row.revision, b"old", None)
        .is_err());
    assert_eq!(fs::read_to_string(path).unwrap(), "new");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn read_only_edit_conflict_revoke_and_download() {
    let t = workspace();
    let (a, b) = connected(t.path()).await;
    let root = t.path().join("Notes");
    fs::create_dir_all(root.join("book")).unwrap();
    let text = root.join("book").join("例子.txt");
    fs::write(&text, "雨停了。").unwrap();
    let path = "book/例子.txt".to_string();
    a.publish_share(1, Some(root.clone()), false).await.unwrap();
    let old = b.lock().remote.share_id.clone().unwrap();
    let row = a.lock().share.as_ref().unwrap().stat(&path).unwrap();
    let doc = b
        .remote_text(1, old.clone(), path.clone(), row.revision.clone())
        .await
        .unwrap();
    assert_eq!(doc["text"], "雨停了。");
    assert!(b
        .write_remote(
            1,
            old.clone(),
            path.clone(),
            row.revision.clone(),
            None,
            b"blocked".to_vec()
        )
        .await
        .is_err());
    a.publish_share(1, Some(root.clone()), true).await.unwrap();
    assert!(b
        .rpc(
            1,
            wire::Call::List {
                share: old,
                path: String::new()
            }
        )
        .await
        .is_err());
    let share = b.lock().remote.share_id.clone().unwrap();
    let digest = doc["digest"].as_str().unwrap().to_string();
    let saved = b
        .write_remote(
            1,
            share.clone(),
            path.clone(),
            row.revision.clone(),
            Some(digest.clone()),
            b"revision 2".to_vec(),
        )
        .await
        .unwrap();
    assert_eq!(fs::read_to_string(&text).unwrap(), "revision 2");
    assert!(b
        .write_remote(
            1,
            share.clone(),
            path.clone(),
            row.revision,
            Some(digest),
            b"lost".to_vec()
        )
        .await
        .is_err());
    let revision = saved["revision"].as_str().unwrap().to_owned();
    b.fetch_shared(1, share.clone(), path.clone(), revision.clone())
        .await
        .unwrap();
    let job = b.lock().receipts[0].id.clone();
    let received = receipt(&b, &job, "completed").await;
    assert_eq!(
        fs::read_to_string(&received.paths[0]).unwrap(),
        "revision 2"
    );
    fs::write(&text, "本地另存的新版本").unwrap();
    assert!(b
        .write_remote(
            1,
            share.clone(),
            path.clone(),
            revision.clone(),
            None,
            b"lost".to_vec()
        )
        .await
        .is_err());
    assert_eq!(fs::read_to_string(&text).unwrap(), "本地另存的新版本");
    let exposed = b.view()["receipts"].to_string();
    assert!(!exposed.contains(t.path().file_name().unwrap().to_str().unwrap()));
    a.publish_share(1, None, false).await.unwrap();
    assert!(b.lock().remote.share_id.is_none());
    assert!(b
        .rpc(
            1,
            wire::Call::List {
                share,
                path: String::new()
            }
        )
        .await
        .is_err());
    a.end(1, None);
    phase(&b, "ended").await;
    assert!(b.live(1).is_err());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn clipboard_two_sided_consent_no_history_no_echo_and_late_copy_wins() {
    let t = workspace();
    let (a, b) = connected(t.path()).await;
    let file = t.path().join("old.txt");
    fs::write(&file, "old").unwrap();
    let new = t.path().join("fresh.txt");
    fs::write(&new, "fresh").unwrap();
    a.clipboard(1, true).await.unwrap();
    assert!(a.offer(1, vec![file.clone()], true).await.is_err());
    *a.board.lock().unwrap() = (3, vec![file.clone()]);
    b.clipboard(1, true).await.unwrap();
    sleep(Duration::from_millis(560)).await;
    assert!(b.lock().receipts.is_empty());
    *a.board.lock().unwrap() = (4, vec![new.clone()]);
    if !cfg!(windows) {
        let reviewed = a.inspect_clipboard(1).await.unwrap();
        a.send_clipboard(1, reviewed["version"].as_str().unwrap())
            .await
            .unwrap();
        let job = b.lock().receipts[0].id.clone();
        assert_eq!(b.lock().receipts[0].status, "offered");
        b.receive(1, job.clone(), false).unwrap();
        receipt(&b, &job, "completed").await;
        assert!(b.board.lock().unwrap().1.is_empty());
        b.copy_files(1, &job, None).await.unwrap();
    }
    eventually(|| !b.board.lock().unwrap().1.is_empty()).await;
    let received = b.board.lock().unwrap().1.clone();
    assert_eq!(fs::read_to_string(&received[0]).unwrap(), "fresh");
    sleep(Duration::from_millis(580)).await;
    assert_eq!(a.lock().receipts.len(), 1);
    assert_eq!(b.lock().receipts.len(), 1);
    let job = b.lock().receipts[0].id.clone();
    let before = b.board_version();
    *b.board.lock().unwrap() = (before + 1, vec![file.clone()]);
    assert!(b.copy_files(1, &job, Some(before)).await.is_err());
    assert_eq!(
        b.board.lock().unwrap().1.as_slice(),
        std::slice::from_ref(&file)
    );
    let binary = t.path().join("other.bin");
    fs::write(&binary, [5, 6, 7]).unwrap();
    assert!(!exchange::automatic_files(std::slice::from_ref(&binary)));
    *a.board.lock().unwrap() = (10, vec![binary.clone()]);
    let reviewed = a.inspect_clipboard(1).await.unwrap();
    assert_eq!(reviewed["files"][0]["name"], "other.bin");
    assert!(!reviewed
        .to_string()
        .contains(t.path().file_name().unwrap().to_str().unwrap()));
    *a.board.lock().unwrap() = (11, vec![file.clone()]);
    assert!(a
        .send_clipboard(1, reviewed["version"].as_str().unwrap())
        .await
        .is_err());
    *a.board.lock().unwrap() = (12, vec![binary]);
    let current = a.inspect_clipboard(1).await.unwrap();
    a.send_clipboard(1, current["version"].as_str().unwrap())
        .await
        .unwrap();
    let manual = b.lock().receipts[0].id.clone();
    assert_eq!(b.lock().receipts[0].status, "offered");
    b.clipboard(1, false).await.unwrap();
    assert!(b.receive(1, manual.clone(), false).is_err());
    assert_eq!(
        a.lock()
            .receipts
            .iter()
            .find(|r| r.id == manual)
            .unwrap()
            .status,
        "cancelled"
    );
    assert!(a.send_clipboard(1, "no consent").await.is_err());
    a.end(1, None);
    phase(&b, "ended").await;
    assert!(!b.lock().clipboard);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "helper process for the loopback integration test"]
async fn peer_child() {
    let root = PathBuf::from(env::var_os("LANNOOK_PAIR_TEST").expect("missing isolated workspace"));
    let b = PeerHub::default();
    let invite = fs::read_to_string(root.join("invitation")).unwrap();
    b.begin(
        0,
        "接收端".into(),
        false,
        Some(invite),
        root.join("收件箱"),
        true,
    )
    .unwrap();
    phase(&b, "review").await;
    fs::write(root.join("code"), b.lock().confirmation.as_bytes()).unwrap();
    b.respond(1, true).unwrap();
    phase(&b, "ready").await;
    eventually(|| b.lock().receipts.len() == 1).await;
    let id = b.lock().receipts[0].id.clone();
    b.receive(1, id.clone(), false).unwrap();
    let files = receipt(&b, &id, "completed").await;
    assert_eq!(files.paths.len(), 2);
    assert_eq!(files.files[0].name, "测试包.bin");
    assert_eq!(fs::metadata(&files.paths[1]).unwrap().len(), 0);
    let bytes = fs::read(&files.paths[0]).unwrap();
    fs::write(root.join("result"), format!("{:x}", Sha256::digest(&bytes))).unwrap();
    phase(&b, "ended").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn verified_batch_across_two_real_processes() {
    let t = workspace();
    let root = t.path();
    let data: Vec<u8> = (0..3_146_017u32)
        .map(|i| (i.wrapping_mul(77) ^ i.rotate_right(7)) as u8)
        .collect();
    let source = root.join("测试包.bin");
    let empty = root.join("空白.txt");
    fs::write(&source, &data).unwrap();
    fs::write(&empty, []).unwrap();
    let a = PeerHub::default();
    a.begin(0, "发送端".into(), false, None, root.join("ingress"), true)
        .unwrap();
    phase(&a, "inviting").await;
    fs::write(root.join("invitation"), &a.lock().invite).unwrap();
    let mut child = std::process::Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "peer::tests::peer_child",
            "--ignored",
            "--nocapture",
        ])
        .env("LANNOOK_PAIR_TEST", root)
        .spawn()
        .unwrap();
    phase(&a, "review").await;
    eventually(|| fs::read_to_string(root.join("code")).is_ok_and(|s| s == a.lock().confirmation))
        .await;
    a.respond(1, true).unwrap();
    phase(&a, "ready").await;
    let id = a.offer(1, vec![source, empty], false).await.unwrap();
    let row = receipt(&a, &id, "completed").await;
    assert_eq!(row.bytes, data.len() as u64);
    assert_eq!(row.bytes, row.total);
    let expected = format!("{:x}", Sha256::digest(&data));
    eventually(|| fs::read_to_string(root.join("result")).is_ok_and(|s| s == expected)).await;
    a.end(1, None);
    eventually(|| child.try_wait().unwrap().is_some()).await;
    assert!(child.wait().unwrap().success());
    let received = fs::read_dir(root.join("收件箱"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(fs::read(received.join("测试包.bin")).unwrap(), data);
    assert_eq!(fs::read_dir(root.join("收件箱")).unwrap().count(), 1);
    println!(
        "OK: 2 processes / {} bytes + empty file / SHA-256: {expected}",
        data.len()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn changed_source_duplicate_names_and_decline_never_publish_partial_batch() {
    let t = workspace();
    let (a, b) = connected(t.path()).await;
    let path = t.path().join("copy.txt");
    fs::write(&path, b"123").unwrap();
    assert!(a
        .offer(1, vec![path.clone(), path.clone()], false)
        .await
        .is_err());
    let offer = a.offer(1, vec![path.clone()], false).await.unwrap();
    b.cancel(1, offer.clone()).await.unwrap();
    assert!(b.receive(1, offer.clone(), false).is_err());
    receipt(&a, &offer, "declined").await;
    let offer = a.offer(1, vec![path.clone()], false).await.unwrap();
    fs::write(&path, b"changed!").unwrap();
    b.receive(1, offer.clone(), false).unwrap();
    receipt(&b, &offer, "failed").await;
    receipt(&a, &offer, "failed").await;
    assert_eq!(fs::read_dir(t.path().join("B")).unwrap().count(), 0);
    assert_eq!(fs::read(&path).unwrap(), b"changed!");
    a.end(1, None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn local_redirector_lists_ranges_rejects_browsers_and_stale_writes() {
    let t = workspace();
    let (a, b) = connected(t.path()).await;
    let root = t.path().join("实验目录");
    fs::create_dir(&root).unwrap();
    let path = root.join("sample.txt");
    fs::write(&path, "0123456789").unwrap();
    a.publish_share(1, Some(root.clone()), true).await.unwrap();
    let share = b.lock().remote.share_id.clone().unwrap();
    let proxy = drive::bridge(b.clone(), 1, share, true).await.unwrap();
    let origin = format!("http://127.0.0.1:{}", proxy.port);
    let folder = format!("{origin}/{}/", proxy.nonce);
    let file = format!("{folder}sample.txt");
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();
    assert_eq!(
        client
            .get(format!("{origin}/no-share/sample.txt"))
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
    assert_eq!(
        client
            .get(&file)
            .header("Origin", "https://example.com")
            .send()
            .await
            .unwrap()
            .status(),
        403
    );
    assert_eq!(
        client
            .get(&file)
            .header("Host", "unexpected.local")
            .send()
            .await
            .unwrap()
            .status(),
        403
    );
    assert_eq!(
        client
            .get(&file)
            .header("Sec-Fetch-Site", "cross-site")
            .send()
            .await
            .unwrap()
            .status(),
        403
    );
    let listing = client
        .request(reqwest::Method::from_bytes(b"PROPFIND").unwrap(), &folder)
        .header("Depth", 1)
        .send()
        .await
        .unwrap();
    assert_eq!(listing.status(), 207);
    assert!(listing.text().await.unwrap().contains("sample.txt"));
    let partial = client
        .get(&file)
        .header("Range", "bytes=2-4")
        .send()
        .await
        .unwrap();
    assert_eq!(partial.status(), 206);
    assert_eq!(partial.text().await.unwrap(), "234");
    assert!(!client
        .put(&file)
        .body("no full read")
        .send()
        .await
        .unwrap()
        .status()
        .is_success());
    assert_eq!(
        client
            .get(&file)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap(),
        "0123456789"
    );
    let put = client.put(&file).body("new data").send().await.unwrap();
    assert!(put.status().is_success(), "PUT returned {:?}", put.status());
    assert_eq!(fs::read_to_string(&path).unwrap(), "new data");
    fs::write(&path, "edits on source").unwrap();
    assert!(!client
        .put(&file)
        .body("overwrite")
        .send()
        .await
        .unwrap()
        .status()
        .is_success());
    assert!(!client
        .delete(&file)
        .send()
        .await
        .unwrap()
        .status()
        .is_success());
    assert!(!client
        .put(format!("{folder}unexpected"))
        .body("create")
        .send()
        .await
        .unwrap()
        .status()
        .is_success());
    assert_eq!(fs::read_to_string(&path).unwrap(), "edits on source");
    a.publish_share(1, None, false).await.unwrap();
    assert!(!client
        .get(&file)
        .send()
        .await
        .unwrap()
        .status()
        .is_success());
    drop(proxy);
    a.end(1, None);
}
