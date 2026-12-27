# LanNook 26.12.28｜从选中设备，到确认送达

**2026 年 12 月 28 日 · 2026 年最后一次更新**

这次打开 LanNook，最先看到的是重做的发送首页。左边选设备，右边放文件。选中三台设备发出同一批文件，首页就会展开三条传输路线。谁还在等确认、谁已经收完、谁中途掉线，都能在这一屏看清。

桌面端和手机网页端一起换了新界面。两台装有 LanNook 的电脑还可以在不同网络下配对，互传文件、临时共享目录，或接力复制文件。**macOS 和 Linux 的实验安装包也从本版开始在这里提供。**

![新版首页将一批文件的交付进度拆到每台接收设备](https://raw.githubusercontent.com/zep4yrs/lannook/main/docs/images/26.12.28/zh-distribution.png)

## 桌面端焕新

**首页和连接面板**

- 首页新增「单台发送」和「多设备分发」两种视图。可以先把文件拖进来，再等对方上线。切换接收设备时，待发清单仍在。
- 连接面板从顶栏展开。手机扫码、电脑浏览器连接、一次性配对码放在同一处，网卡切换、连接设置和诊断按需展开。
- 第一次使用时，引导会跟着服务启动、扫码、授权和选文件的进度变化。熟悉后可以收起，也能从使用帮助重新打开。
- 重绘了应用图标、文件投递区和设备插画。电脑、手机、平板各有自己的图形。电脑发往另一台电脑时，两端都会显示电脑，即使浏览器窗口缩窄也不会变成手机。

**传输中心和接收文件**

- 传输中心改为左侧任务、右侧详情。点选一条记录，就能看到两端设备、文件清单、已传大小和分块进度。暂停或失败的任务可以从「需处理」集中找到。
- 「接收文件」按单个文件展示，一批收到的照片和文档可以分开查找。支持列表和网格视图，能按类型筛选、按文件名或发送设备搜索，并直接定位到保存目录。
- 文件移除提示明确区分整批历史与本地文件。清理记录后，已经保存的文件仍在电脑里。

![传输中心内选中暂停的任务，在右侧查看分块进度并继续](https://raw.githubusercontent.com/zep4yrs/lannook/main/docs/images/26.12.28/zh-transfers.png)

**设备、设置和帮助**

- 设备页把在线状态、授权时长、信任管理和最近往来放到同一台设备下面。选中设备后，可直接发文件或结束访问。
- 设置按「通用与外观」「传输与保存」「设备授权」「本机与协议」重新分组。接收位置、文件大小限制、下载限速和关闭窗口行为更容易找到。
- 桌面帮助按具体任务重写，手机端有独立的操作说明。关于页补上版本动态、功能入口和实验版更新提示。

<details>
<summary>查看连接面板、接收文件、设备、设置、帮助与关于页</summary>

| 连接设备 | 接收文件 |
| --- | --- |
| ![连接设备](https://raw.githubusercontent.com/zep4yrs/lannook/main/docs/images/26.12.28/zh-connect-device.png) | ![接收文件](https://raw.githubusercontent.com/zep4yrs/lannook/main/docs/images/26.12.28/zh-received.png) |
| **设备详情** | **设置** |
| ![设备详情](https://raw.githubusercontent.com/zep4yrs/lannook/main/docs/images/26.12.28/zh-devices.png) | ![设置分组](https://raw.githubusercontent.com/zep4yrs/lannook/main/docs/images/26.12.28/zh-settings.png) |
| **使用帮助** | **关于 LanNook** |
| ![使用帮助](https://raw.githubusercontent.com/zep4yrs/lannook/main/docs/images/26.12.28/zh-help.png) | ![关于 LanNook](https://raw.githubusercontent.com/zep4yrs/lannook/main/docs/images/26.12.28/zh-about.png) |

</details>

## 手机端重新设计

手机网页底部现在有「发送」「传输」「帮助」三个入口。浏览器扫码加入，仍然无需安装手机应用。

- 发送页可以切换目标设备、继续添加文件、单独移除一项。发出前就能看到文件数量和总大小。
- 一批文件里有一项上传失败，页面会分别标出已上传和未传完的文件。保留原标签页，恢复网络后可继续未传部分。
- 收件时先出现轻提示。打开后再看发送人、文件清单、总大小和剩余时间。错过提示，页面仍会保留来件入口。
- 手机之间经电脑中转时，会分别显示上传到电脑和等待另一台设备接收的状态。

<p align="center">
  <img width="30%" alt="选择接收设备" src="https://raw.githubusercontent.com/zep4yrs/lannook/main/docs/images/26.12.28/zh-phone-home.png" />
  <img width="30%" alt="手机确认发送清单" src="https://raw.githubusercontent.com/zep4yrs/lannook/main/docs/images/26.12.28/zh-phone-send.png" />
  <img width="30%" alt="手机查看来件" src="https://raw.githubusercontent.com/zep4yrs/lannook/main/docs/images/26.12.28/zh-phone-receive.png" />
</p>

## 动效和提醒跟随传输状态

- 拖入文件时，投递区里的纸张会抬起。发出后图形收拢，分发视图中的连线分别指向各台设备，送达时对应一端单独确认。
- 新设备申请加入时，可以从轻提示前往确认。连接成功、设备离线、传输开始和完成也有反馈，能直接打开对应任务或收件记录。
- 降低重复提醒的频率。桌面窗口处于前台时，应用内已有提示就不再重复发送系统通知。跟随系统的减少动态效果设置。

## 新增三项跨设备功能

**桌面配对与文件直传**　两台电脑可以选择仅局域网或异地连接。一次性邀请配合双方核对数字，连接后能看到当前是直连还是加密中继。对方先确认清单，整批文件校验完成后再一起出现在接收目录。

**跨设备磁盘**　分享方可以只开放一个文件夹。默认只读，对方可浏览和下载。单独允许编辑后，支持修改小型文本，遇到版本冲突会保留草稿，成功写回时留存旧版。Windows 还可以临时映射盘符。

**接力剪贴板**　双方开启本次授权后，在一台电脑复制文件，在另一台粘贴。Windows 支持自动接力总计不超过 256 MiB 的常见格式。macOS 和 Linux 采用手动收发。纯文本和未保存的截图不参与接力。

![共享目录与当前连接状态](https://raw.githubusercontent.com/zep4yrs/lannook/main/docs/images/26.12.28/zh-drive.png)

## 传输可靠性与问题修复

- 多设备分发支持单独补发。只给失败、过期或已撤回的那一台重新发邀请，已经完成的设备不会被重复打扰。
- 修正浏览器重试时分块状态丢失、未完成批次被提前展示，以及上传结束后尚未确认接收结果的问题。
- 修正切换网卡后连接面板与服务地址可能不一致的问题。
- 修正手机来件提示遮挡操作入口的问题，调整窄窗口、深色主题和英文界面的布局。
- 修复 Linux 文件剪贴板内容可能过早丢失的问题。无可用托盘的桌面仍可使用主窗口。

## 下载与已知限制

| 平台 | 本次提供 |
| --- | --- |
| Windows x64 | 正式版 EXE、MSI，二选一。项目自签名证书可能触发发布者提示 |
| macOS | Apple 芯片与 Intel 各一份实验版 DMG。临时签名，未经过 Apple 公证 |
| Linux x64 | 实验版 DEB 和 AppImage。文件接力取决于桌面会话和文件管理器 |

实验版需手动更新。浏览器收发请限于可信局域网，网页服务使用 HTTP 和 WebSocket。异地配对可能使用 iroh 公共发现及中继服务，双方须在线。断开桌面配对后，未传完的批次需要重新发起。

[安装与使用](https://github.com/zep4yrs/lannook#download) · [常见问题](https://github.com/zep4yrs/lannook/blob/main/docs/FAQ.md) · [验证范围](https://github.com/zep4yrs/lannook/blob/main/docs/testing/v26.12.28.md)

*文中展示的是新版实际界面，设备名称、连接码、速度与文件内容为示例。*

---

## English · Final release of 2026

**A redesigned desktop and mobile experience.** Home now keeps nearby devices beside your file queue. Send one batch to several recipients and see a separate route and progress indicator for each. Retry just the recipient who missed it. The connection panel groups QR pairing, browser links, one-time PINs and diagnostics.

Transfer Center puts tasks and details side by side. Received Files now lists individual files, with list and grid layouts, type filters, search and a reveal action. Devices groups authorization and recent exchanges by computer, tablet or phone. Settings, onboarding, About and both help centers have been reorganized. New application artwork and device-specific illustrations carry through the interface.

**Phones.** Send, Transfers and Help have dedicated destinations. Review a batch, remove individual files and resume missing chunks from the original tab. An incoming request stays available after the notification goes away. Transfer animations follow actual progress and respect reduced-motion preferences.

**Paired computers.** Pair locally or over the internet, accept a verified file batch, browse an explicitly shared folder, or hand off copied files. Sharing starts read-only. Windows supports temporary drive mapping and automatic handoff of eligible files up to 256 MiB combined. macOS and Linux use manual clipboard controls.

**Compatibility.** The Windows x64 EXE and MSI are self-signed. Apple silicon and Intel DMGs are ad-hoc signed without Apple notarization. Both DMGs and Linux x64 DEB and AppImage packages are experimental and updated manually. Browser sharing uses HTTP and WebSocket on a trusted LAN. Internet pairing can use public discovery and encrypted relays. Both computers must remain online.

[English installation guide and platform limits](https://github.com/zep4yrs/lannook/blob/main/README.en.md) · [Troubleshooting](https://github.com/zep4yrs/lannook/blob/main/docs/FAQ.en.md)