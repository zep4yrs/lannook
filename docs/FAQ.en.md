# LanNook frequently asked questions

**For 26.12.28** · [Downloads and installation](../README.en.md#download) · [Illustrated release notes](releases/v26.12.28.md) · [简体中文](FAQ.md)

Identify your connection first. A QR code or a PIN in a browser is a **local browser session**. An invitation exchanged between two desktop apps under Connect PCs creates a **paired desktop session**. They have separate permissions, network requirements and activity records.

## Installation and first launch

### Which file should I download?

Use the EXE on a typical x64 Windows computer. Keep the MSI if that is how the app was installed. On a Mac, check About This Mac. Choose `arm64` for M-series chips or `x86_64` for Intel. Linux packages target `x86_64` desktops. Prefer the DEB on compatible Debian or Ubuntu systems. Other compatible desktops can try the AppImage. Phones join in a browser with no account.

### Do I need the signature files or source archives?

An ordinary install requires one matching package. `SHA256SUMS.txt` lists checksums, and the Windows updater uses `latest.json` and `.sig` files. The automatically generated Source code archives contain the project source. If that is what you received, open the release assets on [CNB](https://cnb.cool/feng-qiao/lannook/-/releases/tag/v26.12.28) or [GitHub](https://github.com/zep4yrs/lannook/releases/tag/v26.12.28) and choose the installer for your system and processor.

### Windows cannot trust the publisher, or macOS cannot verify the developer. What should I do?

Windows packages carry the project's self-signed certificate. The Mac app is ad-hoc signed without Apple notarization. Check the source and [checksum](signing.md) before proceeding. If the source is unknown, the checksum differs or device policy blocks installation, stop. Keep security controls enabled. Consult your administrator on a managed computer.

### Can I upgrade an existing installation?

Finish transfers, quit the app including its tray process and back up your received files and application data. Install the same format again. Windows has a manual update check in About. Older releases may need a fresh download. Update experimental macOS and Linux builds manually. Review the revised usage and privacy notice at startup. See the [LYNQO migration page](migrations/lynqo-to-lannook.md) for legacy data.

## Scanning and permissions

### Why won’t my phone load the QR link on the same Wi-Fi?

1. Open Connect device and check the service and displayed address. On a phone, `localhost` and `127.0.0.1` refer to the phone itself.
2. When Ethernet, Wi-Fi, hotspot and virtual interfaces coexist, choose the address reachable from your phone. Scan a fresh code after switching networks.
3. Check Network diagnostics for the listener and system status. The default port is TCP `53317`. Use the actual address shown. A successful host self-test only confirms the local side.
4. Guest Wi-Fi, campus and corporate networks can isolate clients. Test with a personal hotspot. Restrict any firewall permission to the required app on a trusted private network.

### Are a connection link, a PIN and desktop verification digits interchangeable?

No. The complete local link contains a connection token. The QR code opens it. A browser PIN is a one-time alternative valid for five minutes. The six digits in a desktop pairing are for both people to compare independently. Keep all three out of public screenshots and group messages.

### My phone is waiting for approval and no dialog appeared. Where is the request?

Open the notification action or go to Devices on the host. Check the name, IP and request time before granting access. Changing browsers, using private browsing or clearing site information can require fresh approval.

### How do I revoke access?

Select the device under Devices. End temporary access or revoke trust as appropriate. Temporary approval can last for the session or a selected duration. Rotating the connection code affects how devices join. Review existing authorizations separately. Avoid granting persistent trust on borrowed devices.

## Transfers and recovery

### If one person missed a batch, will everyone receive it again?

Retry on the affected recipient’s row and check the confirmation. People who already received the files do not get a new invitation. If the original files moved or changed, choose them again and review the recipient list. A deliberate decline does not trigger automatic retries.

### Why does the browser show 100% and still wait for confirmation?

The host still has to verify chunks, finish writing and record the result. Wait for the final acknowledgment. If it is missing, check the result and look in Received Files on the host before starting another upload. Resending immediately can create a duplicate copy.

### What can I resume after disconnecting?

Keep the original browser tab open, recover the network and resume missing chunks. If the host paused the transfer, resume it on the computer first. A closed tab may lose access to the selected source files. Check what arrived before choosing them again. An interrupted desktop pairing requires a new session and a new offer for any incomplete batch.

### Can two phones exchange files?

Yes. Both join the same trusted desktop host. Select the second phone as the destination on the first. The host can access the file contents. Once the first upload reaches the computer, the second phone must still accept and finish downloading. Leave the host running.

### Where did my files go? Why are there several rows for one request?

Received Files shows one entry per file. Search by name or sender, filter by type and use the reveal action. Changing the receive folder does not move past downloads. Paired desktop transfers use a separate directory for each batch. On a phone, check the browser’s downloads or the system file manager.

### Does removing history delete the actual files?

Removing a record leaves local files intact. A batch shares a history entry across several files. Startup attempts to purge local transfer records older than 30 days. To reclaim storage, inspect the receive folder and any previous versions kept for shared files.

### How do I investigate a slow transfer?

Check source reads, available bandwidth, destination space and the configured download rate. Multiple recipients share network capacity. For paired computers, check whether the current path is direct or relayed. Try the same small test file to a single device on the local network. Speeds shown in screenshots are examples.

## Pairing, folders and clipboard

### Should I expose port 53317 to enable remote pairing?

No. That port serves local browsers. Open Connect PCs on both computers and choose the same mode. Join within five minutes and confirm the same six digits on both screens within 90 seconds. Network policy or unavailable discovery and relay services can still prevent a connection.

### Are third parties involved? Do both devices have to remain online?

Browser sessions use HTTP and WebSocket without TLS on your trusted LAN. Desktop pairing uses a separate encrypted connection. Local network mode disables public discovery and relays. Internet mode can use iroh infrastructure and encrypted relays. Service operators may observe metadata such as addresses, times and traffic volume. Both computers need to remain online. There is no offline inbox.

### How much of my disk can a visitor see?

Sharing covers eligible files and subdirectories in the selected folder and starts read-only. Prepare a dedicated folder. Keep home directories, credentials and unrelated synchronized content outside it. Links, hidden entries and some special names are filtered. Split directories containing more than 5,000 visible items. Revocation stops future access but cannot recall copies already downloaded.

### How do I resolve a conflict when saving?

Keep your draft, reopen the latest version, reconcile changes and save again. Previous versions live in `.lannook-revisions` next to the original and are managed by its owner. The built-in editor supports UTF-8 text up to 1 MiB. Back up important originals separately.

### Why can I read a mapped drive but not save to it?

Windows mapping uses WebClient for a temporary drive. Write-back requires a complete prior read of an existing file up to 16 MiB. Editors that create a temporary file and rename it cannot use that save pattern on the mapping. Download a local copy and edit it there. On macOS and Linux use the in-app folder browser and supported text editor.

### Why can’t I paste after enabling clipboard handoff?

Copy actual files in a file manager. Plain text, unsaved screenshot pixels and folders are excluded. See the [Windows extension and size limits](../README.en.md#clipboard). On macOS and Linux send copied files manually, accept them and use Copy files in the session. Keep the Linux app open. If the desktop cannot exchange file lists, use File transfer.

### Why are paired computers still connected after I stopped the service?

Stop service controls the local browser host. Choose Disconnect in Connect PCs to end the separate desktop connection. Closing to tray may leave the process running. To end all access, check the host, the paired session and the tray process.

## Reporting a problem

Search [existing issues](https://github.com/zep4yrs/lannook/issues) first. A useful report can follow this outline.

```text
Application version and package filename
OS, CPU, browser or file manager on both ends
Feature and network mode
Shortest reproducible steps
Expected and actual outcome
How often it happens, and what works in comparison
Redacted error text, approximate time and screenshots
```

Hide real names, addresses, QR codes, tokens, pairing digits, invitations, personal paths, file contents and device identifiers. Keep raw databases and unreviewed logs out of public reports.