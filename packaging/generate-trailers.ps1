param([switch]$Proof, [string]$FFmpegPath = $env:FFMPEG)
$ErrorActionPreference = 'Stop'
Push-Location "$PSScriptRoot\.."
$oldProduction = $env:TINYARCADE_PRODUCTION
$oldEncoder = $env:FFMPEG
try {
    if ($FFmpegPath) {
        $env:FFMPEG = (Resolve-Path -LiteralPath $FFmpegPath).Path
    }
    $env:TINYARCADE_PRODUCTION = '1'
    cargo build --locked --release --features trailers
    if ($LASTEXITCODE) { throw 'Could not build the trailer generator' }
    Copy-Item target/release/tinyarcade.exe target/TinyARCADE-Trailers.exe -Force
    # Leave the normal console-free game in the packaging directory.
    cargo build --locked --release
    if ($LASTEXITCODE) { throw 'Could not restore the standard release build' }
    $options = @('--trailers')
    if ($Proof) { $options += '--proof' }
    & .\target\TinyARCADE-Trailers.exe @options
    if ($LASTEXITCODE) { throw 'Trailer generation failed' }
} finally {
    $env:TINYARCADE_PRODUCTION = $oldProduction
    $env:FFMPEG = $oldEncoder
    Pop-Location
}
