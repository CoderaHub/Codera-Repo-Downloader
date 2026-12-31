Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!include "FileFunc.nsh"
!define APP "Codera Repo Downloader"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\CoderaRepoDownloader"
!define MUI_ICON "..\Backend\icons\icon.ico"
Name "${APP}"
OutFile "..\..\Codera-Repo-Downloader-${BUILD}-Windows-x64-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Codera Repo Downloader"
RequestExecutionLevel user
SetCompress off
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK "64-bit Windows is required."
    Abort
  ${EndIf}
FunctionEnd
Section
  SetOutPath "$INSTDIR"
  File "/oname=Codera Repo Downloader.exe" "..\..\Codera Repo Downloader v${VER} Build ${BUILD}.exe"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  ${If} $INSTDIR == "$LOCALAPPDATA\Programs\Codera Repo Downloader"
    CreateShortcut "$SMPROGRAMS\Codera Repo Downloader.lnk" "$INSTDIR\Codera Repo Downloader.exe"
    WriteRegStr HKCU "${KEY}" "DisplayName" "${APP}"
    WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VER}.${BUILD}"
    WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\Codera Repo Downloader.exe"
    WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  ${EndIf}
SectionEnd
Section "Uninstall"
  Delete "$INSTDIR\Codera Repo Downloader.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  ${If} $INSTDIR == "$LOCALAPPDATA\Programs\Codera Repo Downloader"
    Delete "$SMPROGRAMS\Codera Repo Downloader.lnk"
    DeleteRegKey HKCU "${KEY}"
  ${EndIf}
SectionEnd
