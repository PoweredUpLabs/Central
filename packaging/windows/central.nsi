; Central per-user installer (CNTRL-F-001 decision 4, ENG.OPS.100.102.BLD).
;
; Built by scripts/release.sh (step `windows`) on Windows or Linux with the same call:
;   makensis -V2 -DAPP_VERSION=0.0.2 -DBATCH=v26.12.11b1 -DEXE_PATH=...\Central.exe \
;            -DLICENSE_PATH=...\LICENSE -DREADME_PATH=...\README.txt \
;            -DOUT_FILE=...\Central-v26.12.11b1-INSTALL-win11-x64.exe packaging/windows/central.nsi
;
; Installs to %LOCALAPPDATA%\Programs\Central with no admin prompt, adds a Start menu
; entry, an optional desktop shortcut (off by default), a "Run Central" box on the last
; page, and an uninstaller listed in Apps & features (key under HKCU). Uninstall removes
; only what this installer put there; the vault and app data stay where they are.

Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma
RequestExecutionLevel user

!ifndef APP_VERSION
  !error "pass -DAPP_VERSION=<x.y.z>"
!endif
!ifndef BATCH
  !error "pass -DBATCH=<release stamp>"
!endif
!ifndef EXE_PATH
  !error "pass -DEXE_PATH=<path to Central.exe>"
!endif
!ifndef LICENSE_PATH
  !error "pass -DLICENSE_PATH=<path to LICENSE>"
!endif
!ifndef README_PATH
  !error "pass -DREADME_PATH=<path to README.txt>"
!endif
!ifndef OUT_FILE
  !error "pass -DOUT_FILE=<installer output path>"
!endif

!define APP_NAME "Central"
!define PUBLISHER "PoweredUpLabs"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Central"
!define ICON_PATH "${__FILEDIR__}\central.ico"

Name "${APP_NAME}"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\Central"
BrandingText "${APP_NAME} ${APP_VERSION} (batch ${BATCH})"
ShowInstDetails show
ShowUninstDetails show

; Version info on the installer exe itself.
VIProductVersion "${APP_VERSION}.0"
VIFileVersion "${APP_VERSION}.0"
VIAddVersionKey /LANG=1033 "ProductName" "${APP_NAME}"
VIAddVersionKey /LANG=1033 "CompanyName" "${PUBLISHER}"
VIAddVersionKey /LANG=1033 "FileDescription" "${APP_NAME} installer"
VIAddVersionKey /LANG=1033 "FileVersion" "${APP_VERSION}"
VIAddVersionKey /LANG=1033 "ProductVersion" "${APP_VERSION}"
VIAddVersionKey /LANG=1033 "Comments" "batch ${BATCH}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "See LICENSE"

!include "MUI2.nsh"

!define MUI_ICON "${ICON_PATH}"
!define MUI_UNICON "${ICON_PATH}"
!define MUI_ABORTWARNING
!define MUI_COMPONENTSPAGE_NODESC

!define MUI_FINISHPAGE_RUN "$INSTDIR\Central.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Run Central"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "Central (required)" SecApp
  SectionIn RO
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  ; Same folder and key on every batch, so a newer installer upgrades in place.
  File "/oname=Central.exe" "${EXE_PATH}"
  File "/oname=LICENSE" "${LICENSE_PATH}"
  File "/oname=README.txt" "${README_PATH}"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateShortcut "$SMPROGRAMS\Central.lnk" "$INSTDIR\Central.exe" "" "$INSTDIR\Central.exe" 0

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\Central.exe,0"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Comments" "batch ${BATCH}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  SectionGetSize ${SecApp} $0
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $0
SectionEnd

; Optional and off by default (/o).
Section /o "Desktop shortcut" SecDesktop
  SetShellVarContext current
  CreateShortcut "$DESKTOP\Central.lnk" "$INSTDIR\Central.exe" "" "$INSTDIR\Central.exe" 0
SectionEnd

; Removes only what the installer put there: its files in the install folder, the
; shortcuts and the uninstall key. The vault and the config, state and cache folders
; are never touched (see packaging/windows/README.md).
Section "Uninstall"
  SetShellVarContext current
  Delete "$INSTDIR\Central.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$SMPROGRAMS\Central.lnk"
  Delete "$DESKTOP\Central.lnk"

  DeleteRegKey HKCU "${UNINSTALL_KEY}"
SectionEnd
