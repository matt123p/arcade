$ErrorActionPreference = 'Stop'
$rc = (Get-Command rc.exe -ErrorAction SilentlyContinue).Source
if (!$rc) {
    $hostArch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'arm64' } else { 'x64' }
    $rc = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\$hostArch\rc.exe" |
        Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
}
if (!$rc) { throw 'Windows SDK resource compiler (rc.exe) not found.' }
& $rc /nologo /fo "$env:OUT_DIR\icon.res" packaging/icon.rc
exit $LASTEXITCODE
