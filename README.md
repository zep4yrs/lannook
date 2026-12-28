<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="94" height="94" alt="LanNook" />
</p>

<h1 align="center">LanNook</h1>

<p align="center"><strong>手机扫码收发，两台电脑接力工作。</strong></p>
<p align="center">把相机里的原片送到电脑，把同一份资料发给几台设备，或从另一台电脑上取回刚改好的文件。</p>
<p align="center">
  <strong>26.12.28</strong> · <a href="https://cnb.cool/feng-qiao/lannook/-/releases/tag/v26.12.28">CNB 下载</a> · <a href="https://github.com/zep4yrs/lannook/releases/tag/v26.12.28">GitHub 下载</a> ·
  <a href="docs/releases/v26.12.28.md">2026 年终更新</a> ·
  <a href="docs/FAQ.md">故障排查</a> ·
  <a href="README.en.md">English</a>
</p>

![在首页选中两部手机和一台电脑，确认待发送的三个文件](docs/images/26.12.28/zh-dispatch.png)

LanNook 是一款开源文件互传工具。临时给朋友发几张照片，只需要一台电脑打开 LanNook，朋友用浏览器扫码接收。两台电脑都装了 LanNook，就能在家里或异地建立一次配对，在文件直传、共享目录和文件剪贴板之间切换。无需注册账号。

## 26.12.28 有哪些变化

**2026 年最后一次更新，桌面端和手机端一起换新。** [查看带图的完整更新说明](docs/releases/v26.12.28.md)

- **桌面端重新设计。** 首页把设备和待发文件并排放置，传输中心可以边看列表边检查任务。接收文件支持网格、列表和分类筛选。重绘应用图标和电脑、平板、手机插画，连接面板、设备授权、设置和帮助一起更新。
- **手机网页重做。** 发送、传输、帮助各有入口。来件先给轻提示，收件清单由你点开。上传中断后可以只重传未完成的部分。
- **多设备分发。** 每台设备都有独立路线和进度，已送达的设备不会重复收到补发邀请。
- **两台电脑直接协作。** 桌面端新增异地配对、共享文件夹和文件剪贴板接力。Windows 正式版之外，开放两种 Mac 架构和 Linux x64 实验安装包。

![从一台电脑分发给三台设备，每一条路线独立显示进度](docs/images/26.12.28/zh-distribution.png)

*截图取自本版界面。设备、文件、配对信息和传输速度均为演示数据。*

