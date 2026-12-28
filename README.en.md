<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="94" height="94" alt="LanNook" />
</p>

<h1 align="center">LanNook</h1>
<p align="center"><strong>Scan to share with a phone. Pair two computers to keep working.</strong></p>
<p align="center">Move original photos off a phone, hand out the same files to a group, or pick up a document on another computer.</p>
<p align="center">
  <strong>26.12.28</strong> · <a href="https://cnb.cool/feng-qiao/lannook/-/releases/tag/v26.12.28">Download on CNB</a> · <a href="https://github.com/zep4yrs/lannook/releases/tag/v26.12.28">Download on GitHub</a> ·
  <a href="docs/releases/v26.12.28.md">Year-end release</a> ·
  <a href="docs/FAQ.en.md">Troubleshooting</a> ·
  <a href="README.md">简体中文</a>
</p>

![Sending a batch to two phones and a workstation](docs/images/26.12.28/en-dispatch.png)

LanNook is an open-source desktop app for sharing files. One computer can host a private-network session for phones, tablets and browsers. With the app on both computers, a single pairing lets you exchange files, open a folder the other person chooses to share, and copy files between machines. No account is required.

## What changed in 26.12.28

**The final release of 2026 brings a new desktop and mobile interface.** [See the illustrated changelog](docs/releases/v26.12.28.md)

- **Desktop.** Pick devices alongside your queue. Inspect a task without leaving the list, browse received files in a grid or list, and find permissions under each device. The icon, device illustrations, connection panel, settings and help have all been refreshed.
- **Mobile web.** Send, Transfers and Help have their own destinations. Open an incoming request at your convenience and retry just the missing chunks after an interrupted upload.
- **Group delivery.** Track one route per recipient. Retry a single device without sending another invitation to everyone else.
- **Paired desktops.** Connect across networks, browse an authorized folder and hand off copied files. Windows is the primary release. Apple silicon, Intel Mac and Linux x64 packages are experimental.

*Screenshots use the shipping interface with staged device names, files, pairing information and speeds.*

