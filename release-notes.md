# LanNook 26.12.28 · 2026 年最后一次更新

今年最后一版把三件常常连在一起的事放进了一次配对里。在家把原片发到工作室，打开对方分享的素材目录，最后把改好的清单复制到另一台电脑。手机依旧扫码就能加入，临时收文件的人无需安装客户端。

[简体中文使用指南](https://github.com/zep4yrs/lannook/blob/v26.12.28/README.md) · [English guide](https://github.com/zep4yrs/lannook/blob/v26.12.28/README.en.md) · [常见问题](https://github.com/zep4yrs/lannook/blob/v26.12.28/docs/FAQ.md)

## 先选适合你的安装包

| 系统 | 发行文件 | 状态 |
| --- | --- | --- |
| Windows x64 | `x64-setup.exe` 或 `x64_en-US.msi` | 正式版。日常安装推荐 EXE，升级沿用原格式 |
| Apple 芯片 Mac | `macOS_arm64_experimental.dmg` | 实验版，手动安装 |
| Intel Mac | `macOS_x86_64_experimental.dmg` | 实验版，手动安装 |
| Debian / Ubuntu x64 | `Linux_amd64_experimental.deb` | 实验版，包管理器安装 |
| 兼容的 Linux x64 桌面 | `Linux_x86_64_experimental.AppImage` | 实验版，授予执行权限后启动 |
| 手机、平板与临时访客 | 使用浏览器 | 和电脑处在同一可信网络后扫码 |

下载后请使用同名文件对应的 SHA-256 值校验。Windows 使用项目自签名证书，系统可能提示无法验证发布者。macOS 为临时签名，未经过 Apple 公证，设备策略可能阻止运行。请保留系统安全设置。实验安装包不通过本版自动更新通道分发。

## 两台电脑，配对之后可以做什么

- **异地互传。** 两边打开「跨设备」，选择相同模式。一端生成有效期 5 分钟的一次性邀请，另一端加入。通过可信渠道逐位核对，两边在 90 秒内确认相同的 6 位数字。局域网模式使用本地地址，异地模式按网络情况直连或使用加密中继。
- **文件直传。** 接收方先看文件清单，确认后才传。每批至多 256 个文件。应用检查长度和 SHA-256，整批完成后再放进独立目录，便于找到同一次交付的全部文件。
- **跨设备磁盘。** 只共享选中的目录，默认只读。对方能查找和下载需要的文件。另行授权后，可编辑小型 UTF-8 文本。保存前检查原件，有冲突时保留草稿，成功写回时在原目录保存旧版。Windows 可临时映射盘符。
- **文件接力。** 双方开启本次授权后复制文件。Windows 可以自动处理 256 MiB 以内的常见格式。macOS 和 Linux 采用手动发送与接收。文字和未保存的截图不会跟着发送。关掉任一端的授权就能停止接力。

## 给几台设备发同一份文件

首页增加多设备分发，一次选好文件，各台设备分开接收。发给三个人，其中一人临时离线，只需给这一人补发。对方主动拒绝的任务不会自动重发。

桌面和手机增加带操作的轻提示。首次接入可前往授权，传输中可查看进度，完成后可定位记录。手机来件保留入口，先看清单再决定是否下载。桌面帮助和手机帮助分别按照实际操作编写。

## 本次修复

- 网页端重试保留已上传分块，批次未完成时避免提前展示完整交付。更换网络后刷新连接地址和本地发现信息。
- 修正手机收件提示覆盖入口的问题。调整了窄窗口、英文界面和深色主题下的展示。
- 修复 Linux 文件剪贴板生命周期问题。系统托盘不可用时，保留主窗口操作路径。
- 更新应用依赖，增加版本号一致性检查、安装包签名验证工具及按架构构建的发布流程。

## 升级前请留意

先完成手头传输，退出旧应用并备份重要文件和应用数据。新版本会再次展示更新后的使用与隐私说明。接收路径和设备授权请在升级后复核。

局域网浏览器服务使用 HTTP 和 WebSocket，只适合可信专用网络。不要把浏览器端口转发至公网。两台电脑异地配对使用独立连接，可能经过 iroh 的公共发现与中继服务。停止网页服务和断开桌面配对需要分别操作。

桌面配对暂不支持离线投递或跨会话续传。共享目录不会自动双向同步。Windows 映射需要 WebClient，部分桌面编辑器依赖重命名，建议先另存本地。Linux 文件接力取决于桌面会话与文件管理器。如遇异常，请通过「文件直传」收发。

---

## English · Final release of 2026

Pair two desktops once to transfer batches, browse a shared folder or hand off copied files. Phones still join a trusted local host through a browser with no mobile installation.

- **Paired desktops.** Choose LAN-only or internet mode. Private invitations last five minutes. Both parties compare six digits and confirm within 90 seconds. Internet mode may use a direct connection or an encrypted relay.
- **Verified delivery.** Review an incoming batch, then receive up to 256 files in a dedicated folder after length and SHA-256 checks. Incomplete batches need a new invitation after the session ends.
- **Folder sharing.** Start read-only, allow edits explicitly and retain the previous version on successful saves. Windows can map a temporary drive letter. Editing is limited to supported existing files.
- **File clipboard.** Enable it at both ends. Windows supports automatic handoff for eligible files up to 256 MiB combined. Use manual controls on macOS and Linux. Plain clipboard text stays local.
- **Group delivery.** Follow each recipient and retry just the missing one. Desktop and phone notifications lead to approval, progress or the saved record. The mobile inbox remains available after a notification disappears.

Windows x64 EXE and MSI are the standard packages, signed with the project's self-signed certificate. Windows may report an untrusted publisher. Apple silicon and Intel DMGs, Linux amd64 DEB and x86-64 AppImage are experimental, manually updated builds. macOS packages are ad-hoc signed without Developer ID or Apple notarization. Linux clipboard interoperability depends on the desktop. Check the matching SHA-256 entry before installing.

Complete transfers and back up important data first. The local browser service uses HTTP and WebSocket on trusted private networks. Keep its port off the internet. Desktop pairing runs independently and may use public discovery and relay infrastructure. Disconnect the paired session separately when finished.