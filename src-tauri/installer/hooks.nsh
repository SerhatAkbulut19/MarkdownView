; MD Viewer kurulum ekleri. Tauri'nin NSIS şablonu bu makroları kurulumun ilgili adımında çağırır.
; SHCTX: tüm kullanıcılar için kurulumda HKLM, tek kullanıcı kurulumunda HKCU.

!define DOCUMENT_CLASS "MDViewer.Document"
!define CAPABILITIES_KEY "Software\MD Viewer\Capabilities"

; Uzantıyı "Birlikte aç" listesine ve Windows'un Varsayılan uygulamalar sayfasına ekler
!macro REGISTER_EXTENSION EXTENSION
  WriteRegStr SHCTX "Software\Classes\${EXTENSION}\OpenWithProgids" "${DOCUMENT_CLASS}" ""
  WriteRegStr SHCTX "${CAPABILITIES_KEY}\FileAssociations" "${EXTENSION}" "${DOCUMENT_CLASS}"
!macroend

; Uzantının varsayılanı yapar; önceki değeri kaldırmada geri koymak için saklar
!macro SET_DEFAULT_CLASS EXTENSION
  ReadRegStr $0 SHCTX "Software\Classes\${EXTENSION}" ""
  ${If} $0 != "${DOCUMENT_CLASS}"
    WriteRegStr SHCTX "Software\Classes\${EXTENSION}" "MDViewer.Previous" "$0"
    WriteRegStr SHCTX "Software\Classes\${EXTENSION}" "" "${DOCUMENT_CLASS}"
  ${EndIf}
!macroend

!macro UNREGISTER_EXTENSION EXTENSION
  DeleteRegValue SHCTX "Software\Classes\${EXTENSION}\OpenWithProgids" "${DOCUMENT_CLASS}"
  ReadRegStr $0 SHCTX "Software\Classes\${EXTENSION}" ""
  ${If} $0 == "${DOCUMENT_CLASS}"
    ReadRegStr $1 SHCTX "Software\Classes\${EXTENSION}" "MDViewer.Previous"
    ${If} $1 == ""
      DeleteRegValue SHCTX "Software\Classes\${EXTENSION}" ""
    ${Else}
      WriteRegStr SHCTX "Software\Classes\${EXTENSION}" "" "$1"
    ${EndIf}
  ${EndIf}
  DeleteRegValue SHCTX "Software\Classes\${EXTENSION}" "MDViewer.Previous"
  DeleteRegKey /ifempty SHCTX "Software\Classes\${EXTENSION}\OpenWithProgids"
  DeleteRegKey /ifempty SHCTX "Software\Classes\${EXTENSION}"
!macroend

; Explorer'daki dosya simgelerini yeniler (SHCNE_ASSOCCHANGED)
!macro REFRESH_FILE_ICONS
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; Program Files yazmaya kapalıdır. Yalnız Settings klasörüne Users grubu (S-1-5-32-545) yazabilir;
  ; exe'nin bulunduğu klasör korumalı kalır.
  CreateDirectory "$INSTDIR\Settings"
  nsExec::Exec '"$SYSDIR\icacls.exe" "$INSTDIR\Settings" /grant *S-1-5-32-545:(OI)(CI)M'
  Pop $0

  ; Dosya türü: ad, simge ve açma komutu
  WriteRegStr SHCTX "Software\Classes\${DOCUMENT_CLASS}" "" "Markdown Belgesi"
  WriteRegStr SHCTX "Software\Classes\${DOCUMENT_CLASS}\DefaultIcon" "" "$INSTDIR\document.ico"
  WriteRegStr SHCTX "Software\Classes\${DOCUMENT_CLASS}\shell\open\command" "" '"$INSTDIR\${MAINBINARYNAME}.exe" "%1"'

  ; Windows Ayarlar > Varsayılan uygulamalar kaydı
  WriteRegStr SHCTX "${CAPABILITIES_KEY}" "ApplicationName" "${PRODUCTNAME}"
  WriteRegStr SHCTX "${CAPABILITIES_KEY}" "ApplicationDescription" "Markdown görüntüleyici"
  WriteRegStr SHCTX "${CAPABILITIES_KEY}" "ApplicationIcon" "$INSTDIR\${MAINBINARYNAME}.exe,0"
  WriteRegStr SHCTX "Software\RegisteredApplications" "${PRODUCTNAME}" "${CAPABILITIES_KEY}"
  !insertmacro REGISTER_EXTENSION ".md"
  !insertmacro REGISTER_EXTENSION ".markdown"

  ; Windows, varsayılanı kullanıcı adına değiştirmeye izin vermez; son seçim Ayarlar sayfasında yapılır
  ${If} $UpdateMode <> 1
    MessageBox MB_YESNO|MB_ICONQUESTION "MD Viewer, .md dosyalarının varsayılan görüntüleyicisi olsun mu?$\r$\n$\r$\nEvet derseniz Windows'un Varsayılan uygulamalar sayfası açılır. Orada .md için MD Viewer'ı seçin." /SD IDNO IDNO skip_default
      !insertmacro SET_DEFAULT_CLASS ".md"
      !insertmacro SET_DEFAULT_CLASS ".markdown"
      ExecShell "open" "ms-settings:defaultapps?registeredAppMachine=MD%20Viewer"
    skip_default:
  ${EndIf}
  !insertmacro REFRESH_FILE_ICONS
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    !insertmacro UNREGISTER_EXTENSION ".md"
    !insertmacro UNREGISTER_EXTENSION ".markdown"
    DeleteRegKey SHCTX "Software\Classes\${DOCUMENT_CLASS}"
    DeleteRegKey SHCTX "Software\MD Viewer"
    DeleteRegValue SHCTX "Software\RegisteredApplications" "${PRODUCTNAME}"
    ; Ayarlar yalnız "uygulama verilerini sil" işaretlenirse silinir
    ${If} $DeleteAppDataCheckboxState = 1
      Delete "$INSTDIR\Settings\settings.json"
    ${EndIf}
    RMDir "$INSTDIR\Settings"
    RMDir "$INSTDIR"
    !insertmacro REFRESH_FILE_ICONS
  ${EndIf}
!macroend