[Downloads](#download) · [First transfer](#quickstart) · [Multiple devices](#dispatch) · [Pair computers](#pairing) · [Shared drive](#drive) · [Clipboard](#clipboard) · [Privacy and storage](#privacy) · [Limits](#limits) · [Troubleshooting](#troubleshoot) · [Develop and build](#development)

<a id="download"></a>
## Choose an installer

Choose the row for your system and processor, then download one copy from CNB or GitHub. Both sites serve identical files.

| System | Processor | Download for 26.12.28 | When to use it |
| --- | --- | --- | --- |
| Windows | Intel or AMD x64 | **EXE installer** · [CNB](https://cnb.cool/feng-qiao/lannook/-/releases/download/v26.12.28/LanNook_26.12.28_x64-setup.exe) / [GitHub](https://github.com/zep4yrs/lannook/releases/download/v26.12.28/LanNook_26.12.28_x64-setup.exe) | Recommended per-user install. English and Simplified Chinese setup |
| Windows | x64 | **MSI package** · [CNB](https://cnb.cool/feng-qiao/lannook/-/releases/download/v26.12.28/LanNook_26.12.28_x64_en-US.msi) / [GitHub](https://github.com/zep4yrs/lannook/releases/download/v26.12.28/LanNook_26.12.28_x64_en-US.msi) | Windows Installer environments. Choose one Windows package |
| macOS · Experimental | Apple silicon, M series | **ARM64 DMG** · [CNB](https://cnb.cool/feng-qiao/lannook/-/releases/download/v26.12.28/LanNook_26.12.28_macOS_arm64_experimental.dmg) / [GitHub](https://github.com/zep4yrs/lannook/releases/download/v26.12.28/LanNook_26.12.28_macOS_arm64_experimental.dmg) | Check the chip in About This Mac |
| macOS · Experimental | Intel | **Intel DMG** · [CNB](https://cnb.cool/feng-qiao/lannook/-/releases/download/v26.12.28/LanNook_26.12.28_macOS_x86_64_experimental.dmg) / [GitHub](https://github.com/zep4yrs/lannook/releases/download/v26.12.28/LanNook_26.12.28_macOS_x86_64_experimental.dmg) | Built separately for Intel Macs |
| Linux · Experimental | Debian or Ubuntu family, x86-64 | **AMD64 DEB** · [CNB](https://cnb.cool/feng-qiao/lannook/-/releases/download/v26.12.28/LanNook_26.12.28_Linux_amd64_experimental.deb) / [GitHub](https://github.com/zep4yrs/lannook/releases/download/v26.12.28/LanNook_26.12.28_Linux_amd64_experimental.deb) | Manage dependencies and removal with your package manager |
| Linux · Experimental | Compatible x86-64 desktop | **x86-64 AppImage** · [CNB](https://cnb.cool/feng-qiao/lannook/-/releases/download/v26.12.28/LanNook_26.12.28_Linux_x86_64_experimental.AppImage) / [GitHub](https://github.com/zep4yrs/lannook/releases/download/v26.12.28/LanNook_26.12.28_Linux_x86_64_experimental.AppImage) | Keep the file and launch it directly |
| iOS, iPadOS, Android or another computer | Current web browser | No installation | Scan the QR code under Connect device on a trusted LAN |

**SHA-256 checksums**　[CNB](https://cnb.cool/feng-qiao/lannook/-/releases/download/v26.12.28/SHA256SUMS.txt) / [GitHub](https://github.com/zep4yrs/lannook/releases/download/v26.12.28/SHA256SUMS.txt)　·　**All release assets**　[CNB](https://cnb.cool/feng-qiao/lannook/-/releases/tag/v26.12.28) / [GitHub](https://github.com/zep4yrs/lannook/releases/tag/v26.12.28)

### Install or upgrade

**Windows.** Run the EXE and choose a language. The app needs WebView2. For an existing MSI installation, keep using the MSI. Windows may show an untrusted publisher because the project uses its own self-signed certificate. Verify the source and checksum first. Use Check for updates in About. If an older version cannot reach the feed, download the matching installer from the release page.

**macOS.** Open the DMG for your processor, then drag LanNook to Applications. If prompted, allow Local Network access when connecting nearby devices. The application carries an ad-hoc signature. It has no Apple Developer ID signature or Apple notarization. macOS or an administrator may prevent it from launching. Follow the policy of your device and keep system protections enabled. [Apple’s guidance on opening apps](https://support.apple.com/en-us/102445)

**Linux.** Run `uname -m` and confirm `x86_64`. Use one of the following options from your download directory.

```bash
# Debian or Ubuntu family
sudo apt install ./LanNook_26.12.28_Linux_amd64_experimental.deb
```

```bash
# AppImage
chmod +x LanNook_26.12.28_Linux_x86_64_experimental.AppImage
./LanNook_26.12.28_Linux_x86_64_experimental.AppImage
```

Use a graphical desktop. The DEB relies on the system package manager for WebKitGTK and related libraries. AppImage compatibility depends on the host distribution. If FUSE is missing, use the DEB where supported or consult the [AppImage FUSE guide](https://docs.appimage.org/user-guide/troubleshooting/fuse.html). The window remains available on desktops without a working tray. macOS and Linux users should **update manually**. No native mobile, 32-bit, Linux ARM or Windows ARM installer is included.

<details>
<summary><strong>Verify the downloaded file</strong></summary>

Get `SHA256SUMS.txt` from the same release. Compare the complete hexadecimal result with the line for the exact filename. Substitute your own architecture if needed.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\LanNook_26.12.28_x64-setup.exe
```

```bash
# macOS
shasum -a 256 LanNook_26.12.28_macOS_arm64_experimental.dmg
# Linux
sha256sum LanNook_26.12.28_Linux_amd64_experimental.deb
```

Stop if the checksum differs and download a fresh copy from the project. The Windows `.sig` files are detached updater signatures. An ordinary installation only needs the EXE or MSI. See [signing and verification](docs/signing.md) for the distinction between installer signatures and updater verification.

</details>

<details>
<summary><strong>Keep your files and settings when moving from LYNQO</strong></summary>

Finish active transfers, quit the app including its tray process, and back up the [data directory](#storage) and important received files. Record your receive path. The application identifier remains `com.lynqo.desktop`. On launch, LanNook attempts to move legacy entries where there is no conflicting destination. If a migration fails, preserve both folders and inspect them before restoring anything. See the [migration guide](docs/migrations/lynqo-to-lannook.md).

Review the revised usage and privacy information before starting the browser service. If an old browser link no longer works, scan a fresh code. Both computers need a desktop version that includes Connect PCs.

</details>

<a id="quickstart"></a>
## Your first transfer

| Task | Start here | What the other end needs |
| --- | --- | --- |
| Send phone photos to a computer | Connect device on the desktop | Camera and browser |
| Distribute files to a group | Home → Multiple devices | Each recipient joins and accepts independently |
| Move a file between two phones | Join both phones to the same computer | Keep the host and both browser tabs online |
| Retrieve a file from another computer | Connect PCs → Shared drive | Desktop app and a folder explicitly shared by its owner |
| Work across networks | Connect PCs → Over the internet | Desktop app on the other computer and a way to compare digits |
| Copy files across desktops | Connect PCs → Clipboard | Both people enable handoff for this pairing |

### Phone to computer

1. Open LanNook and confirm the local service is running. Select **Connect device**. If multiple network interfaces appear, choose the one reachable from the phone.
2. Connect the phone to the same trusted Wi-Fi or the computer's hotspot. Scan the QR code and open the link in a regular browser. Alternatively open the displayed address and enter the one-time six-digit PIN.
3. On the computer, open the notification action or go to **Devices**. Check the device name, IP address and request time. Grant only the access period you need.
4. Choose the destination computer on the phone, select files and confirm the list. Keep the tab in the foreground for large uploads.
5. Open **Received Files** on the computer. Search by sender or filename and use the reveal action to open the destination.

<p align="center">
  <img src="docs/images/26.12.28/en-phone-home.png" width="30%" alt="Select a destination in the mobile browser" />
  <img src="docs/images/26.12.28/en-phone-send.png" width="30%" alt="Review the selected files and total size" />
  <img src="docs/images/26.12.28/en-phone-receive.png" width="30%" alt="Check the incoming list before downloading" />
</p>

### Computer to phone

On Home, select an online device. Drop files into the target or use the file picker. Check the recipient and send. On the phone, open the incoming notification or the pending request at the top of the page. Accept after checking the filenames. The browser decides where downloads go and may request permission for multiple files.

### Phone to phone

Join both browsers to the same trusted host computer. Pick the second phone from the first phone’s destination list. The first upload goes to the host. The second phone then accepts and downloads the files. **An upload reaching the host is only the first part of delivery.** Keep the computer active until the recipient has the files. The host can access the contents.

<a id="dispatch"></a>
## Send once to several devices

After a shoot, you might need to send the same call sheet, preview video and notes to a photographer, an editor and an assistant.

1. Confirm all three browsers are online and approved in Devices. Switch Home to **Multiple devices**, then select the recipients individually or choose **Select online devices**.
2. Add the files once and check the names and recipient count. If you see an unfamiliar device, deselect it and review its authorization.
3. Send the batch. Each person has a separate request and progress state. One person going offline need not interrupt the rest.
4. Retry a failed, expired or withdrawn request for just that recipient. Check the confirmation before sending again. An explicit decline is respected. Pick the files again if the originals moved or changed.
5. Reopen the most recent distribution to check the result after leaving the page.

For an interrupted browser upload, keep the source tab open, restore connectivity and resume the missing parts. Resume a host pause from Transfer Center first. A closed tab may lose access to the original files. Check what arrived before selecting the files again.

<a id="pairing"></a>
## Pair two computers

![Choose a network mode and create or join an invitation](docs/images/26.12.28/en-connect.png)

Open **Connect PCs** on both computers. The QR code in Connect device serves browsers on a local network.

| Mode | Use it when | Connection path |
| --- | --- | --- |
| Local network | The computers share a reachable local network | Uses local addresses from the invitation with public address lookup and relays disabled |
| Over the internet | The computers are in separate locations | iroh services help find the other endpoint. The connection can be direct or use an encrypted relay. Both apps stay online |

1. On the inviting computer, confirm the device name, receive path and mode. Create an invitation and share it privately. It contains connection details and expires after **five minutes**.
2. On the second computer, choose **Join**, select the same network mode and paste the complete invitation.
3. Compare all six digits in person or over an independently trusted call. Both people must confirm within **90 seconds**. Reject any mismatch or unexpected device.
4. Check the peer and current path at the top. Use **File transfer** to send a batch. The recipient reviews and accepts it in the session. Network conditions can change the route.
5. Choose **Disconnect** when finished. **Stop service** controls the separate local browser host. Ending one connection type leaves the other under your control.

<details>
<summary><strong>Review a batch and understand when it becomes visible</strong></summary>

![A pending desktop transfer and the current session history](docs/images/26.12.28/en-receive.png)

LanNook stages received files, checks each length and SHA-256 digest, and moves the complete group into the receive folder under a dated name with a random suffix. For a failed check, changed source, full disk or cancellation, inspect the destination and start another transfer. Desktop pairing does not resume a partial batch across sessions.

</details>

<a id="drive"></a>
## Share a working folder

![Browse an authorized folder on the left and choose a local share on the right](docs/images/26.12.28/en-drive.png)

Let an editor select footage directly from a folder containing only the files intended for the shoot.

**Owner.** Choose a dedicated folder in Shared drive and check the full path. Access starts read-only and includes eligible files in subfolders. Move unrelated material out of the tree. Check especially for credentials, configuration files and synchronized folders.

**Visitor.** Open the other person’s folder, search the current directory, refresh or download a local copy. The app filters links, hidden entries and certain filenames that are unsafe to exchange across systems. Ask the owner to check paths and permissions if an item is missing.

**Editing.** With explicit permission, the built-in editor can save existing UTF-8 text files up to 1 MiB. Saving checks the original. If it changed, keep your draft, reopen the latest version and reconcile the differences. A successful write keeps the previous version in `.lannook-revisions` beside the original. The owner manages these copies. Try a disposable file first.

**Drive mapping on Windows.** Map an available drive letter while paired. This requires Windows WebClient. The local redirector uses the loopback interface and the paired connection. The other computer does not need an open WebDAV port. Write-back is limited to existing files already read in full, up to 16 MiB. Creation, deletion, renaming and save-by-replacement are unsupported. Use a local copy with editors that create temporary files.

**Revocation.** Ending the share or disconnecting invalidates the mapping. Previously downloaded copies remain on the other computer. For synchronized folders, permanent backups or automatic conflict merging, use a separate workflow.

<a id="clipboard"></a>
## File clipboard handoff

![Dark mode with per-session clipboard authorization and recent files](docs/images/26.12.28/en-handoff.png)

| Step | Windows | macOS and Linux experimental builds |
| --- | --- | --- |
| Enable | Both computers enable handoff for this session | Same requirement |
| Send | Copy in Explorer. Eligible new copies can transfer automatically. Manual sending is also available | Copy in the file manager, choose **Send copied files** and review the list |
| Receive | Eligible automatic transfers are saved locally. Review other incoming requests | Accept, then use **Copy files** in the session |
| Paste | Press `Ctrl+V` in the destination folder | Use `⌘V` in Finder or usually `Ctrl+V` on Linux |

Only file lists participate. Plain clipboard text, unsaved screenshot pixels and whole folders are excluded. **A text file containing a password is still a file.** Be mindful of what you copy while handoff is enabled.

Windows automatic handoff considers only new copies up to **256 MiB combined** with these extensions — `txt`, `png`, `jpg`, `jpeg`, `webp`, `gif`, `mp4`, `mov`, `webm`, `mp3`, `wav`, `flac`, `heic` and `pdf`. A filename cannot establish whether the contents are safe.

If you copy something else during delivery, use the session record to copy the saved files again. On X11 keep the application open until you paste. Some Wayland desktops and file managers do not exchange file lists reliably. Use File transfer and open the receive folder if necessary. Disabling handoff at either end stops new handoffs and cancels pending handoff jobs. Saved files remain available.

<a id="privacy"></a>
## Network, permissions and storage

| Credential | Purpose | If something looks wrong |
| --- | --- | --- |
| Local QR code or complete link | Lets a nearby browser request access. The link contains a connection token | Refresh the connection details and separately revoke any unwanted device access |
| Browser PIN | A one-time alternative to scanning, valid for five minutes | Generate a new PIN on the host. Repeated failures trigger a temporary lockout |
| Desktop invitation and confirmation digits | Identify the intended computer during a single pairing | Reject the connection, start again and compare the digits over a trusted channel |

The browser host defaults to TCP `53317`. Check Connect device for the actual address. Local browser transfers use HTTP and WebSocket **without TLS**. Only use a trusted private network. Never forward this port to the public internet. Keep approval enabled for new devices. Choose a session, one hour, one day or seven days as appropriate. Trust only a browser you control and revoke access under Devices when finished.

Desktop pairing uses an independent encrypted [iroh connection](https://docs.rs/iroh/latest/iroh/). Internet discovery and relay services may see metadata such as network addresses, time and traffic volume. Network policies can prevent a connection. Choose Local network to avoid public discovery and relays for the pairing. Checking for Windows updates contacts GitHub.

<a id="storage"></a>
### Where the data lives

| Data | Location or retention |
| --- | --- |
| Files received on the computer | `%USERPROFILE%\Downloads\LanNook` on Windows or `~/Downloads/LanNook` on macOS and Linux by default. A chosen receive path takes precedence |
| Browser downloads | Browser or system download location |
| Settings, trusted devices and history | `%APPDATA%\LanNook` on Windows or `~/.config/LanNook` on macOS and Linux. The database is `lannook.db`. Logs live under `logs/` |
| Local history | Startup attempts to remove transfer entries older than 30 days. Removing a batch record leaves the saved files intact |
| Paired session | Up to 80 recent entries in memory. Pairing again or exiting clears the session history. Local copies remain |
| Earlier versions | The owner manages `.lannook-revisions` next to the edited file |

Changing the receive location affects future transfers. If close-to-tray is enabled, closing the window can leave the app running. To end all access, revoke the share, disconnect the peer, stop the browser host and quit the app. Back up any files you want to keep before removing application data.

<a id="limits"></a>
## Limits in this release

These values describe validation limits. Free space, browser memory, filesystem constraints and network conditions determine what is practical.

| Area | Behavior |
| --- | --- |
| Browser uploads | 10 GiB per file by default, adjustable in Settings. Up to 1,000 files per request, 512 KiB chunks, 100,000 chunks in total and 50 active transfers per device |
| Browser downloads | Set the host download rate limit to 0 to turn off throttling. The browser may ask before saving multiple files |
| Desktop transfer | 1–256 regular files, at most 4 TiB combined. Names must be unique ignoring case. Archive folders first |
| Paired queue | One connected computer, up to 16 outstanding requests and 3 concurrent downloads |
| Folder access | 5,000 visible items per directory, 1 MiB for UTF-8 text edits and 16 MiB for Windows mapped write-back |
| Auto handoff | Opt-in on both ends, 256 MiB combined for supported files. Use manual controls on macOS and Linux |
| Recovery | Browser uploads can retry missing chunks. Paired sessions require both parties online. Re-offer incomplete batches after disconnecting |

<a id="troubleshoot"></a>
## Where did it stop?

| Symptom | Check first | Next step |
| --- | --- | --- |
| Phone cannot load the link | Same LAN and correct active network adapter | Open Network diagnostics. Check the displayed endpoint and application firewall permission on your private network |
| Waiting for access | Pending requests in Devices | Confirm the name, IP and time. A different browser profile can require fresh approval |
| No incoming dialog | Pending request at the top of the page or notification | Open the request and review the files before accepting |
| Transfer stopped | Both endpoints online and free space available | Resume in the original tab or retry only the missing recipient |
| Pairing fails | Matching desktop modes and versions | Check clocks and network policy. Generate a fresh invitation |
| Read works but save fails | Editing permission, file size, encoding and change status | Preserve the draft, reopen the file or save locally |
| No drive letter | Windows WebClient availability | Browse directly in Shared drive |
| Linux cannot paste | Real files copied in a file manager, app still running | Copy the saved files again or use File transfer |

See the [full FAQ](docs/FAQ.en.md). For an [issue report](https://github.com/zep4yrs/lannook/issues/new), include the versions, OS, CPU architecture, connection mode, steps, expected outcome, actual outcome and a redacted error. Keep QR codes, invitations, full connection links, confirmation digits, personal paths, device identifiers and database files private.

<a id="development"></a>
## Develop and build

Use Node.js 24, npm and stable Rust. Install the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your host. Windows requires MSVC, the Windows SDK and WebView2. macOS requires Xcode command line tools. Debian-based Linux builds use WebKitGTK 4.1, AppIndicator, librsvg, OpenSSL, libxdo and patchelf.

```bash
git clone https://github.com/zep4yrs/lannook.git
cd lannook
git switch --detach v26.12.28
npm ci
npm run tauri -- dev
```

For contributions, start a working branch from the intended base. `npm run dev` starts the Vite frontend alone. File selection, the local host, clipboard and tray require Tauri. Use the Connect device address to test a phone. Port `1420` belongs to Vite.

### Source map

| Location | Responsibilities |
| --- | --- |
| [Pages](src/pages) and [layouts](src/layouts) | Desktop and browser flows, navigation, pending requests |
| [Peer components](src/components/peer) and [session store](src/stores/peer.ts) | Pairing workspace, transfers, clipboard authorization and directory state |
| [Services](src/services) and [stores](src/stores) | Native commands, browser requests, WebSocket events and application state |
| [Content](src/content) and [localization](src/i18n) | Help, usage and privacy information, Chinese and English UI |
| [Server](src-tauri/src/server) and [transfer](src-tauri/src/transfer) | Local browser host, authorization, chunks, checks and recovery |
| [Desktop pairing](src-tauri/src/peer) | `link` for connections, `wire` for messages, `exchange` for batches, `disk` for shared paths, `drive` for local mapping and `clipboard` for handoff |
| [Storage](src-tauri/src/storage) and [commands](src-tauri/src/commands) | SQLite, host settings, diagnostics and lifecycle |
| [Browser integration tests](src-tauri/tests/e2e.rs) and [paired tests](src-tauri/src/peer/tests.rs) | Loopback servers, device approval, fault recovery, process-to-process delivery and conflicting saves |

### Checks and packaging

```bash
npm run check:version -- v26.12.28
npm run lint
npm run test:unit
npm run build
npm audit
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets --all-features -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
# Requires cargo-audit
cargo audit --file src-tauri/Cargo.lock
```

Local test packages do not require project signing keys. Create a temporary `local-build.json` in the repository root with the contents below. It suppresses the creation of signed updater artifacts for this build and leaves the embedded verification key unchanged.

```json
{ "bundle": { "createUpdaterArtifacts": false } }
```

```bash
# Choose one command for your host
npm run tauri -- build --bundles nsis,msi --config ./local-build.json -- --locked
npm run tauri -- build --bundles app --config ./local-build.json -- --locked
npm run tauri -- build --bundles deb,appimage --config ./local-build.json -- --locked
```

By default, output is under `src-tauri/target/release/bundle/`. Explicit targets add a target triple and `CARGO_TARGET_DIR` overrides the output root. The [native experimental build workflow](.github/workflows/publish-desktop.yml) checks versions, runs frontend and backend tests, inspects packages, checks cold start and hashes the artifacts. The smoke test checks process liveness and database creation. Physical device testing is still needed for network conditions, desktop permissions and file clipboard behavior.

## Contribute

[Contribution guide](CONTRIBUTING.en.md) · [Release checks](docs/testing/v26.12.28.md) · [26.12.28](docs/releases/v26.12.28.md) · [26.4.0](docs/releases/v26.4.0.md) · [26.3.0](docs/releases/v26.3.0.md) · [All releases](https://github.com/zep4yrs/lannook/releases)

Maintained by **fengqiao** on [GitHub](https://github.com/zep4yrs/lannook) and [CNB](https://cnb.cool/feng-qiao/lannook). Use a minimal reproduction and ask the maintainer for a private channel before sharing sensitive details.

LanNook is distributed under the [GNU General Public License v3.0 only](LICENSE) (`GPL-3.0-only`). Third-party components retain their own licenses. See [third-party notices](THIRD_PARTY_LICENSES.md).
