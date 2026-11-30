param(
    [string]$Version = "0.4.0",
    [switch]$SkipInstaller
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $root
try {
    $cargoToml = Get-Content (Join-Path $root "crates\egui-app\Cargo.toml") -Raw -Encoding UTF8
    if ($cargoToml -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
        throw "无法从 Cargo.toml 读取版本号"
    }
    $cargoVersion = $Matches[1]
    if ($Version -ne $cargoVersion) {
        throw "打包版本 $Version 与 Cargo.toml 版本 $cargoVersion 不一致"
    }

    cargo build --release -p token-quota-egui
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build 失败，退出码：$LASTEXITCODE"
    }

    $exe = Join-Path $root "target\release\token-quota-rust.exe"
    if (-not (Test-Path $exe)) {
        throw "未找到 release 可执行文件：$exe"
    }

    $stage = Join-Path $root "target\package"
    if (Test-Path $stage) {
        Remove-Item $stage -Recurse -Force
    }
    New-Item -ItemType Directory -Force -Path $stage | Out-Null
    Copy-Item $exe $stage

    $readme = @(
        "Token 额度面板（Rust / egui 版）",
        "",
        "运行：双击 token-quota-rust.exe",
        "演示：token-quota-rust.exe --demo",
        "配置文件：%APPDATA%\TokenQuotaWidget\config.json",
        "自动刷新间隔：1-60 分钟（默认 5 分钟）",
        "",
        "本程序无需安装 Java 或 .NET 运行时，仅依赖 Windows 系统组件。"
    ) -join [Environment]::NewLine
    [System.IO.File]::WriteAllText(
        (Join-Path $stage "使用说明.txt"),
        $readme,
        [System.Text.UTF8Encoding]::new($false)
    )

    $zip = Join-Path $root "target\release\token-quota-rust-$Version-windows-x64.zip"
    if (Test-Path $zip) {
        Remove-Item $zip -Force
    }
    Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip -CompressionLevel Optimal

    $exeInfo = Get-Item $exe
    $zipInfo = Get-Item $zip
    $result = [ordered]@{
        Exe = $exeInfo.FullName
        ExeBytes = $exeInfo.Length
        ExeMiB = [math]::Round($exeInfo.Length / 1MB, 2)
        Zip = $zipInfo.FullName
        ZipBytes = $zipInfo.Length
        ZipMiB = [math]::Round($zipInfo.Length / 1MB, 2)
        ExeSha256 = (Get-FileHash $exe -Algorithm SHA256).Hash
        ZipSha256 = (Get-FileHash $zip -Algorithm SHA256).Hash
    }

    if (-not $SkipInstaller) {
        & (Join-Path $root "installer.ps1") -Version $Version
        $setup = Join-Path $root "target\release\token-quota-rust-$Version-setup.exe"
        if (-not (Test-Path $setup)) {
            throw "未找到安装包：$setup"
        }
        $setupInfo = Get-Item $setup
        $result.Installer = $setupInfo.FullName
        $result.InstallerBytes = $setupInfo.Length
        $result.InstallerMiB = [math]::Round($setupInfo.Length / 1MB, 2)
        $result.InstallerSha256 = (Get-FileHash $setup -Algorithm SHA256).Hash
    }

    [pscustomobject]$result | Format-List
}
finally {
    Pop-Location
}