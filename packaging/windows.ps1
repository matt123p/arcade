param(
    [ValidateSet('x64', 'arm64')] [string]$Arch = 'x64',
    [switch]$Store,
    [switch]$LocalMsix
)
$ErrorActionPreference = 'Stop'
if ($Store -and $LocalMsix) { throw 'Choose either -Store or -LocalMsix.' }
$msix = $Store -or $LocalMsix
Set-Location "$PSScriptRoot\.."
$version = (Get-Content Cargo.toml | Select-String '^version = "(\d+\.\d+\.\d+)"$').Matches.Groups[1].Value
if (!$msix -and $env:TINYARCADE_VERSION) { $version = $env:TINYARCADE_VERSION }
if ($version -notmatch '^(\d+\.\d+\.\d+)(?:[-+][0-9A-Za-z.+-]+)?$') { throw 'Invalid package version' }
$numericVersion = $Matches[1]
# Store packages reserve the final revision field for Microsoft.
$msixVersion = "$numericVersion.0"
$localIdentity = @{}
if ($msix -and (Test-Path -LiteralPath .env.local)) {
    foreach ($line in Get-Content -LiteralPath .env.local -Encoding UTF8) {
        if ($line -match '^\s*(APPX_IDENTITY_NAME|APPX_PUBLISHER|APPX_PUBLISHER_DISPLAY_NAME|TEST_APPX_THUMBPRINT)\s*=\s*(.*)$') {
            $localIdentity[$Matches[1]] = $Matches[2].Trim().Trim('"', "'")
        }
    }
}
$identity = if ($env:APPX_IDENTITY_NAME) { $env:APPX_IDENTITY_NAME } else { $localIdentity.APPX_IDENTITY_NAME }
$publisher = if ($env:APPX_PUBLISHER) { $env:APPX_PUBLISHER } else { $localIdentity.APPX_PUBLISHER }
$display = if ($env:APPX_PUBLISHER_DISPLAY_NAME) { $env:APPX_PUBLISHER_DISPLAY_NAME } else { $localIdentity.APPX_PUBLISHER_DISPLAY_NAME }
if ($msix -and (!$identity -or !$publisher -or !$display)) {
    throw 'Set APPX_IDENTITY_NAME, APPX_PUBLISHER and APPX_PUBLISHER_DISPLAY_NAME for the Microsoft Store.'
}
$release = 'target/release'
$crossArm = $Arch -eq 'arm64' -and [Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'Arm64'
if ($crossArm) { $release = 'target/aarch64-pc-windows-msvc/release' }
# Package the pinned loader even when Cargo keeps build outputs elsewhere.
& "$PSScriptRoot/../build-openxr.ps1" -OutputDir (Resolve-Path $release).Path -LoaderArch $Arch
$runtime = Get-ChildItem "C:\Program Files*\Microsoft Visual Studio\*\*\VC\Redist\MSVC\*\$Arch\Microsoft.VC*.CRT\vcruntime140.dll" |
    Sort-Object FullName -Descending | Select-Object -First 1
if (!$runtime -and $crossArm) { $runtime = Get-Item target/arm-tools/vcruntime140.dll }
if (!$runtime) { throw "Missing $Arch Visual C++ redistributable files" }

$out = New-Item -ItemType Directory -Force target/packages
$stage = New-Item -ItemType Directory "target/windows-$Arch-$([guid]::NewGuid())"
$base = "tinyarcade-$version-windows-$Arch"
Copy-Item "$release/tinyarcade.exe","$release/openxr_loader.dll",$runtime.FullName,LICENSE,COPYING,CREDITS.md,THIRD-PARTY.txt,assets/*OFL.txt $stage.FullName
New-Item -ItemType Directory "$stage/store" | Out-Null
Copy-Item packaging/COPYRIGHT.txt "$stage/store/"

if ($msix) {
    Add-Type -AssemblyName System.Drawing
    # Generate the Store logos with a host-native executable when cross-compiling.
    $generator = Start-Process -FilePath .\target\release\tinyarcade.exe -ArgumentList "--icon `"$stage\icon.png`"" -Wait -PassThru
    if ($generator.ExitCode) { throw 'Icon generation failed' }
    $icon = [System.Drawing.Image]::FromFile("$stage\icon.png")
    try {
        foreach ($size in 44,50,150) {
            $bitmap = [System.Drawing.Bitmap]::new($icon,$size,$size)
            $bitmap.Save("$stage\Logo$size.png",[System.Drawing.Imaging.ImageFormat]::Png)
            $bitmap.Dispose()
        }
    } finally { $icon.Dispose() }
} else {
    Copy-Item assets/TinyArcade.ico $stage.FullName
    $compiler = (Get-Command makensis.exe -ErrorAction SilentlyContinue).Source
    if (!$compiler) { $compiler = "${env:ProgramFiles(x86)}\NSIS\makensis.exe" }
    if (!(Test-Path -LiteralPath $compiler)) { throw 'Install NSIS 3 or add makensis.exe to PATH.' }
    & $compiler /V2 "/DARCH=$Arch" "/DVERSION=$version" "/DNUMERIC_VERSION=$numericVersion" "/DSTAGE=$stage" "/DOUTPUT=$out\$base-setup.exe" "$PSScriptRoot\windows.nsi"
    if ($LASTEXITCODE) { throw 'NSIS installer build failed' }
    return
}
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" |
    Sort-Object FullName -Descending | Select-Object -First 1
if (!$sdk) { throw "Missing Windows SDK MakeAppx" }
@"
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
 xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
 xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
 IgnorableNamespaces="uap rescap">
 <Identity Name="$([Security.SecurityElement]::Escape($identity))" Publisher="$([Security.SecurityElement]::Escape($publisher))" Version="$msixVersion" ProcessorArchitecture="$Arch"/>
 <Properties>
  <DisplayName>TinyARCADE</DisplayName>
  <PublisherDisplayName>$([Security.SecurityElement]::Escape($display))</PublisherDisplayName>
  <Logo>Logo50.png</Logo>
 </Properties>
 <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.19041.0" MaxVersionTested="10.0.26100.0"/></Dependencies>
 <Resources><Resource Language="en-us"/></Resources>
 <Applications>
  <Application Id="TinyArcade" Executable="tinyarcade.exe" EntryPoint="Windows.FullTrustApplication">
   <uap:VisualElements DisplayName="TinyARCADE" Description="Ten arcade and tabletop games" BackgroundColor="transparent" Square150x150Logo="Logo150.png" Square44x44Logo="Logo44.png"/>
  </Application>
 </Applications>
 <Capabilities><rescap:Capability Name="runFullTrust"/></Capabilities>
</Package>
"@ | Set-Content "$stage\AppxManifest.xml" -Encoding UTF8
$package = "$out\$base-store.msix"
if ($LocalMsix) {
    $thumb = if ($env:TEST_APPX_THUMBPRINT) { $env:TEST_APPX_THUMBPRINT } else { $localIdentity.TEST_APPX_THUMBPRINT }
    if ($thumb -notmatch '^[a-f0-9]{40}$') { throw 'Set TEST_APPX_THUMBPRINT to the local test certificate thumbprint.' }
    $cert = Get-Item -LiteralPath "Cert:\CurrentUser\My\$thumb"
    if (!$cert.HasPrivateKey -or $cert.Subject -ne $publisher) {
        throw 'The local test certificate must match APPX_PUBLISHER and have a private key.'
    }
    $package = "$stage.msix"
}
& $sdk.FullName pack /o /d $stage.FullName /p $package
if ($LASTEXITCODE) { throw 'MakeAppx failed' }
if ($LocalMsix) {
    $signtool = Join-Path $sdk.DirectoryName 'signtool.exe'
    & $signtool sign /sha1 $thumb /fd SHA256 $package
    if ($LASTEXITCODE) { throw 'Local MSIX signing failed' }
    & $signtool verify /pa /v $package
    if ($LASTEXITCODE) { throw 'Local MSIX signature verification failed' }
    Copy-Item -LiteralPath $package -Destination "$out\$base-local.msix" -Force
    Write-Host "Verified local package: $out\$base-local.msix"
}
