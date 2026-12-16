/*
 * MouseDriver installer.
 *
 * THE ONE REQUIREMENT THIS SCRIPT EXISTS TO SATISFY. Whatever directory the user picks on the
 * directory page is treated as a PARENT, and the program files always end up one level deeper in a
 * folder called "MouseDriver". Pick D:\Tools and the app lands in D:\Tools\MouseDriver. Pick a bare
 * drive root and it lands in D:\MouseDriver. That is deliberate: the payload is MouseDriver.exe
 * plus six DLLs, three .pak files, a resources tree and two helper executables, and scattering
 * ~25 items straight into a folder the user pointed at to mean "put it somewhere around here" is
 * how people lose track of an install.
 *
 * The append happens in AppendSubfolder(), called as the directory page's LEAVE handler, and it is
 * idempotent: if the chosen path's last component is already "MouseDriver" it is left alone. That
 * matters for two cases -- clicking Back and then Next (the field now shows the finished path), and
 * reinstalling over an existing copy (InstallDirRegKey hands back the previous InstallLocation,
 * which already ends in \MouseDriver). Without the guard both would produce MouseDriver\MouseDriver.
 *
 * PER-USER, NO UAC. RequestExecutionLevel user matches how the app already works: it keeps its
 * profile in %APPDATA%\MouseDriver and writes its auto-start entry to HKCU, and it writes run.log
 * next to the executable. An install into Program Files would need elevation and would then leave
 * an unwritable directory, so the default is %LOCALAPPDATA%\Programs\MouseDriver and the directory
 * page proves the chosen folder is writable before letting the user continue.
 *
 * THE DEFAULT ALREADY CONTAINS THE APP FOLDER. It used to be the bare parent (%LOCALAPPDATA%
 * \Programs), with AppendSubfolder adding "MouseDriver" on Next -- correct on disk, but the field
 * the user actually reads said "Programs", so the installer appeared to be about to dump the
 * program into a folder called "Programs". The append still happens for any OTHER folder the user
 * picks; putting the name in the default only makes the displayed path match the real one.
 */

Unicode true

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"

!define APP_NAME        "MouseDriver"
!define APP_VERSION     "0.2.5"
!define APP_EXE         "MouseDriver.exe"
!define APP_UID        "MouseDriver.Panel"
!define UNINST_KEY      "Software\Microsoft\Windows\CurrentVersion\Uninstall\MouseDriver"
!define RUN_KEY         "Software\Microsoft\Windows\CurrentVersion\Run"

Name "${APP_NAME}"
Caption "${APP_NAME} ${APP_VERSION} 安装程序"
BrandingText "${APP_NAME} ${APP_VERSION}"

; Written next to this .nsi and copied out afterwards, so the payload tree stays untouched.
OutFile "MouseDriver-Setup-${APP_VERSION}.exe"

; The default is the FULL install path, so the directory page shows the folder the files really go
; into instead of a parent it is about to rename. AppendSubfolder still appends "${APP_NAME}" to any
; other folder the user picks, and its leaf guard leaves this default alone. On reinstall
; InstallDirRegKey wins and already contains the full path, which the guard also leaves alone.
InstallDir "$LOCALAPPDATA\Programs\${APP_NAME}"
InstallDirRegKey HKCU "${UNINST_KEY}" "InstallLocation"

RequestExecutionLevel user

VIProductVersion "0.2.5.0"
VIAddVersionKey "ProductName"     "${APP_NAME}"
VIAddVersionKey "FileDescription" "${APP_NAME} 安装程序"
VIAddVersionKey "FileVersion"     "${APP_VERSION}"
VIAddVersionKey "ProductVersion"  "${APP_VERSION}"
VIAddVersionKey "LegalCopyright"  "AGPL-3.0-or-later"

SetCompressor /SOLID lzma
SetCompressorDictSize 64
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

; ---------------------------------------------------------------------------------------------
; Directory page wording. The page shows the PARENT, so the text has to say so or the user will
; think the files go straight into the folder they just picked.
; ---------------------------------------------------------------------------------------------
!define MUI_DIRECTORYPAGE_TEXT_TOP "下面显示的就是程序文件夹，点“安装”后文件会放在这里。$\r$\n$\r$\n如果改成别的文件夹（例如 D:\Tools），安装程序会在里面新建 ${APP_NAME} 子文件夹，最终装到 D:\Tools\${APP_NAME}。"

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

