Unicode true
RequestExecutionLevel user
ManifestDPIAware true
SetCompressor /SOLID lzma
!include "MUI2.nsh"
!include "x64.nsh"
!define REGKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\TinyArcade"
!define MUI_ICON "${STAGE}\TinyArcade.ico"
!define MUI_UNICON "${STAGE}\TinyArcade.ico"

Name "Tiny Arcade"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\Tiny Arcade"
VIProductVersion "${NUMERIC_VERSION}.0"
VIAddVersionKey "ProductName" "Tiny Arcade"
VIAddVersionKey "FileDescription" "Tiny Arcade ${ARCH} Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "© 2026 Matt Pyne"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\tinyarcade.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function .onInit
!if "${ARCH}" == "arm64"
    ${IfNot} ${IsNativeARM64}
!else
    ${IfNot} ${IsNativeAMD64}
!endif
        MessageBox MB_OK|MB_ICONSTOP "This installer requires ${ARCH} Windows. Download the package for your processor." /SD IDOK
        SetErrorLevel 1
        Abort
    ${EndIf}
FunctionEnd

Section "Tiny Arcade"
    SetOutPath "$INSTDIR"
    File "${STAGE}\tinyarcade.exe"
    File "${STAGE}\openxr_loader.dll"
    File "${STAGE}\vcruntime140.dll"
    File "${STAGE}\TinyArcade.ico"
    File "${STAGE}\LICENSE"
    File "${STAGE}\COPYING"
    SetOutPath "$INSTDIR\store"
    File "${STAGE}\store\COPYRIGHT.txt"
    SetOutPath "$INSTDIR"
    File "${STAGE}\CREDITS.md"
    File "${STAGE}\THIRD-PARTY.txt"
    File "${STAGE}\*OFL.txt"
    WriteUninstaller "$INSTDIR\Uninstall.exe"
    CreateShortcut "$SMPROGRAMS\Tiny Arcade.lnk" "$INSTDIR\tinyarcade.exe" "" "$INSTDIR\TinyArcade.ico"
    WriteRegStr HKCU "${REGKEY}" "DisplayName" "Tiny Arcade"
    WriteRegStr HKCU "${REGKEY}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${REGKEY}" "Publisher" "Matt Pyne"
    WriteRegStr HKCU "${REGKEY}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${REGKEY}" "DisplayIcon" "$INSTDIR\TinyArcade.ico"
    WriteRegStr HKCU "${REGKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
    WriteRegStr HKCU "${REGKEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
    WriteRegDWORD HKCU "${REGKEY}" "NoModify" 1
    WriteRegDWORD HKCU "${REGKEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
    Delete "$SMPROGRAMS\Tiny Arcade.lnk"
    DeleteRegKey HKCU "${REGKEY}"
    Delete "$INSTDIR\tinyarcade.exe"
    Delete "$INSTDIR\openxr_loader.dll"
    Delete "$INSTDIR\vcruntime140.dll"
    Delete "$INSTDIR\TinyArcade.ico"
    Delete "$INSTDIR\LICENSE"
    Delete "$INSTDIR\COPYING"
    Delete "$INSTDIR\store\COPYRIGHT.txt"
    RMDir "$INSTDIR\store"
    Delete "$INSTDIR\CREDITS.md"
    Delete "$INSTDIR\THIRD-PARTY.txt"
    Delete "$INSTDIR\DMSans-OFL.txt"
    Delete "$INSTDIR\LibreBaskerville-OFL.txt"
    Delete "$INSTDIR\Uninstall.exe"
    RMDir "$INSTDIR"
SectionEnd
