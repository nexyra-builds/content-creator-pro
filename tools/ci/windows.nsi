; CC-17: native per-user Windows x64 EXE from the common prepared payload.
; CC-16 signing is enabled only with the wrapper's preselected certificate.
; Managed MSI (CC-18) and native lifecycle qualification remain separate gates.
; https://nsis.sourceforge.io/Docs/Chapter3.html
; https://nsis.sourceforge.io/Docs/Chapter4.html
Unicode true
RequestExecutionLevel user
ManifestDPIAware true
CRCCheck force
; CC-17. Compress files as they enter the data block. Solid mode buffers
; the unpacked Python and media runtimes in a signed 32-bit offset.
SetCompressor lzma
SetDatablockOptimize on
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!include "WinVer.nsh"
!include "WordFunc.nsh"
!include "Sections.nsh"
!ifndef VERSION
  !error "VERSION must be the explicit candidate version."
!endif
!ifndef SOURCE_SHA
  !error "SOURCE_SHA must identify the source revision."
!endif
!ifndef OUTFILE
  !error "OUTFILE must identify the candidate output."
!endif
!include "${PAYLOAD_INCLUDE}"
!ifdef SIGN_WINDOWS
  ; The uninstaller is signed and verified before NSIS embeds its exact bytes.
  ; https://nsis.sourceforge.io/Docs/Chapter5.html#uninstfinalize
  !uninstfinalize '"${SIGN_PWSH}" -NoProfile -NonInteractive -File "${SIGN_HOOK}" -Artifact "%1" -Kind uninstaller' = 0
!endif
!define PRODUCT "Content Creator Pro by Nexyra"
; Stable identity across versions. Do not generate a new uninstall key per build.
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\{598A913E-51B0-4D58-819E-AC4245FA5418}"
!define INSTALL_KEY "Software\Nexyra\Content Creator Pro\Installer"
!define PROGID "Nexyra.ContentCreatorPro.Project"
!define CLASSES "Software\Classes"
Name "${PRODUCT}"
OutFile "${OUTFILE}"
InstallDir ""
Icon "${PAYLOAD_ICON}"
UninstallIcon "${PAYLOAD_ICON}"
VIProductVersion "${NUMERIC_VERSION}"
VIAddVersionKey /LANG=1033 "ProductName" "${PRODUCT}"
VIAddVersionKey /LANG=1033 "CompanyName" "Nexyra"
!ifdef SIGN_WINDOWS
  VIAddVersionKey /LANG=1033 "FileDescription" "Content Creator Pro preview setup"
!else
  VIAddVersionKey /LANG=1033 "FileDescription" "Content Creator Pro unsigned preview setup"
!endif
VIAddVersionKey /LANG=1033 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "Comments" "Source revision ${SOURCE_SHA}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "Nexyra and contributors; see installed license notices"
ShowInstDetails show
ShowUninstDetails show
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Var PreviousDirectory

!macro CheckOwnedDirectory PATH
  System::Call 'kernel32::GetFileAttributesW(w "${PATH}") i.r0'
  ${If} $0 != -1
    IntOp $0 $0 & 0x400
    ${If} $0 != 0
      MessageBox MB_OK|MB_ICONSTOP "An application folder is a link or redirected directory. Setup will not follow it or remove its contents." /SD IDOK
      SetErrorLevel 2
      Abort
    ${EndIf}
  ${EndIf}
!macroend

!macro DeleteOwnedFile PATH
  ${If} ${FileExists} "${PATH}"
    ClearErrors
    Delete "${PATH}"
    ${If} ${Errors}
      MessageBox MB_OK|MB_ICONSTOP "An application file could not be removed. Close background processing and retry uninstallation. Project files are not removed." /SD IDOK
      SetErrorLevel 2
      Abort
    ${EndIf}
  ${EndIf}
!macroend

; A managed install is never removed by this per-user setup.
!macro CheckManagedInstall ROOT
  StrCpy $0 0
  ${Do}
    EnumRegKey $1 ${ROOT} "Software\Microsoft\Windows\CurrentVersion\Uninstall" $0
    ${If} $1 == ""
      ${ExitDo}
    ${EndIf}
    IntOp $0 $0 + 1
    ReadRegDWORD $2 ${ROOT} "Software\Microsoft\Windows\CurrentVersion\Uninstall\$1" "WindowsInstaller"
    ${If} $2 == 1
      ReadRegStr $3 ${ROOT} "Software\Microsoft\Windows\CurrentVersion\Uninstall\$1" "DisplayName"
      ${If} $3 == "${PRODUCT}"
      ${OrIf} $3 == "Content Creator Pro"
        MessageBox MB_OK|MB_ICONSTOP "A managed Content Creator Pro installation is present. Ask its administrator to upgrade or remove it before installing this per-user preview. Projects were not changed." /SD IDOK
        SetErrorLevel 2
        Abort
      ${EndIf}
    ${EndIf}
  ${Loop}
