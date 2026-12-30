Unicode true

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"

!define APP_NAME        "MouseDriver"
!ifndef APP_VERSION
  !define APP_VERSION   "0.2.35"
!endif
!define APP_EXE         "MouseDriver.exe"
!define APP_UID        "MouseDriver.Native"
!define UNINST_KEY      "Software\Microsoft\Windows\CurrentVersion\Uninstall\MouseDriver-Rust"
!define RUN_KEY         "Software\Microsoft\Windows\CurrentVersion\Run"

Name "${APP_NAME}"
Caption "${APP_NAME} ${APP_VERSION} 安装程序"
BrandingText "${APP_NAME} ${APP_VERSION}"

OutFile "bin\MouseDriver-Setup-${APP_VERSION}.exe"




InstallDir "$LOCALAPPDATA\Programs\${APP_NAME}"
InstallDirRegKey HKCU "${UNINST_KEY}" "InstallLocation"

RequestExecutionLevel user

VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey "ProductName"     "${APP_NAME}"
VIAddVersionKey "FileDescription" "${APP_NAME} 安装程序"
VIAddVersionKey "FileVersion"     "${APP_VERSION}"
VIAddVersionKey "ProductVersion"  "${APP_VERSION}"
VIAddVersionKey "LegalCopyright"  "AGPL-3.0-or-later"

SetCompressor zlib

SetDatablockOptimize on
CRCCheck on
XPStyle on
ShowInstDetails show
ShowUninstDetails show

Icon     "app.ico"
UninstallIcon "app.ico"
!define MUI_ICON   "app.ico"
!define MUI_UNICON "app.ico"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_BITMAP "wizard-header.bmp"
!define MUI_HEADERIMAGE_RIGHT
!define MUI_WELCOMEFINISHPAGE_BITMAP "wizard-side.bmp"
!define MUI_ABORTWARNING




!define MUI_DIRECTORYPAGE_TEXT_TOP "下面显示的就是程序文件夹，点“下一步”后文件会放在这里。$\r$\n$\r$\n如果改成别的文件夹（例如 D:\Tools），安装程序会在里面新建 ${APP_NAME} 子文件夹，最终装到 D:\Tools\${APP_NAME}。"

!define MUI_PAGE_CUSTOMFUNCTION_LEAVE "AppendSubfolder"
!insertmacro MUI_PAGE_DIRECTORY

!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES

!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "立即启动 ${APP_NAME}"
!define MUI_FINISHPAGE_LINK "查看说明文档"
!define MUI_FINISHPAGE_LINK_LOCATION "$INSTDIR\README.md"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "SimpChinese"
Function AppendSubfolder
  ${Do}
    StrCpy $R2 "$INSTDIR" 1 -1
    ${If} $R2 != "\"
      ${ExitDo}
    ${EndIf}
    StrCpy $INSTDIR "$INSTDIR" -1
  ${Loop}
  ${If} $INSTDIR == ""
    MessageBox MB_ICONSTOP "请选择一个安装位置。" /SD IDOK
    Abort
  ${EndIf}
  ${GetFileName} "$INSTDIR" $R3
  ${If} $R3 != "${APP_NAME}"
  ${AndIf} $R3 != "MouseDriver-Rust"
    StrCpy $INSTDIR "$INSTDIR\${APP_NAME}"
  ${EndIf}
  ${If} ${FileExists} "$INSTDIR\resources\app\main.cjs"
  ${OrIf} ${FileExists} "$INSTDIR\resources\app.asar"
    MessageBox MB_ICONSTOP "此处已有旧版程序，请选择其他安装位置。" /SD IDOK
    Abort
  ${EndIf}
  ClearErrors
  CreateDirectory "$INSTDIR"
  GetTempFileName $R4 "$INSTDIR"
  ${If} ${Errors}
    MessageBox MB_ICONSTOP "无法写入 $INSTDIR，请选择其他文件夹。" /SD IDOK
    Abort
  ${EndIf}
  Delete "$R4"
  ${If} ${FileExists} "$INSTDIR\${APP_EXE}"
    ClearErrors
    FileOpen $0 "$INSTDIR\${APP_EXE}" a
    ${If} ${Errors}
      MessageBox MB_ICONSTOP "请先退出正在运行的 MouseDriver，再继续安装。" /SD IDOK
      Abort
    ${EndIf}
    FileClose $0
  ${EndIf}
FunctionEnd

