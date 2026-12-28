# 发行文件与签名验证

**26.12.28** · [CNB 下载](https://cnb.cool/feng-qiao/lannook/-/releases/tag/v26.12.28) · [GitHub 下载](https://github.com/zep4yrs/lannook/releases/tag/v26.12.28) · [验证记录](testing/v26.12.28.md) · [安装指南](../README.md#download)

## 用户下载时需要核对什么

1. 核对项目为 `zep4yrs/lannook` 或 `feng-qiao/lannook`，版本标签为 `v26.12.28`，文件名与处理器架构匹配。
2. 获取同一版本的 `SHA256SUMS.txt`，逐字比较你下载的文件与清单中同名条目的哈希值。清单不会包含它自身。
3. 哈希值不同、来源不明或系统策略阻止时，停止安装。请勿关闭防护或把随包证书导入受信任根证书库。

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\LanNook_26.12.28_x64-setup.exe
Get-AuthenticodeSignature -LiteralPath .\LanNook_26.12.28_x64-setup.exe |
  Select-Object Status, StatusMessage, SignerCertificate
```

```bash
# macOS
shasum -a 256 LanNook_26.12.28_macOS_arm64_experimental.dmg
hdiutil verify LanNook_26.12.28_macOS_arm64_experimental.dmg

# Linux
sha256sum LanNook_26.12.28_Linux_amd64_experimental.deb
dpkg-deb -f LanNook_26.12.28_Linux_amd64_experimental.deb Version Architecture
```

| 校验方式 | 用途与边界 |
| --- | --- |
| SHA-256 清单 | 发现文件内容与发布时不一致。校验清单也需要从可信来源取得 |
| Windows Authenticode | 本版使用项目自签名证书。可查看签名证书及状态，系统可能报告发布者不受信任 |
| Windows 更新器签名 | 通过应用内置公钥核对安装包字节与配套 `.sig`。与系统的发布者信任判断分别处理 |
| macOS 临时签名 | 原生构建时执行架构、应用签名和 DMG 完整性检查。本版未使用 Developer ID，未经 Apple 公证 |
| Linux 文件 | 通过包元数据、可执行文件架构和 SHA-256 检查。没有提供独立的软件源签名 |

参考 [Tauri 更新器](https://v2.tauri.app/plugin/updater/)、[Tauri macOS 签名](https://v2.tauri.app/distribute/sign/macos/) 和 [Apple 应用来源说明](https://support.apple.com/zh-cn/102445)。

## 用源码核对 Windows 更新签名

下载一个安装包及同名 `.sig` 到同一目录。验证程序从本仓库的 [Tauri 配置](../src-tauri/tauri.conf.json)读取公开验证密钥，调用 `minisign-verify` 进行校验。它不会安装或执行待验证的程序。请先准备 [开发环境](../README.md#development)。

```powershell
cargo run --locked --manifest-path src-tauri/Cargo.toml --example verify_update -- .\LanNook_26.12.28_x64-setup.exe
```

成功时会显示 `Verified` 和文件路径。若返回错误，请先核对文件是否来自同一版本、同一安装格式，且签名文件名恰好为完整安装包名加 `.sig`。

## 维护者发布顺序

1. 使用 `node scripts/check-version.mjs v26.12.28` 校验版本，按锁文件安装依赖并运行前后端测试。
2. 在 Windows 构建过程中完成程序和最终安装包的 Authenticode 签名。再为已经定稿的 EXE、MSI 生成更新器签名。不要对已生成更新签名的文件重新签名、压缩或修改资源。
3. 使用上面的验证程序核对每一个最终文件。将两份 `.sig` 的完整内容分别填入对应的更新平台条目。`windows-x86_64` 和 `windows-x86_64-nsis` 选用 EXE，`windows-x86_64-msi` 选用 MSI。
4. 实验构建只读源码，在单独的原生任务中生成 DMG、DEB 和 AppImage。本版更新清单只列 Windows 平台，其他系统由用户手动下载。每个平台的产物需与构建提交、目标架构和测试记录对应。
5. 汇总安装包、更新签名、更新清单和发行说明，再生成 SHA-256 清单。先将附件放入发行草稿，逐一核对，再公开发布。最后从公开入口重新下载并比较字节。
6. 保留现有发布标签。若发现已发布二进制需要修改，应分配新版本、重新测试和生成签名。涉及排版、使用指南或截图的后续修订可以在主分支和发行说明中更新。

签名私钥、密码、访问令牌、签名上传地址和个人诊断文件均不得提交。源码构建者可以关闭本地更新签名产物，详见[本地构建参数](../README.md#development)。

## English summary

Use the matching line in `SHA256SUMS.txt` to check your download. The Windows packages carry the project's self-signed certificate, so Windows may report an untrusted publisher. The updater separately checks a detached signature with the application's public key. To verify a package locally, place its `.sig` next to it and run the Rust example shown above. A successful check prints `Verified` without executing the installer.

The Mac apps are ad-hoc signed and have no Developer ID signature or Apple notarization. Linux packages have checksums and package checks. Both experimental platforms are distributed through manual downloads. Keep system protections in place and stop if a checksum differs or policy blocks installation.