; NekuLoader installer for Windows x64, for the current user only.
;
; File layout and registry keys are the ones the 3.2 alphas used (they came from
; Tauri's own installer), so this version installs over them. The shortcut
; macro is adapted from Tauri's template (MIT or Apache-2.0).
; Build it with installer/build.mjs.

Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma
RequestExecutionLevel user

!include MUI2.nsh
!include LogicLib.nsh
!include FileFunc.nsh
!include WinVer.nsh
!include x64.nsh
!include "Win\COM.nsh"
!include "Win\Propkey.nsh"

!define PRODUCT "NekuLoader"
!define BUNDLE_ID "art.deviver.nekuloader"
!define EXE "nekuloader-desktop.exe"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT}"
!define PUBLISHER_KEY "Software\deviver"
!define PRODUCT_KEY "${PUBLISHER_KEY}\${PRODUCT}"
!define HOMEPAGE "https://github.com/deviverr/NekuLoader"
!define WEBVIEW "Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

Name "${PRODUCT}"
BrandingText "${PRODUCT} ${VERSION}"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\${PRODUCT}"
InstallDirRegKey HKCU "${PRODUCT_KEY}" ""
ShowInstDetails nevershow
ShowUninstDetails nevershow

VIProductVersion "${FILE_VERSION}"
VIAddVersionKey "ProductName" "${PRODUCT}"
VIAddVersionKey "FileDescription" "${PRODUCT} installer"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "See LICENSE.txt"

!define MUI_ICON "${NATIVE}\icons\icon.ico"
!define MUI_UNICON "${NATIVE}\icons\icon.ico"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${ROOT}\LICENSE.txt"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
; The "show readme" box serves as the desktop shortcut box.
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_TEXT "$(DesktopShortcut)"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION CreateDesktopShortcut
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; Windows' own language decides; the first one is the fallback.
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"
!insertmacro MUI_LANGUAGE "Ukrainian"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "German"

!macro Text name en ru uk es fr de
  LangString ${name} ${LANG_ENGLISH} "${en}"
  LangString ${name} ${LANG_RUSSIAN} "${ru}"
  LangString ${name} ${LANG_UKRAINIAN} "${uk}"
  LangString ${name} ${LANG_SPANISH} "${es}"
  LangString ${name} ${LANG_FRENCH} "${fr}"
  LangString ${name} ${LANG_GERMAN} "${de}"
!macroend
!insertmacro Text DesktopShortcut "Create a desktop shortcut" "Создать ярлык на рабочем столе" "Створити ярлик на робочому столі" "Crear un acceso directo en el escritorio" "Créer un raccourci sur le bureau" "Desktop-Verknüpfung erstellen"
!insertmacro Text AppRunning "NekuLoader is running. Close it, then press Retry." "NekuLoader сейчас работает. Закройте его и нажмите «Повтор»." "NekuLoader зараз працює. Закрийте його й натисніть «Повторити»." "NekuLoader está abierto. Ciérralo y pulsa Reintentar." "NekuLoader est ouvert. Fermez-le, puis appuyez sur Réessayer." "NekuLoader läuft noch. Schließe es und klicke auf Wiederholen."
!insertmacro Text OldWindows "NekuLoader needs 64-bit Windows 10 or newer." "Для NekuLoader нужна 64-разрядная Windows 10 или новее." "Для NekuLoader потрібна 64-розрядна Windows 10 або новіша." "NekuLoader necesita Windows 10 de 64 bits o posterior." "NekuLoader nécessite Windows 10 64 bits ou plus récent." "NekuLoader braucht Windows 10 (64 Bit) oder neuer."
!insertmacro Text NoWebView "NekuLoader also needs Microsoft Edge WebView2, which is missing on this computer. Open Microsoft's download page?" "Для работы NekuLoader нужен ещё Microsoft Edge WebView2, а на этом компьютере его нет. Открыть страницу загрузки Microsoft?" "Для роботи NekuLoader потрібен ще Microsoft Edge WebView2, а на цьому комп’ютері його немає. Відкрити сторінку завантаження Microsoft?" "NekuLoader también necesita Microsoft Edge WebView2, que falta en este equipo. ¿Abrir la página de descarga de Microsoft?" "NekuLoader a aussi besoin de Microsoft Edge WebView2, absent de cet ordinateur. Ouvrir la page de téléchargement de Microsoft ?" "NekuLoader braucht außerdem Microsoft Edge WebView2, das auf diesem Computer fehlt. Downloadseite von Microsoft öffnen?"
!insertmacro Text RemoveData "Also delete NekuLoader's settings, history and downloaded helper programs? Your music stays in any case." "Удалить также настройки, историю и скачанные вспомогательные программы NekuLoader? Музыка останется в любом случае." "Видалити також налаштування, історію та завантажені допоміжні програми NekuLoader? Музика залишиться в будь-якому разі." "¿Eliminar también los ajustes, el historial y los programas auxiliares de NekuLoader? Tu música se conserva en todo caso." "Supprimer aussi les réglages, l’historique et les programmes auxiliaires de NekuLoader ? Votre musique est conservée dans tous les cas." "Auch Einstellungen, Verlauf und heruntergeladene Hilfsprogramme von NekuLoader löschen? Deine Musik bleibt in jedem Fall."

