import type { DeviceType } from "@/types";

type Pair = readonly [zh:string,en:string];
export type HelpTopic = {
  key:string;
  title:Pair;
  summary:Pair;
  ends:[DeviceType,DeviceType];
  steps:Pair[];
  tip:Pair;
  action:"connect"|"devices"|"received"|"home"|"transfers"|"authorization"|"peer"|"drive"|"clipboard";
  related:string;
};

export const topics:HelpTopic[] = [
  {
    key:"computer",title:["用浏览器连接另一台电脑","Connect another PC by browser"],ends:["desktop","desktop"],
    summary:["在一台电脑上运行 LanNook，另一台用浏览器加入。","Run LanNook on one computer and join from a browser on the other."],
    steps:[
      ["把两台电脑连到同一个可信网络。打开右上角「连接设备」，复制带连接码的完整地址。","Connect both computers to the same trusted network. Open Connect in the top bar and copy the full link, including the connection code."],
      ["在另一台电脑的浏览器中打开这个地址。回到本机，核对设备名称和 IP，再允许接入。","Open the link in a browser on the second computer. Back here, verify the name and IP before granting access."],
      ["从本机发出时，在首页点选另一台电脑，再拖入文件并发送。反过来传，直接在浏览器里选中本机并添加文件。","To send from here, select the other computer on Home, drop the files and send. To send back, select this PC in the browser and add files there."],
    ],
    tip:["对方在浏览器里接收文件时，需要保持页面打开并确认下载。下载位置由对方的浏览器决定。","Leave the receiving tab open and accept the transfer. The receiving browser chooses its own download location."],
    action:"connect",related:"receive"
  },
  {
    key:"phone",title:["手机或平板连接电脑","Connect a phone or tablet"],ends:["desktop","phone"],
    summary:["扫码进入浏览器，无需在手机上再装一个应用。","Scan the code to open the browser. No mobile app is needed."],
    steps:[
      ["让手机和电脑连接同一个 Wi-Fi，或让手机连接电脑开启的热点。","Join the same Wi-Fi, or connect the phone to your computer’s hotspot."],
      ["点「连接设备」，选择和手机在同一网络的地址。用系统相机扫码，在系统浏览器中打开。","Open Connect and choose the network shared with your phone. Scan the QR code and open it in the system browser."],
      ["核对电脑上弹出的设备名称和 IP。临时借用的设备选择单次授权，在自己的设备上再考虑信任。","Check the device name and IP in the prompt. Give a borrowed device temporary access. Only trust a browser you control."],
    ],
    tip:["扫不出来时，可以复制完整地址。连接链接和配对码都只应交给要连接的人。","If scanning fails, use the full link. Share the link and pairing code only with the intended person."],
    action:"connect",related:"trouble"
  },
  {
    key:"dispatch",title:["一批文件，发给多台设备","Send to multiple devices"],ends:["desktop","tablet"],
    summary:["一次选好文件，在同一处查看每台设备的结果。","Choose the files once and follow the result for each device."],
    steps:[
      ["先让每台接收设备加入，在「设备」页确认它们在线且已授权。","Join each receiver and check that it is online and approved on Devices."],
      ["在首页切换到多设备发送，勾选接收方，添加文件。确认接收名单和文件大小后再发送。","Switch Home to multi-device sending. Select recipients and files, then check the list and total before sending."],
      ["分发详情中，每条连线对应一个接收方。对方接受后开始传输，其他设备可以稍后再接收。","Each branch in the delivery view is one recipient. Their transfers start independently when they accept."],
    ],
    tip:["失败、过期或已撤回的任务可以单独补发。源文件变动后请重新选文件并发起新任务。对方主动拒收时不会自动重发。","Retry a failed, expired or withdrawn invitation separately. If a file changed, start a new transfer. Declined invitations are never retried automatically."],
    action:"home",related:"resume"
  },
  {
    key:"peer",title:["两台电脑异地连接","Connect across networks"],ends:["desktop","desktop"],
    summary:["两边都打开新版 LanNook 桌面端。只想在同一个网络传文件，也可以选「仅局域网」。","Open the desktop app on both computers. Choose Local network to stay on one private network."],
    steps:[
      ["第一台电脑进入「跨设备」，选择「异地连接」，生成一次性邀请。用可信的私聊把邀请完整发给对方。","Open Connect PCs, select Over the internet and create an invitation. Send the complete invitation privately."],
      ["另一台电脑选择「加入连接」，选相同的网络模式，再粘贴邀请。邀请 5 分钟有效。","Select Join on the other computer, choose the same network mode and paste the invitation within five minutes."],
      ["检查设备名，用电话或当面对照两边的 6 位数字。90 秒内两边都确认，连接才生效。","Compare the device names and all six digits in person or by voice. Both sides must approve within 90 seconds."],
      ["在「文件直传」选择文件。对方在「本次往来」接收。文件保存在配对时设定的接收目录，每一批单独成组。","Select files under File transfer. Accept under Session activity. Each batch goes to its own folder under the receive path set at pairing."],
    ],
    tip:["异地连接使用 iroh 公共服务寻找对方，可能通过加密中继转发。网络限制可能使连接失败。顶部「停止服务」只影响局域网网页端，结束配对请点「断开连接」。","Internet mode uses public iroh services for discovery and may use encrypted relay. Some networks block both paths. Stop service controls the LAN web app. Use Disconnect to end pairing."],
    action:"peer",related:"drive"
  },
  {
    key:"drive",title:["打开共享目录和映射盘符","Shared folders and drive letters"],ends:["desktop","desktop"],
    summary:["完成桌面端配对后，你可以只共享一个文件夹。对方能浏览和下载，初始权限为只读。","Pair two desktop apps and share just one folder. The other computer can browse and download with read-only access."],
    steps:[
      ["在「跨设备磁盘」点「选择文件夹」，核对完整路径后以只读方式共享。避免分享个人主目录、磁盘根目录和同步空间。","Choose a dedicated folder under Shared drive. Verify its path before sharing read-only. Avoid home folders, whole drives and synced areas."],
      ["另一端在「对方的文件夹」进入目录。点下载图标保存副本。Windows 可用「映射到 Windows」临时分配盘符，需要系统的 WebClient 服务可用。","Browse the folder or save local copies. Map in Explorer assigns a temporary drive letter when Windows WebClient is available."],
      ["确实需要修改时，分享方单独开启编辑。应用内编辑器支持 1 MB 内的 UTF-8 文本。映射盘只允许回写完整读过的现有文件，单个文件最多 16 MB。","Enable editing separately. The built-in editor supports UTF-8 text up to 1 MB. Mapped writes require a full read of an existing file up to 16 MB."],
      ["保存前会检查原件。若发生冲突，先把草稿复制到本地，再重新打开对方的版本。旧版留在原目录下的 .lannook-revisions 中，由分享方自行管理。","Conflicts stop the save. Copy your draft locally before reloading. Earlier versions stay in .lannook-revisions under the file’s directory and are managed by the owner."],
    ],
    tip:["有些软件需要新建临时文件再重命名，无法通过此映射直接保存。撤销权限会断开映射，已下载的副本会保留。","Editors that create and rename temporary files cannot save here. Revoking access disconnects the mapping. Previously saved copies remain."],
    action:"drive",related:"clipboard"
  },
  {
    key:"clipboard",title:["复制文件到另一台电脑","Copy files between PCs"],ends:["desktop","desktop"],
    summary:["两边都开启后才接力文件。只读取文件列表，文字与截图不会被同步。","Both computers must opt in. Only file lists are used. Text and screenshots are not synchronized."],
    steps:[
      ["配对后，分别在两台电脑的「接力剪贴板」打开本次授权。开启前复制的文件不会自动补发。","Open Clipboard on both computers and enable it for this session. Earlier copies do not transfer automatically."],
      ["在 Windows 资源管理器里复制文件。常见图片、音视频、PDF 和 TXT 文件总计不超过 256 MB 时可自动接力。文件夹不支持。","Copy files in Windows Explorer. Common media, PDFs and TXT files up to 256 MB can be handed off automatically. Folders are unsupported."],
      ["其他格式点「发送已复制的文件」，核对名称后再发。对方按提示接收，传完后点「复制文件」。","For other formats select Send copied files, review their names and send. Accept on the other computer and choose Copy files after transfer."],
      ["提示可以粘贴时，在另一台电脑进入目标目录按 Ctrl+V 或 ⌘V。如果期间复制了别的内容，可以从本次记录重新复制已保存的文件。","When ready, paste with Ctrl+V or ⌘V in the destination folder. If the clipboard changed during the transfer, copy the saved files again from Activity."],
    ],
    tip:["只与信任的电脑开启接力。关闭任意一端就会停止新的接力并取消未完成的任务。已收到的文件仍在接收目录。","Use this only with trusted computers. Disabling either side stops pending handoffs and preserves saved files."],
    action:"clipboard",related:"peer"
  },
  {
    key:"receive",title:["接收的文件在哪里","Find received files"],ends:["phone","desktop"],
    summary:["先确认哪台设备在接收，电脑和浏览器使用不同的保存位置。","Check which device received the file. The app and browser save to different places."],
    steps:[
      ["这台电脑接收的文件，打开「接收文件」，用文件名或发送设备搜索。每个文件在列表里单独显示。","For files received on this computer, search Received by filename or sender. Each file has its own entry."],
      ["点文件旁的定位图标，打开它的实际保存位置。更改接收目录后，之前的文件不会随之移动。","Use the reveal button on the file to locate it. Changing the receive folder does not move previous files."],
      ["另一台设备通过浏览器接收时，先确认接收，再到浏览器的下载记录中查找。一次接收多个文件时，浏览器可能会询问是否允许多次下载。","On a browser, accept the transfer and check Downloads. For a batch, your browser may ask for permission to download several files."],
    ],
    tip:["移除历史记录不会删除电脑里的文件。同一批次包含多个文件时，移除的是整批记录。","Removing history leaves local files intact. If the files arrived together, the history entry covers the whole batch."],
    action:"received",related:"resume"
  },
  {
    key:"resume",title:["中断、暂停与补发","Resume or resend"],ends:["tablet","desktop"],
    summary:["先确认中断在哪一步，再决定继续上传还是补发邀请。","Identify what stopped before resuming an upload or resending an invitation."],
    steps:[
      ["浏览器上传中断时，别刷新或关闭原页面。先恢复网络，确认电脑端的服务仍在运行。","For an interrupted upload, keep the original browser tab open. Restore the network and check that the host is running."],
      ["网页端点继续未传部分。若电脑已经收齐文件，优先确认接收结果，避免重复发送。","Continue the remaining upload in the browser. If the host may already have all files, check the receipt before resending."],
      ["电脑主动暂停了接收时，在传输中心选中任务再继续。多设备分发中只需对未收到的那一台补发。","If the host paused an upload, continue it from Transfers. In a multi-device dispatch, retry only the affected receiver."],
    ],
    tip:["关闭页面后浏览器会丢失选中的本地文件。若任务已失效，请先核对接收记录，再重新选文件。","Closing a tab releases the files selected in the browser. For an expired task, check receipts before choosing the files again."],
    action:"transfers",related:"receive"
  },
  {
    key:"relay",title:["在两台浏览器设备之间传输","Between two browser devices"],ends:["phone","desktop"],
    summary:["两台设备都通过这台电脑加入时，由电脑中转文件。","When both devices join in a browser, this PC relays their files."],
    steps:[
      ["分别用两个浏览器加入本机，各自完成授权，并保持页面在线。","Join the host from both browsers, grant access to each and leave both pages open."],
      ["在发送端点开目标设备，选择另一台浏览器设备。发送前再核对一次设备名。","On the sending page, choose the other browser as the destination. Verify its name before sending."],
      ["上传完成后，在接收端确认接收并等待下载完成。在主机的传输中心可以查看中转进度。","After the upload, accept on the receiver and wait for the download to complete. Track both stages in Transfers on the host."],
    ],
    tip:["上传完成只表示文件到达了中转电脑。接收端仍需确认并完成下载。","An uploaded file has reached the relay PC. The recipient still needs to accept and download it."],
    action:"devices",related:"receive"
  },
  {
    key:"trouble",title:["连不上或设备突然离线","Connection troubleshooting"],ends:["desktop","browser"],
    summary:["先确认服务、网络和连接地址，再检查浏览器权限。","Check the service, the network and the address before browser permissions."],
    steps:[
      ["确认本机服务正在运行。在「连接设备」中重新查看当前地址，另一台设备无法通过 localhost 或 127.0.0.1 访问这台电脑。","Check that the service is running. Get the current address from Connect. Addresses such as localhost and 127.0.0.1 only reach the device you type them on."],
      ["两端需能互相访问。访客网络可能隔离设备，多网卡电脑请选与对方同网段的地址。可在连接面板刷新诊断结果。","Both devices must be able to reach each other. Guest networks can isolate clients. If you have multiple adapters, choose the shared network and refresh diagnostics."],
      ["让对方把浏览器切回前台，必要时用新链接重新加入。仍无法访问时，检查系统是否允许 LanNook 在当前可信网络接收入站连接。","Bring the receiving browser to the foreground and use a fresh link if needed. Check whether LanNook can receive incoming connections on your trusted network."],
    ],
    tip:["休眠、切换 Wi-Fi 或关闭标签页都可能让设备离线。设备重新上线后，请先核对传输状态。","Sleep, network changes and closing a tab can disconnect a device. Check transfer status after reconnecting."],
    action:"connect",related:"resume"
  },
  {
    key:"privacy",title:["授权、信任与隐私","Access, trust & privacy"],ends:["browser","desktop"],
    summary:["在自己的设备上保留信任，临时访客只给必要的访问时长。","Reserve trust for your own devices and limit access for guests."],
    steps:[
      ["接入时核对名称、IP 和发起时间。设备名称和图形用于识别，不能单独证明对方身份。","Verify the name, IP and timing. Device names and icons help you recognize peers but cannot prove their identity."],
      ["授权可选临时时长；信任会允许同一浏览器再次接入。在「设备」中选择对应设备即可结束授权或撤销信任。","Choose a temporary duration or trust the browser to reconnect. End a session or revoke trust from the device’s details."],
      ["用完共享网络后，关闭服务。若地址或连接码发错了人，请先停止服务，检查已授权的设备。","Stop the service after sharing. If you shared a link or code by mistake, stop the service and review approved devices."],
    ],
    tip:["只在可信的局域网内使用。网页端通过本机的 HTTP 服务传输文件，切勿将端口映射到公网。","Use only on trusted local networks. Browsers transfer files through the host’s HTTP service. Do not expose its port to the public internet."],
    action:"authorization",related:"computer"
  },
];