[选择安装包](#download) · [第一次传文件](#quickstart) · [批量分发](#dispatch) · [异地配对](#pairing) · [共享文件夹](#drive) · [接力剪贴板](#clipboard) · [权限与数据](#privacy) · [限制](#limits) · [排障](#troubleshoot) · [开发与构建](#development)

<a id="download"></a>
## 选择安装包

按系统和处理器选一行，再从 CNB 或 GitHub 下载一份即可。两个站点提供相同的文件。

| 系统 | 适用设备 | 26.12.28 下载 | 选择建议 |
| --- | --- | --- | --- |
| Windows x64 | Intel / AMD 64 位电脑 | **EXE 安装器** · [CNB](https://cnb.cool/feng-qiao/lannook/-/releases/download/v26.12.28/LanNook_26.12.28_x64-setup.exe) / [GitHub](https://github.com/zep4yrs/lannook/releases/download/v26.12.28/LanNook_26.12.28_x64-setup.exe) | 日常使用首选，按当前用户安装，可选简体中文或英文 |
| Windows x64 | 需要 Windows Installer 的环境 | **MSI 安装包** · [CNB](https://cnb.cool/feng-qiao/lannook/-/releases/download/v26.12.28/LanNook_26.12.28_x64_en-US.msi) / [GitHub](https://github.com/zep4yrs/lannook/releases/download/v26.12.28/LanNook_26.12.28_x64_en-US.msi) | 与 EXE 二选一，建议升级时沿用原安装方式 |
| macOS · 实验版 | Apple 芯片，M 系列 | **ARM64 DMG** · [CNB](https://cnb.cool/feng-qiao/lannook/-/releases/download/v26.12.28/LanNook_26.12.28_macOS_arm64_experimental.dmg) / [GitHub](https://github.com/zep4yrs/lannook/releases/download/v26.12.28/LanNook_26.12.28_macOS_arm64_experimental.dmg) | 在「关于本机」查看芯片型号 |
| macOS · 实验版 | Intel 处理器 | **Intel DMG** · [CNB](https://cnb.cool/feng-qiao/lannook/-/releases/download/v26.12.28/LanNook_26.12.28_macOS_x86_64_experimental.dmg) / [GitHub](https://github.com/zep4yrs/lannook/releases/download/v26.12.28/LanNook_26.12.28_macOS_x86_64_experimental.dmg) | 与 Apple 芯片版分开构建 |
| Linux · 实验版 | Debian / Ubuntu 系 x86-64 桌面 | **AMD64 DEB** · [CNB](https://cnb.cool/feng-qiao/lannook/-/releases/download/v26.12.28/LanNook_26.12.28_Linux_amd64_experimental.deb) / [GitHub](https://github.com/zep4yrs/lannook/releases/download/v26.12.28/LanNook_26.12.28_Linux_amd64_experimental.deb) | 用包管理器安装和卸载 |
| Linux · 实验版 | 其他兼容的 x86-64 桌面 | **x86-64 AppImage** · [CNB](https://cnb.cool/feng-qiao/lannook/-/releases/download/v26.12.28/LanNook_26.12.28_Linux_x86_64_experimental.AppImage) / [GitHub](https://github.com/zep4yrs/lannook/releases/download/v26.12.28/LanNook_26.12.28_Linux_x86_64_experimental.AppImage) | 下载后赋予执行权限，保留文件即可再次启动 |
| iOS、iPadOS、Android 及其他电脑 | 当前主流浏览器 | 无需安装 | 同一可信局域网内，扫描电脑「连接设备」中的二维码 |

**SHA-256 校验清单**　[CNB](https://cnb.cool/feng-qiao/lannook/-/releases/download/v26.12.28/SHA256SUMS.txt) / [GitHub](https://github.com/zep4yrs/lannook/releases/download/v26.12.28/SHA256SUMS.txt)　·　**全部发行文件**　[CNB](https://cnb.cool/feng-qiao/lannook/-/releases/tag/v26.12.28) / [GitHub](https://github.com/zep4yrs/lannook/releases/tag/v26.12.28)

### 安装与升级

**Windows**　下载 EXE，选择语言，按安装向导操作。启动需要 WebView2 运行时。MSI 适合沿用 Windows Installer 的用户。两个包使用项目自签名证书，系统可能无法验证发布者。请先核对下载地址和校验值。新版可在「关于」手动检查更新，老版本检查失败时请直接下载同一格式的安装包。

**macOS**　打开对应架构的 DMG，把 LanNook 拖到 Applications。首次连接附近设备时，按需在「系统设置 → 隐私与安全性 → 本地网络」允许访问。本次为本地临时签名，未使用 Apple Developer ID，也未经过 Apple 公证。系统可能阻止启动。请遵守设备的安全策略，保留系统保护设置。[Apple 对应用来源的说明](https://support.apple.com/zh-cn/102445)

**Linux**　先运行 `uname -m` 确认显示 `x86_64`。选用下面一组命令，在下载目录操作。

```bash
# Debian / Ubuntu 系
sudo apt install ./LanNook_26.12.28_Linux_amd64_experimental.deb
```

```bash
# AppImage
chmod +x LanNook_26.12.28_Linux_x86_64_experimental.AppImage
./LanNook_26.12.28_Linux_x86_64_experimental.AppImage
```

Linux 需要图形桌面。DEB 由系统解析 WebKitGTK 等依赖。AppImage 仍依赖宿主系统，出现 FUSE 错误可改用 DEB，或查看 [AppImage 的运行要求](https://docs.appimage.org/user-guide/troubleshooting/fuse.html)。在不支持托盘的桌面上，使用主窗口操作。macOS 和 Linux 本版均采用**手动更新**。这里没有提供 Linux ARM、Windows ARM、32 位或手机原生安装包。

<details>
<summary><strong>下载后怎样核对文件？</strong></summary>

从同一版本发布页取得 `SHA256SUMS.txt`。运行对应命令，将输出和清单中**同名文件**的 64 位十六进制值逐位比对。下载其他架构时请替换文件名。

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\LanNook_26.12.28_x64-setup.exe
```

```bash
# macOS
shasum -a 256 LanNook_26.12.28_macOS_arm64_experimental.dmg
# Linux
sha256sum LanNook_26.12.28_Linux_amd64_experimental.deb
```

结果不同请停止安装，重新从项目发布页下载。校验和可帮助发现文件传输错误。Windows 的 `.sig` 由应用更新器核验，普通安装只需 EXE 或 MSI。有关自签名、更新签名及签名验证的区别，参见[发行校验说明](docs/signing.md)。

</details>

<details>
<summary><strong>从旧版或 LYNQO 升级，如何保留记录？</strong></summary>

先结束正在进行的传输，退出托盘中的程序，备份[应用数据目录](#storage)和重要的接收文件。升级前记住原接收目录。LanNook 沿用旧应用标识 `com.lynqo.desktop`。启动时会尝试把旧目录中可迁移的条目移入新目录，已有同名数据会保留。迁移失败时先检查两处文件，避免用空数据库覆盖原记录。详见 [LYNQO 迁移说明](docs/migrations/lynqo-to-lannook.md)。

本版更新了使用与隐私说明。首次进入新版时请阅读当前版本，在同意后启动局域网服务。曾在浏览器中打开过旧链接的设备，如无法连接，请重新扫码。两台电脑需要使用支持「跨设备」的桌面版本。

</details>

<a id="quickstart"></a>
## 第一次传文件

| 你想做的事 | 先打开哪里 | 另一端需要什么 |
| --- | --- | --- |
| 手机照片传到电脑 | 电脑右上角「连接设备」 | 手机系统相机和浏览器 |
| 一份资料发给多人 | 首页「多设备分发」 | 每位接收者各自加入并确认 |
| 两部手机互传 | 两部手机先加入同一台电脑 | 保持中转电脑和两个浏览器在线 |
| 取另一台电脑上的文件 | 「跨设备 → 跨设备磁盘」 | 对方也装桌面端，并主动共享一个目录 |
| 不在同一个网络 | 「跨设备 → 异地连接」 | 对方用桌面端加入，双方核对数字 |
| 在两台电脑间复制文件 | 「跨设备 → 接力剪贴板」 | 两边都开启本次授权 |

### 手机发给电脑

1. 电脑打开 LanNook，确认局域网服务已运行。进入「连接设备」，多网卡时选择手机也能访问的网络。
2. 手机和电脑加入同一个可信 Wi-Fi，或让手机连接电脑热点。用系统相机扫码，在浏览器里打开。也可以打开面板所示地址并输入一次性六位配对码。
3. 电脑收到轻提示后，点提示里的操作，或直接打开「设备」。核对名称、IP 和发起时间，再决定授权时长。临时借用的设备用单次授权即可。
4. 手机选择接收电脑，点「选择文件」，确认文件清单和总大小后发送。大文件传输期间保持浏览器在前台。
5. 电脑打开「接收文件」，按文件名或发送设备查找，使用定位按钮打开文件夹。

<p align="center">
  <img src="docs/images/26.12.28/zh-phone-home.png" width="30%" alt="手机浏览器选择接收设备" />
  <img src="docs/images/26.12.28/zh-phone-send.png" width="30%" alt="逐项检查待发文件和大小" />
  <img src="docs/images/26.12.28/zh-phone-receive.png" width="30%" alt="收到邀请后查看文件清单并选择接收或拒绝" />
</p>

### 电脑发给手机

在首页选中在线设备，拖入文件或点「选择文件」。核对接收方后发送。手机上点来件提示里的「查看文件」，确认清单后再下载。错过提示时，页面上仍有待接收入口。文件保存在浏览器的下载位置，系统可能会询问是否允许多次下载。

### 手机发给另一部手机

两部手机都扫码加入同一台电脑。发送端在设备选择区切换到另一部手机，再选文件。文件先传到中转电脑，接收端确认后再下载。**发送端上传完成只表示文件已到电脑。** 等接收方确认下载完毕后再关服务。中转电脑会接触文件内容，请使用自己信任的电脑。

<a id="dispatch"></a>
## 同一份资料发给多台设备

比如一场拍摄结束后，把拍摄清单、预览视频和选片表发给摄影师、剪辑师和现场助理。

1. 在「设备」中确认三台设备均在线且已获授权。首页切换到「多设备分发」，逐台勾选或点「全选在线设备」。
2. 一次添加文件。发送前看清按钮上的设备数和下方名单。名单里出现陌生设备时，先取消勾选，回到「设备」核实。
3. 发出后分别跟踪每位接收者的状态。一台设备断网时，其余设备仍可接收。
4. 为失败、过期或已撤回的任务选择「补发」。确认提示里应只出现需要重试的设备。已经收到文件的人不会再次收到邀请。
5. 离开当前页后，可从「最近一次分发」回看结果。对方主动拒收时尊重对方的决定。原文件被移动或修改过，请重新选择文件并发起新任务。

普通上传中断时，保留原标签页并恢复网络，选择「继续未传部分」。电脑暂停了接收时，先到「传输中心」恢复任务。关闭标签页后，浏览器可能已经释放对本地文件的访问权，此时请先核对已接收的文件，再重新选择。

<a id="pairing"></a>
## 两台电脑配对

![跨设备连接页，同时显示本机名称、网络范围和加入入口](docs/images/26.12.28/zh-connect.png)

电脑和手机之间使用的二维码只用于局域网网页端。两台电脑要连接不同网络，请在两边打开 **「跨设备」**。

| 模式 | 何时选 | 文件经过哪里 |
| --- | --- | --- |
| 仅局域网 | 两台电脑在同一可信内网，或有可互通的本地网络 | 使用邀请内的本地地址尝试直连，关闭公共地址查询和中继 |
| 异地连接 | 两台电脑分别在家里和工作室等不同网络 | 借助 iroh 公共服务发现对方，可能直连，也可能经过加密中继。两边都须在线 |

1. **发起方**确认本机名称、接收位置和网络模式，点「生成一次性邀请」。通过双方信任的私聊发送完整内容。邀请 **5 分钟**有效，包含连接信息，请勿公开。
2. **加入方**在「加入连接」中选择相同模式，粘贴邀请。只接受自己预期的邀请。
3. **双方**当面或通过已知的语音通道核对同一组六位数字。在 **90 秒**内，两边都点「两边一致，确认连接」。任何一位不同、设备来源不明或出现意外请求时，选择拒绝。
4. **连接后**查看顶部的设备名和实际连接路径。「文件直传」可以发出一批文件，对方在「本次往来」核对并接收。网络条件可能改变路径，不能保证每次都能直连。
5. **使用结束**点「断开连接」。顶部的「停止服务」只停止局域网网页服务。结束配对和停止网页服务是两个独立操作。

<details>
<summary><strong>看一眼文件接收界面与传输结果</strong></summary>

![文件直传时显示来源、待收清单和本次往来](docs/images/26.12.28/zh-receive.png)

接收端先写入临时目录，逐个检查文件长度和 SHA-256。整批成功后才把目录移到可见的接收位置，目录名含日期和随机后缀。若出现校验异常、源文件变动、磁盘空间不足或主动取消，先检查接收目录，再重新发起。配对传输当前没有跨会话续传。

</details>

<a id="drive"></a>
## 只共享工作所需的文件夹

![跨设备磁盘中浏览对方授权目录，右侧单独选择本机共享目录](docs/images/26.12.28/zh-drive.png)

想让剪辑师挑几条素材时，可以让对方看当天的选片目录，自行下载需要的文件。

**分享方**　在「跨设备磁盘」选择一个专用文件夹，确认完整路径。对方可读其下符合条件的文件和子目录。默认只读。先把私人内容移出共享范围，尤其留意同步目录、配置文件和带凭据的项目文件。

**访问方**　在「对方的文件夹」逐级打开目录，可以搜索当前目录、刷新，或把某个文件保存到本机。隐藏项、链接与部分不适合跨平台使用的文件名会被过滤。找不到文件时请对方先检查文件名、权限和真实路径。

**临时编辑**　分享方明确允许后，访问方可以编辑不超过 1 MiB 的 UTF-8 文本。保存会核对原文件状态。若另一端已经修改了同一文件，请保留自己的草稿，重新读取最新内容后合并修改。成功回写时，旧版在原文件同级的 `.lannook-revisions` 目录中，需由分享方自行管理。建议先用可丢弃的文件测试。

**Windows 映射**　连接后可选择「映射到 Windows」。需要本机 WebClient 服务可用。映射通过本机回环地址接入当前配对会话，仅临时占用空闲盘符。远端无须开放 WebDAV 端口。可读目录和下载文件，回写限于完整读过的现有文件，最大 16 MiB。新建、删除、重命名以及依赖临时文件替换的保存方式不受支持。专业应用请先保存本地副本。

**结束共享**　撤销授权或断开连接会让映射失效。对方已经下载的副本仍在其电脑中。共享文件夹没有双向同步、自动冲突合并或永久备份功能。

<a id="clipboard"></a>
## 接力剪贴板

![深色主题的文件接力界面，包含本次授权、手动发送和收件记录](docs/images/26.12.28/zh-handoff.png)

这个功能适合把刚导出的一张图片、一份 PDF 或几个文档从一台电脑放进另一台电脑的项目目录。

| 操作 | Windows | macOS / Linux 实验版 |
| --- | --- | --- |
| 授权 | 双方在配对后打开「允许本次文件接力」 | 同左 |
| 发出 | 在资源管理器里复制文件。符合条件的新复制项可以自动接力，也可以手动发送 | 在文件管理器里复制，选择「发送已复制的文件」，核对清单后发出 |
| 接收 | 允许自动接力的文件会先保存。其他请求须手动接收 | 核对并接收后，在本次记录点「复制文件」 |
| 粘贴 | 在目标目录按 `Ctrl+V` | Finder 用 `⌘V`，Linux 文件管理器通常用 `Ctrl+V` |

- 只处理文件列表。纯文本、密码文本、未保存的截图像素和整个文件夹不会作为文件接力发送。**复制一个保存着密码的 TXT 文件仍然属于复制文件**，授权期间请留意自己的操作。
- Windows 自动接力仅处理开启后复制的文件，总计不超过 **256 MiB**，且每个文件都属于 `txt`、`png`、`jpg`、`jpeg`、`webp`、`gif`、`mp4`、`mov`、`webm`、`mp3`、`wav`、`flac`、`heic`、`pdf`。扩展名不能证明文件内容可信。
- 传输中又复制了其他东西时，优先保留你后来复制的内容。到「本次往来」重新复制已收到的文件即可。
- Linux 文件剪贴板依赖图形会话和文件管理器。使用 X11 时保持程序运行。部分 Wayland 环境无法交换文件列表，可直接用「文件直传」并从接收目录移动文件。
- 关闭一端的授权即可停止新的接力并取消进行中的接力任务。已写入接收目录的文件仍会保留。

<a id="privacy"></a>
## 权限、网络与本地数据

### 先分清三个凭据

| 凭据 | 怎么使用 | 泄露或不匹配时 |
| --- | --- | --- |
| 二维码或完整连接链接 | 供附近浏览器加入，链接含连接令牌 | 在连接面板刷新连接信息，另行检查并撤销已经授予的访问 |
| 网页端六位配对码 | 无法扫码时在网页输入，一次有效，5 分钟过期 | 在电脑重新生成。连续输错会触发临时限制 |
| 桌面邀请及确认数字 | 邀请交给指定电脑，六位数字由两端人工核对 | 拒绝本次连接，重新生成邀请并换可信渠道核对 |

网页服务默认使用 TCP `53317`，实际地址以「连接设备」面板为准。网页文件经 HTTP、状态经 WebSocket 在本地网络传送，**没有 TLS 保护**。只在可信专用网络使用。切勿把网页端口转发到互联网。开启「新设备接入前需要授权」，选用「直到关闭」、1 小时、24 小时或 7 天。对本人持有的浏览器可选择信任。临时授权结束和撤销长期信任都在「设备」中处理。

两台桌面端配对采用独立的 [iroh 连接](https://docs.rs/iroh/latest/iroh/)，文件和目录操作使用加密连接。异地模式的公共基础设施可能获知连接地址、流量大小和时间等元数据。中继路径依赖外部服务，网络策略可能限制连接。无需异地通信时，请选「仅局域网」。Windows 主动检查更新会访问 GitHub。

<a id="storage"></a>
### 文件与记录在哪里

| 内容 | 默认位置或保留规则 |
| --- | --- |
| 桌面接收文件 | Windows 为 `%USERPROFILE%\Downloads\LanNook`，macOS 和 Linux 为 `~/Downloads/LanNook`。自定义后以当前接收目录为准 |
| 浏览器接收文件 | 由浏览器和系统的下载设置决定，请查看下载记录或「文件」应用 |
| 配置、设备信任与历史 | Windows 为 `%APPDATA%\LanNook`，macOS 和 Linux 为 `~/.config/LanNook`。主要数据库为 `lannook.db`，日志在 `logs/` |
| 局域网历史 | 启动时尝试清理超过 30 天的旧传输记录。删除整批历史不会删除已保存文件 |
| 桌面配对记录 | 本次会话在内存中保留最近至多 80 条往来。重新配对或退出后清空，磁盘副本留存 |
| 编辑前的旧版本 | 分享方原目录下的 `.lannook-revisions`，自行核对、备份和清理 |

更改接收目录只影响之后的接收。退出前检查是否仍有任务，尤其在设置为「关闭到托盘」时，关掉窗口可能仍在运行。要结束所有访问，先撤销共享、断开配对、停止局域网服务，再从托盘或应用操作中退出。需要彻底移除本地数据时，先单独备份重要文件。

<a id="limits"></a>
## 版本能力与边界

这些数值是当前实现的校验上限。磁盘余量、目标文件系统、浏览器内存、网络状况和系统策略都会影响实际可传大小。

| 范围 | 当前行为 |
| --- | --- |
| 浏览器上传 | 默认单文件上限 10 GiB，可在「设置」调整。每批至多 1,000 个文件，分块为 512 KiB，累计至多 100,000 块。每台设备同时活动的任务至多 50 个 |
| 浏览器下载 | 可在「设置」限制电脑向其他设备发送的速度。设置为 0 表示不额外限速。多文件下载可能需要浏览器单独授权 |
| 桌面文件直传 | 每批 1–256 个普通文件，总计不超过 4 TiB，批内文件名忽略大小写后应互不相同。文件夹请先打包 |
| 配对任务与记录 | 同一时间连接一台电脑，至多 16 个未结束的任务。接收端最多同时执行 3 个下载任务 |
| 目录浏览与编辑 | 单层最多 5,000 个可列出的项目。应用内文本 1 MiB，Windows 映射回写 16 MiB。仅支持现有文件 |
| 自动接力 | 双方授权，Windows 自动处理符合清单的文件，每批至多 256 MiB。macOS 和 Linux 请手动收发 |
| 离线与恢复 | 网页端支持基于分块的重试。桌面配对需要双方在线，断开后未完成的任务须重新发起。没有离线信箱 |

<a id="troubleshoot"></a>
## 卡在哪一步

| 现象 | 优先检查 | 再尝试 |
| --- | --- | --- |
| 手机扫完码一直转圈 | 两台设备是否在同一网络，电脑是否选中正确网卡 | 打开「网络诊断」，核实当前地址和端口，在可信网络按应用检查防火墙许可 |
| 页面提示等待授权 | 电脑「设备」页是否有待处理请求 | 核对发起时间和 IP，批准本次接入。浏览器换了配置文件时需重新授权 |
| 手机上没有弹窗 | 查看顶端的来件入口或轻提示 | 点「查看文件」。主动查看后才决定接收或拒绝 |
| 文件停在中途 | 确认两端都在线、接收目录有空间 | 恢复原标签页，点「继续未传部分」。分发任务只给失败的设备补发 |
| 两台电脑无法配对 | 确认两边安装相同版本，选择相同模式 | 重新生成邀请，检查系统时间和网络策略，不要把网页端口暴露到公网 |
| 可以读文件却无法保存 | 确认分享方已允许编辑，核对大小、编码和修改时间 | 先保留草稿。依赖重命名的程序请另存本机 |
| 看不到盘符 | 检查当前系统和 Windows WebClient 服务 | 在「跨设备磁盘」直接浏览和下载即可 |
| Linux 粘贴没有反应 | 确认复制的是文件管理器中的实际文件，且应用未退出 | 手动接收后重新点「复制文件」，或从接收文件夹取用 |

[完整常见问题](docs/FAQ.md)涵盖授权失效、浏览器多文件下载、编辑冲突和安装包异常。提交 [Issue](https://github.com/zep4yrs/lannook/issues/new) 时请提供版本、系统和架构、连接方式、可复现步骤、预期与实际结果，以及经过脱敏的错误信息。请勿公开二维码、邀请内容、完整连接地址、六位数字、真实目录、设备标识、文件内容或原始数据库。

<a id="development"></a>
## 从源码运行

### 环境与入口

推荐 Node.js 24、npm、稳定版 Rust 及平台对应的 Tauri 2 工具链。仓库同时提交了 `package-lock.json` 和 `src-tauri/Cargo.lock`。构建发行版本时应使用锁文件。完整系统依赖以 [Tauri 环境准备](https://v2.tauri.app/start/prerequisites/) 为准。

| 主机 | 需要准备 |
| --- | --- |
| Windows x64 | MSVC C++ Build Tools、Windows SDK、WebView2、Rust MSVC 工具链 |
| macOS | Xcode 命令行工具和与芯片一致的 Rust 目标。制作 DMG 还要用到 `hdiutil` 与 `codesign` |
| Debian / Ubuntu | 编译工具、WebKitGTK 4.1、AppIndicator、librsvg、OpenSSL、libxdo 和 patchelf |

```bash
git clone https://github.com/zep4yrs/lannook.git
cd lannook
git switch --detach v26.12.28
npm ci
npm run tauri -- dev
```

需要修改代码时，从目标分支建立自己的开发分支。`npm run dev` 只开 Vite 前端开发服务器。真实文件选择、本机服务、系统剪贴板和托盘依赖 Tauri 进程。手机测试请使用桌面端「连接设备」实际给出的地址，Vite 的 `1420` 是开发端口。

### 代码如何协作

```text
手机 / 平板 / 电脑浏览器
       │  HTTP 文件分块 · WebSocket 状态
       ▼
本机局域网服务 ── 设备授权、传输历史、接收目录
       │                     │
       │   Tauri IPC         │  SQLite / 文件系统
       ▼                     ▼
LanNook 桌面界面 ── 跨设备会话 ── 加密 QUIC ── 另一台 LanNook
                       │
                       └─ 只读目录 / 显式回写 / 文件剪贴板
```

| 位置 | 入口和职责 |
| --- | --- |
| [src/pages](src/pages) · [src/layouts](src/layouts) | 桌面与浏览器页面、导航、连接入口和手机待收提示 |
| [src/components/peer](src/components/peer) · [src/stores/peer.ts](src/stores/peer.ts) | 配对工作区、文件清单、接力授权和共享目录状态 |
| [src/services](src/services) · [src/stores](src/stores) | Tauri 命令、浏览器 API、WebSocket 与界面状态 |
| [src/content](src/content) · [src/i18n](src/i18n) | 桌面及手机帮助、使用与隐私说明、中英文界面 |
| [src-tauri/src/server](src-tauri/src/server) · [transfer](src-tauri/src/transfer) | 局域网监听与配对、HTTP 处理、分块校验、出错恢复 |
| [src-tauri/src/peer](src-tauri/src/peer) | `link` 建连、`wire` 消息、`exchange` 传输、`disk` 目录边界、`drive` 映射、`clipboard` 文件接力 |
| [src-tauri/src/storage](src-tauri/src/storage) · [commands](src-tauri/src/commands) | SQLite 存储、设置、网络诊断及应用生命周期 |
| [src-tauri/tests/e2e.rs](src-tauri/tests/e2e.rs) · [peer/tests.rs](src-tauri/src/peer/tests.rs) | 本地回环服务、配对、故障恢复、授权撤销、跨进程传输和回写冲突 |

### 验证与打包

```bash
npm run check:version -- v26.12.28
npm run lint
npm run test:unit
npm run build
npm audit
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets --all-features -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
# 安装 cargo-audit 后可运行
cargo audit --file src-tauri/Cargo.lock
```

本地试打包无需项目私钥。先在仓库根目录创建临时 `local-build.json`，内容如下。该文件只关闭本地构建的更新签名产物，不更改正式客户端内置的公钥。

```json
{ "bundle": { "createUpdaterArtifacts": false } }
```

```bash
# 按当前主机选择其中一条
npm run tauri -- build --bundles nsis,msi --config ./local-build.json -- --locked
npm run tauri -- build --bundles app --config ./local-build.json -- --locked
npm run tauri -- build --bundles deb,appimage --config ./local-build.json -- --locked
```

默认产物位于 `src-tauri/target/release/bundle/`，显式选定目标时路径中还包含目标三元组。自定义 `CARGO_TARGET_DIR` 会改变输出根目录。不同架构在对应平台上构建。[原生实验包工作流](.github/workflows/publish-desktop.yml)执行版本检查、前端与后端测试、包内架构检查、启动检查和 SHA-256 校验。启动检查只检验进程和新建的本地数据库，实际跨网、剪贴板和系统授权仍需设备测试。

## 参与维护

- [贡献指南](CONTRIBUTING.md) · [English contributing guide](CONTRIBUTING.en.md) · [本版验证清单](docs/testing/v26.12.28.md)
- [26.12.28 年终版](docs/releases/v26.12.28.md) · [26.4.0](docs/releases/v26.4.0.md) · [26.3.0](docs/releases/v26.3.0.md) · [历史发行记录](https://github.com/zep4yrs/lannook/releases)
- 维护者为 **fengqiao**，可在 [GitHub](https://github.com/zep4yrs/lannook) 或 [CNB](https://cnb.cool/feng-qiao/lannook) 查看源码。反馈缺陷时建议附上最小复现步骤。涉及隐私的报告请先联系维护者确认私下提交渠道。

LanNook 采用 [GNU General Public License v3.0 only](LICENSE)（`GPL-3.0-only`）。第三方库保留其各自许可证，见[第三方组件说明](THIRD_PARTY_LICENSES.md)。
