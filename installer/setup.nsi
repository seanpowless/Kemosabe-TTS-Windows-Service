; HandySTT Installer Script
; NSIS (Nullsoft Scriptable Install System)
; Download NSIS from: https://nsis.sourceforge.io/

!define PRODUCT_NAME "HandySTT"
!define PRODUCT_VERSION "1.0.0"
!define PRODUCT_PUBLISHER "HandySTT Team"
!define PRODUCT_WEB_SITE "https://github.com/handystt/handystt"
!define SERVICE_NAME "HandySTT"

; MUI Settings
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"

Name "${PRODUCT_NAME} ${PRODUCT_VERSION}"
OutFile "HandySTT-Setup-${PRODUCT_VERSION}.exe"
InstallDir "$PROGRAMFILES64\HandySTT"
InstallDirRegKey HKLM "Software\${PRODUCT_NAME}" "InstallDir"
RequestExecutionLevel admin

; Interface Settings
!define MUI_ABORTWARNING
!define MUI_ICON "${NSISDIR}\Contrib\Graphics\Icons\modern-install.ico"
!define MUI_UNICON "${NSISDIR}\Contrib\Graphics\Icons\modern-uninstall.ico"

; Pages
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "LICENSE.txt"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

; Installer Sections
Section "MainSection" SEC01
  SetOutPath "$INSTDIR"
  SetOverwrite on

  ; Install service binary
  File "..\target\release\handystt-service.exe"

  ; Install CLI tool
  File "..\target\release\handystt.exe"

  ; Create data directory
  CreateDirectory "$APPDATA\HandySTT"
  CreateDirectory "$APPDATA\HandySTT\models"
  CreateDirectory "$APPDATA\HandySTT\logs"

  ; Install default config (use $APPDATA instead of C:\ProgramData for non-admin access)
  ; Note: In production, you might want to use $PROGRAMDATA if running as system service
  SetOutPath "$APPDATA\HandySTT"
  File /oname=config.json "..\config.example.json"

  ; Download or bundle model
  ; NOTE: Model is ~473 MB, consider downloading separately or offering as option
  ; For now, we'll create a placeholder
  CreateDirectory "$APPDATA\HandySTT\models\parakeet-tdt-0.6b-v2-int8"

  ; Register Windows Service
  DetailPrint "Registering Windows Service..."
  nsExec::ExecToLog 'sc create ${SERVICE_NAME} binPath= "$INSTDIR\handystt-service.exe" start= auto DisplayName= "HandySTT Speech Service"'
  Pop $0
  ${If} $0 == 0
    DetailPrint "Service registered successfully"
  ${Else}
    DetailPrint "Warning: Service registration returned code $0 (may already exist)"
  ${EndIf}

  ; Start service
  DetailPrint "Starting HandySTT Service..."
  nsExec::ExecToLog 'sc start ${SERVICE_NAME}'
  Pop $0

  ; Add to PATH
  EnVar::SetHKLM
  EnVar::AddValue "PATH" "$INSTDIR"

  ; Create Start Menu shortcuts
  CreateDirectory "$SMPROGRAMS\${PRODUCT_NAME}"
  CreateShortCut "$SMPROGRAMS\${PRODUCT_NAME}\HandySTT CLI.lnk" "$INSTDIR\handystt.exe"
  CreateShortCut "$SMPROGRAMS\${PRODUCT_NAME}\Service Status.lnk" "$INSTDIR\handystt.exe" "status"
  CreateShortCut "$SMPROGRAMS\${PRODUCT_NAME}\Uninstall.lnk" "$INSTDIR\uninstall.exe"

  ; Write uninstaller
  WriteUninstaller "$INSTDIR\uninstall.exe"

  ; Write registry keys
  WriteRegStr HKLM "Software\${PRODUCT_NAME}" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\${PRODUCT_NAME}" "Version" "${PRODUCT_VERSION}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}" "DisplayName" "${PRODUCT_NAME}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}" "UninstallString" "$INSTDIR\uninstall.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}" "DisplayVersion" "${PRODUCT_VERSION}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}" "Publisher" "${PRODUCT_PUBLISHER}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}" "URLInfoAbout" "${PRODUCT_WEB_SITE}"
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}" "NoRepair" 1

SectionEnd

; Uninstaller Section
Section "Uninstall"
  ; Stop service
  DetailPrint "Stopping HandySTT Service..."
  nsExec::ExecToLog 'sc stop ${SERVICE_NAME}'
  Sleep 2000

  ; Delete service
  DetailPrint "Removing Windows Service..."
  nsExec::ExecToLog 'sc delete ${SERVICE_NAME}'

  ; Remove from PATH
  EnVar::SetHKLM
  EnVar::DeleteValue "PATH" "$INSTDIR"

  ; Delete files
  Delete "$INSTDIR\handystt-service.exe"
  Delete "$INSTDIR\handystt.exe"
  Delete "$INSTDIR\uninstall.exe"

  ; Delete shortcuts
  RMDir /r "$SMPROGRAMS\${PRODUCT_NAME}"

  ; Remove directories
  RMDir "$INSTDIR"

  ; Optional: Remove data directory (ask user)
  MessageBox MB_YESNO "Do you want to remove all HandySTT data (models, logs, config)?" IDNO skip_data_removal
    RMDir /r "$APPDATA\HandySTT"
  skip_data_removal:

  ; Remove registry keys
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}"
  DeleteRegKey HKLM "Software\${PRODUCT_NAME}"

  SetAutoClose true
SectionEnd