!macroend


Section "Content Creator Pro (required)" Application
  SectionIn RO
  !insertmacro CheckOwnedDirectory "$INSTDIR"
  ; Require an empty destination unless it is this installer's own prior path.
  ${If} $INSTDIR != $PreviousDirectory
    FindFirst $0 $1 "$INSTDIR\*"
    ${DoWhile} $1 != ""
      ${If} $1 != "."
      ${AndIf} $1 != ".."
        FindClose $0
        MessageBox MB_OK|MB_ICONSTOP "Choose an empty installation folder. No existing files were changed." /SD IDOK
        SetErrorLevel 2
        Abort
      ${EndIf}
      FindNext $0 $1
    ${Loop}
    FindClose $0
  ${EndIf}
  ${If} $PreviousDirectory != ""
    ${IfNot} ${FileExists} "$PreviousDirectory\Uninstall.exe"
      MessageBox MB_OK|MB_ICONSTOP "The previous installation's uninstaller is missing. Repair or remove that installation first. Projects were not changed." /SD IDOK
      SetErrorLevel 2
      Abort
    ${EndIf}
    InitPluginsDir
    ClearErrors
    CopyFiles /SILENT "$PreviousDirectory\Uninstall.exe" "$PLUGINSDIR\previous-uninstall.exe"
    ${IfNot} ${Errors}
      ExecWait '"$PLUGINSDIR\previous-uninstall.exe" /S _?=$PreviousDirectory' $0
    ${EndIf}
    ${If} ${Errors}
    ${OrIf} $0 != 0
      MessageBox MB_OK|MB_ICONSTOP "The previous installation could not be removed safely. Close Content Creator Pro and its background workers, then retry. Projects were not changed." /SD IDOK
      SetErrorLevel 2
      Abort
    ${EndIf}
  ${EndIf}
  SetOverwrite on
  ClearErrors
  !insertmacro InstallPayload
  ${If} ${Errors}
    MessageBox MB_OK|MB_ICONSTOP "Setup could not write the application files. Retry setup after resolving the disk or permission error." /SD IDOK
    SetErrorLevel 2
    Abort
  ${EndIf}
  SetOutPath "$INSTDIR"
  ClearErrors
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  ${If} ${Errors}
    MessageBox MB_OK|MB_ICONSTOP "Setup could not create its uninstaller. Resolve the disk or permission error and run setup again." /SD IDOK
    SetErrorLevel 2
    Abort
  ${EndIf}
  CreateDirectory "$SMPROGRAMS\Content Creator Pro"
  CreateShortcut "$SMPROGRAMS\Content Creator Pro\Content Creator Pro.lnk" "$INSTDIR\creator-desktop.exe" "" "$INSTDIR\resources\icon.ico"
  CreateShortcut "$SMPROGRAMS\Content Creator Pro\Uninstall.lnk" "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${INSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${INSTALL_KEY}" "Version" "${VERSION}"
  WriteRegStr HKCU "${INSTALL_KEY}" "SourceSha" "${SOURCE_SHA}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${PRODUCT}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "Nexyra"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" '"$INSTDIR\resources\icon.ico",0'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  WriteRegStr HKCU "${CLASSES}\${PROGID}" "" "Content Creator Pro project"
  WriteRegStr HKCU "${CLASSES}\${PROGID}\DefaultIcon" "" '"$INSTDIR\resources\icon.ico",0'
  WriteRegStr HKCU "${CLASSES}\${PROGID}\shell\open\command" "" '"$INSTDIR\creator-desktop.exe" --open "%1"'
  WriteRegStr HKCU "${CLASSES}\.ccpro\OpenWithProgids" "${PROGID}" ""
  ${If} ${Errors}
    MessageBox MB_OK|MB_ICONSTOP "Setup could not register its shortcuts or application metadata. Resolve the permission error and run setup again." /SD IDOK
    SetErrorLevel 2
    Abort
  ${EndIf}
  ReadRegStr $0 HKCU "${CLASSES}\.ccpro" ""
  ${If} $0 == ""
    WriteRegStr HKCU "${CLASSES}\.ccpro" "" "${PROGID}"
  ${EndIf}
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
  SetErrorLevel 0