Function .onInit
  SetShellVarContext current
  ReadRegStr $0 HKCU "${UNINST_KEY}" "InstallLocation"
  ReadRegStr $1 HKCU "${UNINST_KEY}" "DisplayIcon"
  ${If} $0 == ""
  ${AndIf} $1 == "$LOCALAPPDATA\Programs\MouseDriver-Rust\MouseDriver.exe"
  ${AndIf} $INSTDIR == "$LOCALAPPDATA\Programs\MouseDriver"
    StrCpy $INSTDIR "$LOCALAPPDATA\Programs\MouseDriver-Rust"
  ${EndIf}
  ${If} ${Silent}
    Call AppendSubfolder
  ${EndIf}
FunctionEnd

Section "${APP_NAME}（必需）" SecMain
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "bin\MouseDriver.exe"
  File "app.ico"
  File "README.md"
  File "COPYING"
  File "OpenMouse-LICENSE"
  File "bin\MouseDriver-Source-${APP_VERSION}.zip"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  ReadRegStr $0 HKCU "${UNINST_KEY}" "DisplayIcon"
  ${If} $0 == "$INSTDIR\MouseDriver.exe"
    Delete "$DESKTOP\MouseDriver Rust.lnk"
    Delete "$SMPROGRAMS\MouseDriver Rust.lnk"
  ${EndIf}
  CreateDirectory "$SMPROGRAMS\MouseDriver"
  CreateShortCut "$SMPROGRAMS\MouseDriver\MouseDriver.lnk" "$INSTDIR\MouseDriver.exe"
  CreateShortCut "$SMPROGRAMS\MouseDriver\卸载 MouseDriver.lnk" "$INSTDIR\uninstall.exe"
  WriteRegStr   HKCU "${UNINST_KEY}" "DisplayName"     "${APP_NAME}"
  WriteRegStr   HKCU "${UNINST_KEY}" "DisplayVersion"  "${APP_VERSION}"
  WriteRegStr   HKCU "${UNINST_KEY}" "DisplayIcon"     "$INSTDIR\${APP_EXE}"
  WriteRegStr   HKCU "${UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr   HKCU "${UNINST_KEY}" "Publisher"       "${APP_NAME}"
  WriteRegStr   HKCU "${UNINST_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr   HKCU "${UNINST_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoRepair" 1







  WriteRegStr HKCU "Software\Classes\AppUserModelId\${APP_UID}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "Software\Classes\AppUserModelId\${APP_UID}" "IconUri" "$INSTDIR\app.ico"

  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${UNINST_KEY}" "EstimatedSize" "$0"

  ${RefreshShellIcons}
SectionEnd

Section "桌面快捷方式" SecDesktop
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecMain}    "程序文件、源代码、说明文档与卸载程序。"
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} "在桌面上创建启动快捷方式。"
!insertmacro MUI_FUNCTION_DESCRIPTION_END



Section "Uninstall"
  SetShellVarContext current
  ReadRegStr $1 HKCU "${UNINST_KEY}" "InstallLocation"
  ${If} $1 != $INSTDIR
    MessageBox MB_ICONSTOP "安装位置不匹配，已停止卸载。" /SD IDOK
    Abort
  ${EndIf}
  ClearErrors
  Delete "$INSTDIR\MouseDriver.exe"
  ${If} ${Errors}
    MessageBox MB_ICONSTOP "请先退出 MouseDriver，再运行卸载。" /SD IDOK
    Abort
  ${EndIf}
  ReadRegStr $0 HKCU "${RUN_KEY}" "MouseDriver-Rust"
  ${If} $0 == '"$INSTDIR\MouseDriver.exe"'
  ${OrIf} $0 == '"$INSTDIR\MouseDriver.exe" --cpu'
    DeleteRegValue HKCU "${RUN_KEY}" "MouseDriver-Rust"
  ${EndIf}
  Delete "$DESKTOP\MouseDriver.lnk"
  Delete "$SMPROGRAMS\MouseDriver\MouseDriver.lnk"
  Delete "$SMPROGRAMS\MouseDriver\卸载 MouseDriver.lnk"
  RMDir "$SMPROGRAMS\MouseDriver"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\app.ico"
  Delete "$INSTDIR\COPYING"
  Delete "$INSTDIR\OpenMouse-LICENSE"
  Delete "$INSTDIR\MouseDriver-Source-${APP_VERSION}.zip"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINST_KEY}"
  DeleteRegKey HKCU "Software\Classes\AppUserModelId\${APP_UID}"
  ${RefreshShellIcons}
SectionEnd
