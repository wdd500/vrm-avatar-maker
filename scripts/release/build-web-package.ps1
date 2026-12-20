# Rebuild the one-click offline web package from the current web/ tree and the
# release server binary. Run after any change to web/editor/* or src/server.rs:
#   cargo +nightly build --release --bin local_server
#   .100x\build-web-package.ps1
$ErrorActionPreference = "stop"
$root = (Resolve-Path ".").Path
$dest = Join-Path $root "vrm-local-web"
$exe = Join-Path $root "target\release\local_server.exe"

if (!(Test-Path $exe)) { throw "build the server first: cargo +nightly build --release --bin local_server" }
if (Test-Path $dest) { Remove-Item $dest -Recurse -Force }
New-Item -ItemType Directory -Path $dest | Out-Null

Copy-Item (Join-Path $root "web") (Join-Path $dest "web") -Recurse
Copy-Item $exe (Join-Path $dest "local-server.exe")

$utf8 = New-Object System.Text.UTF8Encoding($false)
$launcher = @'
@echo off
chcp 65001 >nul
cd /d "%~dp0"
echo.
echo   VRM Avatar Maker - local web edition
echo   The browser opens on the editor. Close this window to stop the server.
echo.
local-server.exe
'@
[System.IO.File]::WriteAllText((Join-Path $dest "start-local.cmd"), $launcher, $utf8)

$readme = @'
# VRM 化身工坊 · 本地网页版

一个完整、离线、可拷贝的网页包。双击 `start-local.cmd`，默认浏览器会打开编辑器；关闭弹出的黑色命令行窗口即停止服务。

## 三步使用

1. 把整个 `vrm-local-web` 文件夹拷到任意 Windows 10/11 目录（不需要安装、不需要联网）。
2. 双击 `start-local.cmd`。
3. 浏览器打开后就是中文界面：调身体、皮肤与眼睛、发型，点「下载 VRM」或「下载 GLB」即可保存文件。

- 停止：关闭 `start-local.cmd` 打开的命令行窗口。
- 语言：面板右上角 `EN / 中文`。选择会记在本机浏览器里；下次打开仍是上次的语言。默认中文。
- 下载：VRM 文件存到浏览器的默认下载目录；GLB 用于 Blender / 游戏引擎。

## 这台机器上会发生什么

`local-server.exe` 只监听 `127.0.0.1:8765`（端口被占用时依次试到 8765+9），把本文件夹 `web/` 里的文件送给浏览器。它不连接外网，不上传任何照片或化身数据，也不需要 Python、Node、npm 或开发者服务器。浏览器使用本机安装的版本；WebGL 可用即可（Windows 上的 Edge / Chrome 均可）。

如果 8765..8774 都被占用，命令行会提示；关掉占用程序，或设置环境变量 `VRM_LOCAL_PORT` 指定别的端口后重新启动。

## 文件夹里有什么

- `start-local.cmd` — 一键启动，并打开默认浏览器。
- `local-server.exe` — 约 280 KB 的本地静态服务（Rust，标准库实现），仅监听回环地址。
- `web/` — 编辑器的全部原始文件：HTML、JS 模块、three.js / three-vrm / mediapipe 库、avatar 与服装资源、预设、贴图（约 150 MB）。源码没有重写，化身计算和 VRM 导出保持原样。
- `README.md` — 本文件。

## 隐私

全程离线：页面只请求 `127.0.0.1`；照片只在浏览器里处理，不会上传。关闭命令行窗口后本机不再有服务在运行。

---

English: double-click `start-local.cmd`; the default browser opens the editor on `http://127.0.0.1:8765/editor/`. Close the console to stop the server. Everything is local; nothing is uploaded. Language and downloads work offline.
'@
[System.IO.File]::WriteAllText((Join-Path $dest "README.md"), $readme, $utf8)

$files = (Get-ChildItem $dest -Recurse -File | Measure-Object).Count
$mb = [math]::Round((Get-ChildItem $dest -Recurse -File | Measure-Object Length -Sum).Sum / 1MB, 1)
"package=$dest files=$files size=${mb}MB"
Get-ChildItem $dest | Select-Object Name,Length | Format-Table -AutoSize | Out-String
