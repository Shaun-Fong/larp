# Installs dlssg_for_sm86 beside larp.exe, so larp's Streamline DLSS frame
# generation can run on RTX 20 (SM75) and RTX 30 (SM86) cards.
#
# larp.exe imports dxgi.dll, so the release's alternatives\dxgi.dll is used as
# the proxy: the Windows loader loads it at process start, before larp makes
# its D3D12 device and before Streamline is initialized. The release's
# version.dll is deliberately not used: larp does not import version.dll, so
# it would never load.
#
# See docs\dlssg-sm86.md.

#Requires -Version 5.1
[CmdletBinding()]
param(
    # The larp package's bin folder (the one with larp.exe).
    [string]$BinDir = (Join-Path (Get-Location) 'bin'),

    # An already downloaded dlssg-release-0.4.3-x64.zip. Downloaded when omitted.
    [string]$Zip,

    [string]$Url = 'https://github.com/sdli1995/dlssg_for_sm86/releases/download/0.4.3/dlssg-release-0.4.3-x64.zip',

    # SHA-256 of the release zip. Pass '' to skip the check for another build.
    [string]$Sha256 = 'ABC7EA3813D95558D6D46F5618145D35E413D897F61409E507E5EA951C009560',

    # Also copy the optional sr, rr and xefg folders (larp does not use them).
    [switch]$Full,

    # Set HwSchMode=2 when HAGS is off. Needs an elevated shell and a reboot.
    [switch]$EnableHags,

    # Replace a dxgi.dll / ini that is already there without keeping a .before- copy.
    [switch]$Force
)

$ErrorActionPreference = 'Stop'
$version = '0.4.3'
$BinDir = [IO.Path]::GetFullPath($BinDir)
$temp = Join-Path ([IO.Path]::GetTempPath()) ('dlssg-sm86-' + [guid]::NewGuid().ToString('N'))

function Get-Sha256([string]$Path) {
    (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash
}

function Install-File([string]$Source, [string]$Destination) {
    if (Test-Path -LiteralPath $Destination) {
        if ((Get-Sha256 $Source) -eq (Get-Sha256 $Destination)) {
            Write-Host "unchanged  $Destination"
            return
        }
        if (-not $Force) {
            Copy-Item -LiteralPath $Destination -Destination "$Destination.before-dlssg-sm86" -Force
            Write-Host "backed up  $Destination.before-dlssg-sm86"
        }
    }
    Copy-Item -LiteralPath $Source -Destination $Destination -Force
    Write-Host "installed  $Destination"
}

if (-not (Test-Path -LiteralPath $BinDir)) {
    throw "no bin folder at $BinDir"
}
if (-not (Test-Path -LiteralPath (Join-Path $BinDir 'larp.exe'))) {
    Write-Warning "no larp.exe in $BinDir; installing the files anyway"
}

New-Item -ItemType Directory -Path $temp | Out-Null
try {
    if (-not $Zip) {
        $Zip = Join-Path $temp "dlssg-release-$version-x64.zip"
        Write-Host "downloading $Url"
        Invoke-WebRequest -Uri $Url -OutFile $Zip -UseBasicParsing
    }
    $Zip = [IO.Path]::GetFullPath($Zip)
    if (-not (Test-Path -LiteralPath $Zip)) {
        throw "not found: $Zip"
    }
    $hash = Get-Sha256 $Zip
    if ($Sha256 -and $hash -ne $Sha256.ToUpperInvariant()) {
        throw "SHA-256 mismatch for ${Zip}: got $hash, expected $Sha256"
    }
    Write-Host "zip        $Zip"
    Write-Host "sha256     $hash"

    Expand-Archive -LiteralPath $Zip -DestinationPath $temp -Force
    $package = $temp
    if (-not (Test-Path -LiteralPath (Join-Path $package 'dlssg_sm86.ini'))) {
        $dirs = @(Get-ChildItem -LiteralPath $temp -Directory)
        if ($dirs.Count -eq 1) {
            $package = $dirs[0].FullName
        } else {
            throw "no dlssg_sm86.ini in the zip"
        }
    }

    $proxy = Join-Path $package 'alternatives\dxgi.dll'
    $ini = Join-Path $package 'dlssg_sm86.ini'
    $mod = Join-Path $package 'dlssg_sm86'
    foreach ($required in @($proxy, $ini, (Join-Path $mod 'backend\sm86_backend.dll'), (Join-Path $mod 'kernels\fg_kernels.dll'), (Join-Path $mod 'runtime\nvngx_dlssg.dll'))) {
        if (-not (Test-Path -LiteralPath $required)) {
            throw "the release is missing $required"
        }
    }

    $otherProxy = @('version.dll', 'winmm.dll', 'dbghelp.dll', 'dinput8.dll', 'd3d12.dll') |
        ForEach-Object { Join-Path $BinDir $_ } |
        Where-Object { Test-Path -LiteralPath $_ }
    if ($otherProxy) {
        Write-Warning "another proxy DLL is already in ${BinDir}: $($otherProxy -join ', '); keep only one"
    }

    Install-File $proxy (Join-Path $BinDir 'dxgi.dll')
    Install-File $ini (Join-Path $BinDir 'dlssg_sm86.ini')

    $modTarget = Join-Path $BinDir 'dlssg_sm86'
    if ($Full) {
        $parts = @(Get-ChildItem -LiteralPath $mod -Directory)
    } else {
        $parts = @('backend', 'kernels', 'runtime') | ForEach-Object { Get-Item -LiteralPath (Join-Path $mod $_) }
    }
    foreach ($part in $parts) {
        Copy-Item -LiteralPath $part.FullName -Destination $modTarget -Recurse -Force
        Write-Host "installed  $(Join-Path $modTarget $part.Name)"
    }
    foreach ($dir in @('logs', 'capture')) {
        New-Item -ItemType Directory -Force -Path (Join-Path $modTarget $dir) | Out-Null
    }

    # HAGS is Streamline's own gate: it refuses DLSS-G while the setting is off.
    $hagsKey = 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers'
    $hags = $null
    try {
        $hags = (Get-ItemProperty -LiteralPath $hagsKey -Name HwSchMode -ErrorAction Stop).HwSchMode
    } catch {
        $hags = $null
    }
    if ($hags -eq 2) {
        Write-Host 'HAGS is on.'
    } else {
        Write-Warning "Hardware-accelerated GPU scheduling is off (HwSchMode=$hags). Streamline refuses DLSS-G until it is on and Windows is restarted."
        if ($EnableHags) {
            $admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
            if (-not $admin) {
                Write-Warning 'not elevated: run this script from an administrator shell to set HwSchMode'
            } else {
                New-ItemProperty -LiteralPath $hagsKey -Name HwSchMode -PropertyType DWord -Value 2 -Force | Out-Null
                Write-Host 'HAGS enabled: restart Windows before starting the game.'
            }
        } else {
            Write-Host 'Re-run with -EnableHags, or turn it on in Settings > System > Display > Graphics.'
        }
    }

    Write-Host ''
    Write-Host 'done. For a diagnostic log, set [Logging] Level=2 in bin\dlssg_sm86.ini;'
    Write-Host 'each run then writes bin\dlssg_sm86\logs\dlssg_sm86.log.'
} finally {
    Remove-Item -LiteralPath $temp -Recurse -Force -ErrorAction SilentlyContinue
}
