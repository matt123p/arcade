param([switch]$Proof, [switch]$Listings, [string]$FFmpegPath = $env:FFMPEG)
$ErrorActionPreference = 'Stop'
if ($Proof -and $Listings) { throw 'Choose either -Proof or -Listings.' }
Push-Location "$PSScriptRoot\.."
$oldProduction = $env:TINYARCADE_PRODUCTION
$oldEncoder = $env:FFMPEG
try {
    if ($FFmpegPath) {
        $env:FFMPEG = (Resolve-Path -LiteralPath $FFmpegPath).Path
    }
    $env:TINYARCADE_PRODUCTION = '1'
    if ($Listings) {
        cargo run --locked --release --example store-art -- --listings
        if ($LASTEXITCODE) { throw 'Could not generate listing art' }
    }
    cargo build --locked --release --features trailers
    if ($LASTEXITCODE) { throw 'Could not build the trailer generator' }
    Copy-Item target/release/tinyarcade.exe target/TinyARCADE-Trailers.exe -Force
    # Leave the normal console-free game in the packaging directory.
    cargo build --locked --release
    if ($LASTEXITCODE) { throw 'Could not restore the standard release build' }
    $options = @('--trailers')
    if ($Proof) { $options += '--proof' }
    if ($Listings) { $options += '--listings' }
    & .\target\TinyARCADE-Trailers.exe @options
    if ($LASTEXITCODE) { throw 'Trailer generation failed' }
} finally {
    $env:TINYARCADE_PRODUCTION = $oldProduction
    $env:FFMPEG = $oldEncoder
    Pop-Location
}