/* --------------------------------------------------------------------------------------------
 * AppendSubfolder -- turns the picked directory into a parent and appends "MouseDriver".
 *
 * Trailing backslashes are stripped first so that "D:\" and "D:\Tools\" both behave. A bare drive
 * ("D:") is LEFT with its colon, because "$INSTDIR\MouseDriver" then expands to "D:\MouseDriver"
 * rather than the double-separated "D:\\MouseDriver". The leaf is then compared case-insensitively
 * (StrCmp is case-insensitive; StrCmpS would not be) against the app name.
 *
 * Writability is proved here rather than discovered 300MB into the copy: FileOpen for append on a
 * probe file fails on a read-only folder, on a drive that is not ready, and on paths the user
 * cannot create. Abort keeps the user on the directory page with the picker still populated.
 * ------------------------------------------------------------------------------------------ */
Function AppendSubfolder
  ; Strip trailing separators, but never strip a drive root down past "X:".
  ${Do}
    StrCpy $R2 "$INSTDIR" 1 -1
    ${If} $R2 != "\"
      ${ExitDo}
    ${EndIf}
    StrCpy $INSTDIR "$INSTDIR" -1
  ${Loop}

  ; A bare drive root needs no special case: "D:" plus "\MouseDriver" is already "D:\MouseDriver",
  ; and inserting a separator here would produce the doubled "D:\\MouseDriver".
  ${If} $INSTDIR == ""
    MessageBox MB_ICONSTOP "请选择一个安装位置。"
    Abort
  ${EndIf}

  ; ${GetFileName} takes (path, result) in that order. Reversed, it compiles happily and then pops
  ; the "result" into $INSTDIR, replacing the user's chosen path with an unset $R3 -- the folder
  ; becomes empty, the writability probe below fails, and the install aborts with no explanation
  ; beyond errorlevel 2. The order here is the entire point of this call.
  ${GetFileName} "$INSTDIR" $R3
  ${If} $R3 != "${APP_NAME}"
    StrCpy $INSTDIR "$INSTDIR\${APP_NAME}"
  ${EndIf}

  ; Prove the target is writable before the user commits to the install.
  ClearErrors
  CreateDirectory "$INSTDIR"
  FileOpen $R4 "$INSTDIR\.write-test" w
  ${If} ${Errors}
    MessageBox MB_ICONSTOP "无法在以下位置创建程序文件夹：$\r$\n$INSTDIR$\r$\n$\r$\n请选择一个有写入权限的文件夹。"
    Abort
  ${EndIf}
  FileClose $R4
  Delete "$INSTDIR\.write-test"
  ; Leave no empty folder behind if the user backs out at the components page.
  RMDir "$INSTDIR"
FunctionEnd

/* --------------------------------------------------------------------------------------------
 * .onInit -- first makes the picked directory a parent even when nobody is there to pick one, then
 * refuses to start while the old copy is running.
 *
 * THE ${Silent} BRANCH IS NOT COSMETIC. NSIS does not run page callbacks in silent mode, so the
 * custom function attached to the directory page never fires for "/S" and the append would be
 * skipped -- "/S /D=D:\Tools" would scatter the payload straight into D:\Tools, which is exactly
 * the layout this installer exists to prevent. /D has already populated $INSTDIR by the time
 * .onInit runs, so calling the same function here keeps silent and interactive installs identical.
 *
 * The running-copy check uses the app executable as its own lock: Electron holds it open for the
 * life of the process, so an append-mode open fails exactly while it is running.
 * ------------------------------------------------------------------------------------------ */
Function .onInit
  SetShellVarContext current

  ${If} ${Silent}
    Call AppendSubfolder
  ${EndIf}

  ${If} ${FileExists} "$INSTDIR\${APP_EXE}"
    ClearErrors
    FileOpen $0 "$INSTDIR\${APP_EXE}" a
    ${If} ${Errors}
      ; Silent mode has nobody to click the button, so stop instead of stalling the caller's
      ; script on a dialog it cannot dismiss. Exit code 2 tells the script what happened.
      ${If} ${Silent}
        SetErrorLevel 2
        Abort
      ${EndIf}
      MessageBox MB_OKCANCEL|MB_ICONEXCLAMATION \
        "${APP_NAME} 正在运行，安装前需要先关闭它。$\r$\n$\r$\n点“确定”自动关闭并继续，点“取消”退出安装。" \
        IDOK +2
      Abort
      nsExec::Exec 'taskkill /IM ${APP_EXE} /F /T'
      Pop $0
      nsExec::Exec 'taskkill /IM desktop-stream.exe /F'
      Pop $0
      Sleep 600
    ${Else}
      FileClose $0
    ${EndIf}
  ${EndIf}
FunctionEnd

/* --------------------------------------------------------------------------------------------
 * Install
 * ------------------------------------------------------------------------------------------ */
