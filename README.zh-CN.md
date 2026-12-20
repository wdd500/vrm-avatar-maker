# VRM 化身工坊 · 简体中文说明

在浏览器或 Windows 桌面上离线制作 VRM 1.0 化身：调整身体、五官、皮肤、眼睛、发型、胡须、眼镜、帽子、服装与妆容，然后下载 VRM 或 GLB。所有素材均为 CC0（公有领域），生成的化身可自由使用。

- **原项目仓库**：https://github.com/ffunch/vrm-avatar-maker
- **原项目在线演示**：https://avatars.somanyrooms.com/editor/
- **本项目仓库**：https://github.com/wdd500/vrm-avatar-maker

这是原项目的本地化封装：编辑器源码保留原样，增加简体中文界面、一键离线运行与原生窗口外壳；化身计算、贴图与 VRM 导出逻辑没有重写。

## 选择哪个版本

| 版本 | 适合 | 运行方式 |
| --- | --- | --- |
| 本地网页版 | 任何 Windows 10/11、想用浏览器打开 | 解压 ZIP，双击 `start-local.cmd` |
| Windows 原生版 | 想要独立窗口、不显示浏览器 | 解压 ZIP，双击 `vrm-avatar-studio.exe` |

两个版本都**完全离线**：不需要安装、不需要联网、不需要开发者服务器。页面只请求本机的 `127.0.0.1`，照片和化身数据不会上传。

## 本地网页版

1. 下载并解压 `vrm-avatar-maker-local-web-v0.1.0.zip` 到任意目录。
2. 双击 `start-local.cmd`：会自动启动本地静态服务并打开默认浏览器。
3. 界面默认中文；面板右上角 `EN / 中文` 可切换，选择会保存在本机浏览器里。
4. 点「下载 VRM」保存到浏览器下载目录，「下载 GLB」用于 Blender / 游戏引擎。
5. 关闭 `start-local.cmd` 打开的黑色命令行窗口即可停止服务。

文件夹内容：`start-local.cmd`（一键启动）、`local-server.exe`（约 220 KB 的本地服务）、`web/`（完整编辑器资源，约 150 MB）、`README.md`。

## Windows 原生版

1. 下载并解压 `vrm-avatar-studio-v0.1.0-win-x64.zip`。
2. 双击 `vrm-avatar-studio.exe`；窗口内就是完整的编辑器。
3. 点「下载 VRM」或「下载 GLB」时，会先弹出原生文件夹选择框，默认定位到最近一次使用的文件夹；记住最近 5 个文件夹。取消弹窗则取消下载。
4. 设置与最近文件夹保存在 `%APPDATA%\VrmAvatarStudio\`。

需要 Windows 10/11 x64 与 WebView2 运行时（Windows 11 或安装了 Edge 的 Windows 10 通常已自带）。

**初版已知限制**：在 175% 显示缩放的机器上，内嵌页面会被放大裁切，底部的下载按钮可能看不到。此时请改用本地网页版，或把 Windows 显示缩放调到 100%。

## 从源码构建

```powershell
cargo +nightly build --release              # 原生版 exe
cargo +nightly build --release --bin local_server  # 本地服务
.100x\build-web-package.ps1                 # 生成 vrm-local-web/ 文件夹
.100x\make-release.ps1                      # 生成两个发布 ZIP 与 SHA256SUMS.txt
```

需要 Rust nightly（gpui-macros 使用了 nightly 特性）。发布包位于 `releases/`。

## 隐私

全程离线运行：没有外部网络请求、没有账号、没有云上传。照片只在浏览器内通过 MediaPipe 处理，VRM 在浏览器内生成。原项目的素材与导出逻辑保持不变。

## 致谢

基于 [ffunch/vrm-avatar-maker](https://github.com/ffunch/vrm-avatar-maker) 制作，感谢原作者与 MakeHuman 社区提供的 CC0 素材。
