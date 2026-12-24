param([ValidateSet('x64','arm64')] [string]$Arch = 'x64')
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot\.."
$installer = @(Get-ChildItem "target/packages/*-windows-$Arch-setup.exe")
if ($installer.Count -ne 1) { throw 'Expected exactly one installer' }
$dir = Join-Path $env:LOCALAPPDATA 'Programs\Tiny Arcade'
$link = Join-Path ([Environment]::GetFolderPath('Programs')) 'Tiny Arcade.lnk'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\TinyArcade'
if ((Test-Path -LiteralPath $dir,$link,$key) -contains $true) {
    throw 'Existing Tiny Arcade installation or shortcut detected. Refusing to overwrite it.'
}
function Invoke-SilentSetup([string]$Path) {
    $process = Start-Process -FilePath $Path -ArgumentList '/S' -Wait -PassThru -WindowStyle Hidden
    if ($process.ExitCode -ne 0) { throw "$Path failed with exit code $($process.ExitCode)" }
}
$uninstaller = Join-Path $dir 'Uninstall.exe'
try {
    Invoke-SilentSetup $installer[0].FullName
    foreach ($path in $link, $key, $uninstaller, "$dir\TinyArcade.ico", "$dir\vcruntime140.dll") {
        if (!(Test-Path -LiteralPath $path)) { throw "Missing $path" }
    }
    foreach ($file in 'tinyarcade.exe','openxr_loader.dll') {
        if ((Get-FileHash "$dir\$file").Hash -ne (Get-FileHash "target/release/$file").Hash) {
            throw "Installed file mismatch for $file"
        }
    }
    Write-Host 'Installed files, shortcut and registration verified.'
} finally {
    if (Test-Path -LiteralPath $uninstaller) { Invoke-SilentSetup $uninstaller }
}
foreach ($path in $dir, $link, $key) {
    if (Test-Path -LiteralPath $path) { throw "Uninstall left $path behind" }
}
Write-Host 'Uninstall verified.'