Section "${APP_NAME}（必需）" SecMain
  SectionIn RO

  SetOutPath "$INSTDIR"
  SetOverwrite on

  ; payload\ holds only what is needed at runtime; see _installer\stage.mjs for the whitelist.
  File /r "payload\*.*"
  ; The runtime icon: main.cjs points BrowserWindow's `icon` here, and the AUMID registry entry
  ; above references it. Lives beside the exe so the icon survives profile-less installs.
  File "app.ico"

  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortCut  "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0
  CreateShortCut  "$SMPROGRAMS\${APP_NAME}\卸载 ${APP_NAME}.lnk" "$INSTDIR\uninstall.exe"

  WriteRegStr   HKCU "${UNINST_KEY}" "DisplayName"     "${APP_NAME}"
  WriteRegStr   HKCU "${UNINST_KEY}" "DisplayVersion"  "${APP_VERSION}"
  WriteRegStr   HKCU "${UNINST_KEY}" "DisplayIcon"     "$INSTDIR\${APP_EXE}"
  WriteRegStr   HKCU "${UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr   HKCU "${UNINST_KEY}" "Publisher"       "${APP_NAME}"
  WriteRegStr   HKCU "${UNINST_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr   HKCU "${UNINST_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoRepair" 1

  ; THE APP'S OWN IDENTITY, so Windows shows "MouseDriver" + the mouse icon everywhere.
  ;
  ; The exe is a renamed electron.exe whose PE resources still say Electron (rcedit cannot
  ; rewrite this build). The app claims the AUMID "MouseDriver.Panel" at startup; this registry
  ; entry is what Windows matches that GUID-style id against, and the shortcut below pins itself
  ; to the same id. Together they control the taskbar grouping, the Start-menu tile, alt-tab and
  ; search -- wherever the process identity is displayed.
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
  !insertmacro MUI_DESCRIPTION_TEXT ${SecMain}    "程序文件、运行库与卸载程序。"
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} "在桌面上创建启动快捷方式。"
!insertmacro MUI_FUNCTION_DESCRIPTION_END

/* --------------------------------------------------------------------------------------------
 * Uninstall
 * ------------------------------------------------------------------------------------------ */
Function un.onInit
  SetShellVarContext current
  ReadRegStr $INSTDIR HKCU "${UNINST_KEY}" "InstallLocation"

  ${If} $INSTDIR == ""
    MessageBox MB_ICONSTOP "找不到 ${APP_NAME} 的安装位置，无法卸载。"
    Abort
  ${EndIf}

  ${If} ${FileExists} "$INSTDIR\${APP_EXE}"
    ClearErrors
    FileOpen $0 "$INSTDIR\${APP_EXE}" a
    ${If} ${Errors}
      MessageBox MB_OKCANCEL|MB_ICONEXCLAMATION \
        "${APP_NAME} 正在运行，卸载前需要先关闭它。$\r$\n$\r$\n点“确定”自动关闭并继续，点“取消”退出卸载。" \
        IDOK +2
      Abort
      nsExec::Exec 'taskkill /IM ${APP_EXE} /F /T'
      Pop $0
      nsExec::Exec 'taskkill /IM desktop-stream.exe /F'
      Pop $0
      Sleep 600
    ${Else}
      FileClose $0
    ${EndIf}
  ${EndIf}
FunctionEnd

Section "Uninstall"
  ; Guard the recursive delete: RMDir /r on a wrong $INSTDIR is unrecoverable, so the payload has
  ; to prove it is really our install before anything is removed.
  ${IfNot} ${FileExists} "$INSTDIR\resources\app\main.cjs"
    MessageBox MB_ICONSTOP "“$INSTDIR” 不像是 ${APP_NAME} 的安装目录，已停止卸载。"
    Abort
  ${EndIf}

  Delete "$DESKTOP\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\卸载 ${APP_NAME}.lnk"
  RMDir  "$SMPROGRAMS\${APP_NAME}"

  ; The auto-start entry points at the executable, so it must go or the next login shows an error.
  DeleteRegValue HKCU "${RUN_KEY}" "${APP_NAME}"

  ; These live outside $INSTDIR: the app falls back to the profile dir when the install dir is not
  ; writable, so a stale run.log can exist there.
  Delete "$APPDATA\${APP_NAME}\run.log"

  RMDir /r "$INSTDIR\resources"
  RMDir /r "$INSTDIR\locales"
  RMDir /r "$INSTDIR\src"
  Delete "$INSTDIR\*.exe"
  Delete "$INSTDIR\*.dll"
  Delete "$INSTDIR\*.pak"
  Delete "$INSTDIR\*.dat"
  Delete "$INSTDIR\*.bin"
  Delete "$INSTDIR\*.json"
  Delete "$INSTDIR\*.html"
  Delete "$INSTDIR\*.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\COPYING"
  Delete "$INSTDIR\run.log"
  RMDir "$INSTDIR"

  DeleteRegKey HKCU "${UNINST_KEY}"
  DeleteRegKey HKCU "Software\Classes\AppUserModelId\${APP_UID}"

  ${RefreshShellIcons}
SectionEnd





