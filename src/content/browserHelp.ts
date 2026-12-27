type Pair = readonly [zh:string,en:string];

export interface BrowserGuide {
  key:string;
  title:Pair;
  summary:Pair;
  steps:Pair[];
  tip:Pair;
  action:"mobile-transfers" | "mobile-send";
}
export const browserHelp: BrowserGuide[] = [
  { key:"join", title:["第一次连接","First connection"], summary:["连接到运行 LanNook 的电脑。","Join the computer running LanNook."],
    steps:[
      ["把两台设备接入同一个可信网络。电脑点「连接设备」，用手机相机扫描二维码，也可以在另一台电脑上打开直连链接。","Connect to the same trusted network. Select Connect on the computer, then scan the QR code or open the invite link on your other computer."],
      ["无法扫码时，在浏览器打开面板上的地址，输入六位配对码。配对码只能使用一次，超过五分钟就需要刷新。","If scanning isn't possible, open the displayed address in your browser. Enter the six-digit code. Each code works once and expires after five minutes."],
      ["如果显示等待确认，请看电脑的「设备」页。核对设备名称和 IP 地址，再选择授权时长并点「允许接入」。","If approval is required, open Devices on the host. Check the name and IP address, choose the duration and allow the connection."],
    ],tip:["连上 Wi-Fi 仍不通？访客网络可能把设备隔开。先核对电脑上的连接地址，再试「网络诊断」。","Still offline? Guest Wi-Fi can isolate devices. Check the address and open Network diagnostics on the host."],action:"mobile-send"},
  { key:"send",title:["发送到电脑","Send to the computer"],summary:["把照片、视频或文件发到电脑的接收目录。","Transfer photos, videos or documents to the host."],
    steps:[
      ["打开「发送」，轻点上方的设备名称。选带有「直传」标记的主机，核对名称。","Open Send. Tap the target device and select the host. Check the name and Direct label."],
      ["点「选择文件」。可以再添加文件，也可以移除选错的项目。对照文件数量和大小后，点下方发送按钮。","Tap Choose files. Add more or remove individual items. Check the file count and size, then tap Send."],
      ["等待电脑完成校验。进度到达 100% 只代表数据已送达，显示完成后再关掉页面。","Wait for verification on the host. A full progress bar means the data arrived. Keep the page open until completion is confirmed."],
    ],tip:["电脑端到「接收文件」里按文件名搜索。一个批次里有多份文件时，每一份都有单独的记录。","Search Received files on the host by name. Files from a single batch appear individually."],action:"mobile-send"},
  {key:"receive",title:["接收与下载","Receive and download"],summary:["先看是谁发来的，再决定要不要接收。","Review the sender and files before accepting."],
    steps:[
      ["让对方在电脑上选择这台设备并发送。保持浏览器打开，看到轻提示后点「查看文件」。","Ask the host to send to this device. Keep this tab open and tap Review on the incoming notice."],
      ["错过提示也没关系。待接收的文件保留在页面上方，点开可查看文件名、数量和接收期限。关掉预览不会拒绝。","A pending request stays at the top of the page. Open it to check names, file count and expiration. Closing the preview keeps it pending."],
      ["确认无误后点「接受并下载」。若浏览器询问是否允许下载多个文件，请只在确认来源后允许。失败的文件可单独重试。","Tap Accept and download. Approve multiple downloads only if you trust the sender. Retry any failed item individually."],
    ],tip:["在浏览器下载记录中找文件。iPhone 可到「文件」App 的「下载」中查找。图片不会自动加入相册。","Look in browser downloads. On an iPhone check Downloads in Files. Pictures do not automatically enter Photos."],action:"mobile-transfers"},
  {key:"resume",title:["传到一半停了","Resume an interrupted upload"],summary:["保留原标签页，从已确认的分块继续。","Keep the original tab and resume verified chunks."],
    steps:[
      ["先看「传输」里的状态。对方还没接收时，进度不动很正常。处于暂停时，先确认主机服务还在运行。","Open Transfers. Progress may stop while the recipient decides. If paused, check that the host is still running."],
      ["让设备重新连上原来的网络，回到选择文件时的浏览器标签页。在「发送」里点继续或重试。","Reconnect to the same network. In the original browser tab, return to Send and tap Resume or Retry."],
      ["系统会先核对批次和已收分块。最后一步中断时，可再次确认结果，无需立即重发所有文件。","LanNook checks the batch and stored chunks first. If final confirmation was interrupted, check the result before starting a new transfer."],
    ],tip:["刷新、关闭标签页或浏览器回收页面后，文件授权可能丢失。此时需要重新选择原文件。","Refreshing, closing, or discarding this tab may revoke access to the files. Select them again if needed."],action:"mobile-transfers"},
  {key:"relay",title:["发送给另一台手机","Send to another browser"],summary:["两台浏览器都要先连接同一台主机。","Both browsers must join the same host."],
    steps:[
      ["让接收方扫码加入，并在电脑端通过确认。双方都要保持页面打开。","Have the recipient join and get approval from the host. Keep both pages open."],
      ["点设备名称，选择对方的手机、平板或电脑。看到「中转」时，文件会先传到主机。","Select the other phone, tablet or computer. The Relay label means the host will receive the files first."],
      ["接收方点「查看文件」并下载。上传到主机后，仍需等待对方接收，这两个阶段会分别显示。","Have the recipient review and download the files. Uploading to the host and receiving on the final device are separate steps."],
    ],tip:["接收方不在线时不要换成其他设备发送。请先让对方重新打开原来的浏览器页面。","If the recipient is offline, ask them to reopen the original page. Never substitute a different device."],action:"mobile-send"},
  {key:"privacy",title:["授权和隐私","Access and privacy"],summary:["谁可以访问，哪里可以撤销。","See who has access and how to revoke it."],
    steps:[
      ["连接二维码和直连链接含有接入信息。只分享给你认识的人，不要把它们发布到公共群聊。","QR codes and invite links contain connection credentials. Share them privately with the intended recipient."],
      ["临时使用时不要勾选信任。浏览器会保存设备标识和会话凭据，用于重新打开页面时识别本机。","For temporary use, leave Trust unchecked. Device identity and session credentials are stored in this browser for reconnecting."],
      ["在主机「设备」页可结束会话、撤销信任或忘记设备。移除记录不会删除已经下载到设备上的文件。","On the host, open Devices to end a session, revoke trust or forget a device. Existing downloads will remain on the receiving device."],
    ],tip:["局域网网页使用 HTTP。请使用可信网络，传输敏感文件前先自行加密。","The local browser page uses HTTP. Use a trusted network and encrypt sensitive files before sending."],action:"mobile-send"}
];
