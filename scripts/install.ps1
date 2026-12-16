#Requires -Version 5.1
<#
  Antigravity SmartDNS Desktop — One-Click Windows Desktop Installer (FA / EN)
  Repository: https://github.com/naderloocodelab/antigravity-smartdns-desktop | License: MIT
  Installs the standalone native Windows .exe and creates Desktop & Start Menu shortcuts.
#>

param(
    [ValidateSet("en", "fa")]
    [string]$Lang = "fa"
)

$ErrorActionPreference = "Stop"
$Repo = "naderloocodelab/antigravity-smartdns-desktop"
$ExeAsset = "antigravity-smartdns-desktop.exe"
$InstallDir = Join-Path $env:LOCALAPPDATA "AntigravitySmartDNS"
$TargetExe = Join-Path $InstallDir $ExeAsset

function Write-Bilingual($En, $Fa, $Color = "Cyan") {
    if ($Lang -eq "fa") { Write-Host $Fa -ForegroundColor $Color } else { Write-Host $En -ForegroundColor $Color }
}

Write-Bilingual "==> Installing Antigravity SmartDNS Desktop ($Repo)..." "==> در حال نصب اپلیکیشن ویندوزی آنتی‌گراویتی اسمارت‌دی‌ان‌اس ($Repo)..." "Green"

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

$ReleaseUrl = "https://github.com/$Repo/releases/latest/download/$ExeAsset"
$Downloaded = $false

try {
    Write-Bilingual "Downloading standalone Windows .exe from GitHub Releases..." "در حال دانلود فایل اجرایی آماده (.exe) از GitHub Releases..."
    Invoke-WebRequest -Uri $ReleaseUrl -OutFile $TargetExe -UseBasicParsing
    $Downloaded = $true
} catch {
    Write-Bilingual "Prebuilt release not ready yet — checking local Rust/Cargo..." "نسخه آماده در Releases پیدا نشد — بررسی Rust/Cargo برای ساخت محلی..." "Yellow"
}

if (-not $Downloaded) {
    if (Get-Command cargo -ErrorAction SilentlyContinue) {
        $TmpDir = Join-Path $env:TEMP ("ag-bypass-" + [guid]::NewGuid().ToString("N"))
        git clone --depth 1 "https://github.com/$Repo.git" $TmpDir
        Push-Location $TmpDir
        cargo build --release
        Copy-Item "target\release\antigravity-smartdns-desktop.exe" $TargetExe -Force
        Pop-Location
        Remove-Item $TmpDir -Recurse -Force
    } else {
        Write-Bilingual "Please wait ~3 minutes for GitHub Actions to finish building the .exe, then run this command again." "لطفاً حدود ۳ دقیقه صبر کنید تا GitHub Actions ساخت فایل .exe را تمام کند و سپس این دستور را مجدداً اجرا کنید." "Red"
        exit 1
    }
}

# Add to User PATH
$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir", "User")
}

# Create Windows Desktop & Start Menu Shortcuts
$WshShell = New-Object -ComObject WScript.Shell
$DesktopShortcut = Join-Path ([Environment]::GetFolderPath("Desktop")) "Antigravity SmartDNS Desktop.lnk"
$StartMenuShortcut = Join-Path ([Environment]::GetFolderPath("Programs")) "Antigravity SmartDNS Desktop.lnk"

foreach ($ShortcutPath in @($DesktopShortcut, $StartMenuShortcut)) {
    $Shortcut = $WshShell.CreateShortcut($ShortcutPath)
    $Shortcut.TargetPath = $TargetExe
    $Shortcut.WorkingDirectory = $InstallDir
    $Shortcut.Description = "Antigravity SmartDNS Desktop (FA / EN)"
    $Shortcut.IconLocation = "$TargetExe,0"
    $Shortcut.Save()
}

Write-Bilingual "Installed! Shortcut created on your Desktop. Launching Native Windows UI now..." "نصب کامل شد! میانبر روی دسکتاپ شما ساخته شد. در حال باز کردن پنجره ویندوزی..." "Green"
Start-Process -FilePath $TargetExe
