param(
    [string]$Version = "0.4.0",
    [string]$IsccPath = ""
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $root
try {
    $exe = Join-Path $root "target\release\token-quota-rust.exe"
    $readme = Join-Path $root "target\package\使用说明.txt"
    if (-not (Test-Path $exe)) {
        throw "未找到 release 可执行文件，请先运行 package.ps1"
    }
    if (-not (Test-Path $readme)) {
        throw "未找到使用说明，请先运行 package.ps1"
    }

    if (-not $IsccPath) {
        $candidates = @(
            (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"),
            (Join-Path $env:LOCALAPPDATA "Inno Setup 6\ISCC.exe"),
            "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
            "C:\Program Files\Inno Setup 6\ISCC.exe"
        )
        $IsccPath = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
    }
    if (-not $IsccPath) {
        throw "未找到 ISCC.exe，请安装 Inno Setup 6：winget install JRSoftware.InnoSetup"
    }

    & $IsccPath "/DVersion=$Version" (Join-Path $root "installer\installer.iss")
    if ($LASTEXITCODE -ne 0) {
        throw "Inno Setup 编译失败，退出码：$LASTEXITCODE"
    }

    $setup = Join-Path $root "target\release\token-quota-rust-$Version-setup.exe"
    if (-not (Test-Path $setup)) {
        throw "未找到安装包：$setup"
    }
    $info = Get-Item $setup
    [pscustomobject]@{
        Installer = $info.FullName
        Bytes = $info.Length
        MiB = [math]::Round($info.Length / 1MB, 2)
        Sha256 = (Get-FileHash $setup -Algorithm SHA256).Hash
    } | Format-List
}
finally {
    Pop-Location
}