; Ties a shortcut to the app, so that notifications show its name and icon.
!macro SetAppId shortcut
  !insertmacro ComHlpr_CreateInProcInstance ${CLSID_ShellLink} ${IID_IShellLink} r0 ""
  ${If} $0 P<> 0
    ${IUnknown::QueryInterface} $0 '("${IID_IPersistFile}",.r1)'
    ${If} $1 P<> 0
      ${IPersistFile::Load} $1 '("${shortcut}", ${STGM_READWRITE})'
      ${IUnknown::QueryInterface} $0 '("${IID_IPropertyStore}",.r2)'
      ${If} $2 P<> 0
        System::Call 'Oleaut32::SysAllocString(w "${BUNDLE_ID}") i.r3'
        System::Call '*${SYSSTRUCT_PROPERTYKEY}(${PKEY_AppUserModel_ID})p.r4'
        System::Call '*${SYSSTRUCT_PROPVARIANT}(${VT_BSTR},,&i4 $3)p.r5'
        ${IPropertyStore::SetValue} $2 '($4,$5)'
        System::Call 'Oleaut32::SysFreeString($3)'
        System::Free $4
        System::Free $5
        ${IPropertyStore::Commit} $2 ""
        ${IUnknown::Release} $2 ""
        ${IPersistFile::Save} $1 '("${shortcut}",1)'
      ${EndIf}
      ${IUnknown::Release} $1 ""
    ${EndIf}
    ${IUnknown::Release} $0 ""
  ${EndIf}
!macroend

; Windows does not let a running program be opened for writing.
!macro WaitUntilClosed
  ${DoWhile} ${FileExists} "$INSTDIR\${EXE}"
    ClearErrors
    FileOpen $0 "$INSTDIR\${EXE}" a
    ${IfNot} ${Errors}
      FileClose $0
      ${Break}
    ${EndIf}
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(AppRunning)" /SD IDCANCEL IDRETRY +3
    SetErrorLevel 2
    Quit
  ${Loop}
!macroend

Function .onInit
  ${IfNot} ${RunningX64}
  ${OrIfNot} ${AtLeastWin10}
    MessageBox MB_OK|MB_ICONSTOP "$(OldWindows)" /SD IDOK
    SetErrorLevel 1
    Quit
  ${EndIf}
FunctionEnd

Function CreateDesktopShortcut
  CreateShortcut "$DESKTOP\${PRODUCT}.lnk" "$INSTDIR\${EXE}"
  !insertmacro SetAppId "$DESKTOP\${PRODUCT}.lnk"
FunctionEnd

Section
  SetShellVarContext current
  ; Never mix with other files: a folder that is already there and is not ours
  ; gets a folder of its own inside.
  ${GetFileName} "$INSTDIR" $0
  ${If} $0 != "${PRODUCT}"
  ${AndIf} ${FileExists} "$INSTDIR\*.*"
  ${AndIfNot} ${FileExists} "$INSTDIR\${EXE}"
    StrCpy $INSTDIR "$INSTDIR\${PRODUCT}"
  ${EndIf}
  !insertmacro WaitUntilClosed
  SetOutPath "$INSTDIR"
  File "/oname=${EXE}" "${EXECUTABLE}"
  File "${ROOT}\LICENSE.txt"
  File "${ROOT}\THIRD_PARTY_NOTICES.md"
  File "${NATIVE}\resources\third-party-notices.zip"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  WriteRegStr HKCU "${PRODUCT_KEY}" "" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "MainBinaryName" "${EXE}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${PRODUCT}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" '"$INSTDIR\${EXE}"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "deviver"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" '"$INSTDIR"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "URLInfoAbout" "${HOMEPAGE}"
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  SectionGetSize 0 $0
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $0

  CreateShortcut "$SMPROGRAMS\${PRODUCT}.lnk" "$INSTDIR\${EXE}"
  !insertmacro SetAppId "$SMPROGRAMS\${PRODUCT}.lnk"

  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\${WEBVIEW}" "pv"
  ${If} $0 == ""
    ReadRegStr $0 HKCU "Software\${WEBVIEW}" "pv"
  ${EndIf}
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    MessageBox MB_YESNO|MB_ICONEXCLAMATION "$(NoWebView)" /SD IDNO IDNO +2
    ExecShell "open" "https://developer.microsoft.com/microsoft-edge/webview2/#download"
  ${EndIf}
SectionEnd

; Only files this installer wrote are removed, never a whole folder: people may
; have picked one that holds other things.
Section Uninstall
  SetShellVarContext current
  !insertmacro WaitUntilClosed
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\THIRD_PARTY_NOTICES.md"
  Delete "$INSTDIR\third-party-notices.zip"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${PRODUCT}.lnk"
  Delete "$DESKTOP\${PRODUCT}.lnk"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "${PRODUCT_KEY}"
  DeleteRegKey /ifempty HKCU "${PUBLISHER_KEY}"

  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "$(RemoveData)" /SD IDNO IDNO done
  RMDir /r "$APPDATA\${BUNDLE_ID}"
  RMDir /r "$LOCALAPPDATA\${BUNDLE_ID}"
  done:
SectionEnd
