# Build initial release ZIPs, one per deliverable.
#   .100x/make-release.ps1 -WebOnly      (web package only)
#   .100x/make-release.ps1               (both; needs cargo +nightly build --release)
param([switch]$WebOnly, [switch]$NativeOnly)
$ErrorActionPreference = "stop"
Add-Type -AssemblyName System.IO.Compression.FileSystem
$root = (Resolve-Path ".").Path
$out = Join-Path $root "releases"
New-Item -ItemType Directory -Force $out | Out-Null

function Make-Zip([string]$Source, [string]$Name) {
  $zip = Join-Path $out $Name
  if (Test-Path $zip) { Remove-Item $zip -Force }
  [System.IO.Compression.ZipFile]::CreateFromDirectory(
    $Source, $zip,
    [System.IO.Compression.CompressionLevel]::Fastest, $false)
  $item = Get-Item $zip
  "{0} = {1:N1} MB" -f $Name, ($item.Length / 1MB)
  return $zip
}

if (!$NativeOnly) {
  $web = Join-Path $root "vrm-local-web"
  if (!(Test-Path (Join-Path $web "start-local.cmd"))) { throw "web package missing: run .100x/build-web-package.ps1" }
  Make-Zip $web "vrm-avatar-maker-local-web-v0.1.0.zip" | Out-Null
}

if (!$WebOnly) {
  $exe = Join-Path $root "target\release\vrm-avatar-studio.exe"
  if (!(Test-Path $exe)) { throw "native exe missing: cargo +nightly build --release" }
  $stage = Join-Path $out "stage-native\vrm-avatar-studio"
  if (Test-Path (Join-Path $out "stage-native")) { Remove-Item (Join-Path $out "stage-native") -Recurse -Force }
  New-Item -ItemType Directory -Force $stage | Out-Null
  Copy-Item $exe (Join-Path $stage "vrm-avatar-studio.exe")
  Copy-Item (Join-Path $root "web") (Join-Path $stage "web") -Recurse

  $utf8 = New-Object System.Text.UTF8Encoding($false)
  $readme = @'
# VRM 化身工坊 · Windows 原生版（初版）

双击 `vrm-avatar-studio.exe` 运行。窗口里就是完整的 VRM 编辑器：中文默认，右上角 `EN / 中文` 可切换；修改身体、皮肤、发型、服装后，点「下载 VRM」或「下载 GLB」会先弹出文件夹选择框（默认定位到最近一次使用的文件夹），选好后保存。

- 不需要安装、不需要浏览器、不需要联网：网页资源都在 `web/` 文件夹里，服务只监听 127.0.0.1。
- 需要 Windows 10/11 x64 和 WebView2 运行时（Win 11 / 安装了 Edge 的 Win 10 通常已自带）。
- 设置和最近文件夹记在 `%APPDATA%\VrmAvatarStudio\`。
- 初版已知限制：在 175% 显示缩放的机器上，内嵌页面会被放大裁切，底部的下载按钮可能看不到。需要下载时可先用同批发布的网页版（`vrm-avatar-maker-local-web-v0.1.0.zip`），或把显示缩放调到 100%。

English: double-click `vrm-avatar-studio.exe`. The editor runs locally in the window; no install, no browser, no internet. Downloads ask for a folder first and remember the last 5. WebView2 runtime required. Initial release: on 175% DPI displays the embedded page is cropped; use the web edition in this release or set display scaling to 100% to download.
'@
  [System.IO.File]::WriteAllText((Join-Path $stage "README.txt"), $readme, $utf8)
  Make-Zip $stage "vrm-avatar-studio-v0.1.0-win-x64.zip" | Out-Null
  Remove-Item (Join-Path $out "stage-native") -Recurse -Force
}

# Checksums for both archives present in this folder.
$sums = Get-ChildItem $out -Filter "*.zip" | ForEach-Object {
  $hash = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
  "$hash  $($_.Name)"
}
$sums | Out-File (Join-Path $out "SHA256SUMS.txt") -Encoding ascii
$sums