SectionEnd

Section /o "Desktop shortcut" DesktopShortcut
  CreateShortcut "$DESKTOP\Content Creator Pro.lnk" "$INSTDIR\creator-desktop.exe" "" "$INSTDIR\resources\icon.ico"
SectionEnd

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "This package requires Windows x64." /SD IDOK
    SetErrorLevel 2
    Abort
  ${EndIf}
  ${IfNot} ${AtLeastWin10}
    MessageBox MB_OK|MB_ICONSTOP "This package requires Windows 10 or later." /SD IDOK
    SetErrorLevel 2
    Abort
  ${EndIf}
  SetRegView 64
  SetShellVarContext current
  !insertmacro CheckManagedInstall HKLM64
  !insertmacro CheckManagedInstall HKLM32
  !insertmacro CheckManagedInstall HKCU64
  !insertmacro CheckManagedInstall HKCU32
  ReadRegStr $PreviousDirectory HKCU "${INSTALL_KEY}" "InstallLocation"
  ${If} $INSTDIR == ""
    ${If} $PreviousDirectory != ""
      StrCpy $INSTDIR $PreviousDirectory
    ${Else}
      StrCpy $INSTDIR "$LOCALAPPDATA\Programs\Nexyra\Content Creator Pro"
    ${EndIf}
  ${EndIf}
  ReadRegStr $0 HKCU "${INSTALL_KEY}" "Version"
  ${If} $0 != ""
    ${VersionCompare} $0 "${VERSION}" $1
    ${If} $1 == 1
      MessageBox MB_OK|MB_ICONSTOP "A newer Content Creator Pro version is installed. This setup will not downgrade it." /SD IDOK
      SetErrorLevel 2
      Abort
    ${EndIf}
  ${EndIf}
  ${If} ${FileExists} "$DESKTOP\Content Creator Pro.lnk"
    !insertmacro SelectSection ${DesktopShortcut}
  ${EndIf}
FunctionEnd

; Lock checks precede every deletion. Never terminate an application or discard
; unsaved work merely to upgrade or uninstall it.
!macro CheckCodeFile PATH
  ${If} ${FileExists} "${PATH}"
    System::Call 'kernel32::CreateFileW(w "${PATH}", i 0x40000000, i 0, p 0, i 3, i 0, p 0) p.r0'
    ${If} $0 == -1
      MessageBox MB_OK|MB_ICONSTOP "Close Content Creator Pro and any running background processing before uninstalling or upgrading it." /SD IDOK
      SetErrorLevel 2
      Abort
    ${EndIf}
    System::Call 'kernel32::CloseHandle(p r0)'
  ${EndIf}
!macroend

Function un.onInit
  SetRegView 64
  SetShellVarContext current
  !insertmacro CheckOwnedCodeLocks
FunctionEnd

Section "Uninstall"
  SetOutPath "$TEMP"
  ClearErrors
  !insertmacro UninstallPayload
  Delete "$INSTDIR\Uninstall.exe"
  Delete "$SMPROGRAMS\Content Creator Pro\Content Creator Pro.lnk"
  Delete "$SMPROGRAMS\Content Creator Pro\Uninstall.lnk"
  RMDir "$SMPROGRAMS\Content Creator Pro"
  Delete "$DESKTOP\Content Creator Pro.lnk"
  ; Association removal is conditional: do not erase a later handler's choice.
  ReadRegStr $0 HKCU "${CLASSES}\${PROGID}\shell\open\command" ""
  ${If} $0 == '"$INSTDIR\creator-desktop.exe" --open "%1"'
    DeleteRegKey HKCU "${CLASSES}\${PROGID}"
    DeleteRegValue HKCU "${CLASSES}\.ccpro\OpenWithProgids" "${PROGID}"
    ReadRegStr $0 HKCU "${CLASSES}\.ccpro" ""
    ${If} $0 == "${PROGID}"
      DeleteRegValue HKCU "${CLASSES}\.ccpro" ""
    ${EndIf}
    DeleteRegKey /ifempty HKCU "${CLASSES}\.ccpro\OpenWithProgids"
    DeleteRegKey /ifempty HKCU "${CLASSES}\.ccpro"
  ${EndIf}
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "${INSTALL_KEY}"
  RMDir "$INSTDIR"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
  ; Project packets, imported originals, application preferences and unknown
  ; user-created files are deliberately outside the owned-file removal list.
  SetErrorLevel 0
SectionEnd
