param(
    [string]$OutputDir = $env:OUT_DIR,
    [string]$LoaderArch = $env:OPENXR_ARCH
)
$ErrorActionPreference = 'Stop'
$version = '1.1.47'
$sha512 = 'EC3E3C41D1F639F03805A1E35471C455B8F88E8B4E496870F1F4B72471C2964324F68CFDF929AC1807B129F816B55C843C48B634A2E20CCA400920E7DF4A4A3B'
$package = Join-Path $OutputDir "openxr.$version.nupkg"
# Windows PowerShell launched from pwsh on CI may lack Get-FileHash.
function Test-OpenXRPackage {
    if (!(Test-Path -LiteralPath $package)) { return $false }
    $hasher = [Security.Cryptography.SHA512]::Create()
    try {
        $digest = $hasher.ComputeHash([IO.File]::ReadAllBytes($package))
        return [BitConverter]::ToString($digest).Replace('-', '') -eq $sha512
    } finally {
        $hasher.Dispose()
    }
}

if (!(Test-OpenXRPackage)) {
    $ProgressPreference = 'SilentlyContinue'
    Invoke-WebRequest -UseBasicParsing -Uri "https://api.nuget.org/v3-flatcontainer/openxr/$version/openxr.$version.nupkg" -OutFile $package
    if (!(Test-OpenXRPackage)) {
        throw 'OpenXR NuGet package failed SHA-512 verification'
    }
}

Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive = [IO.Compression.ZipFile]::OpenRead($package)
try {
    $entry = $archive.GetEntry("native/$LoaderArch/bin/openxr_loader.dll")
    $destination = Join-Path $OutputDir 'openxr_loader.dll'
    [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $destination, $true)
} finally {
    $archive.Dispose()
}
