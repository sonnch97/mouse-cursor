; Bộ cài mouse-cursor (NSIS 3). Dựng bằng dong-goi.sh, hoặc:
;   makensis -DBAN=1.5.0 -DEXE=duong/dan/mouse-cursor.exe -DRA=duong/dan/mouse-cursor-cai-dat.exe cai-dat.nsi
;
; - Cài cho riêng người dùng đang đăng nhập, không cần quyền quản trị.
; - /S: cài im lặng. /S /CAPNHAT: app tự gọi khi cập nhật; cài xong thì mở lại app.
; - Mã thoát khác 0 là không cài được; bản cũ vẫn còn nguyên.
; - Trước bản 1.5 app tên là Mèo Mun (MeoMun.exe). Các chỗ ghi "tên cũ" dọn bản đó và giữ lại tuỳ chọn.
Unicode true
ManifestDPIAware true
ManifestSupportedOS Win10
RequestExecutionLevel user
SetFont "Segoe UI" 9
SetCompressor /SOLID lzma

!include MUI2.nsh
!include FileFunc.nsh
!include LogicLib.nsh
!include WinVer.nsh
!include x64.nsh

!define TEN "mouse-cursor"
!define MA "mouse-cursor"
!define LOP_CUA_SO "mouse-cursor.DieuKhien"   ; CLASS_CTRL trong src/win/mod.rs
!define MA_CU "MeoMun"                      ; tên cũ
!define KHOA_GO "Software\Microsoft\Windows\CurrentVersion\Uninstall\${MA}"
!define KHOA_CHAY "Software\Microsoft\Windows\CurrentVersion\Run"

Name "${TEN}"
Caption "Cài ${TEN} ${BAN}"
OutFile "${RA}"
InstallDir "$LOCALAPPDATA\Programs\${MA}"
BrandingText "${TEN} ${BAN}"
ShowInstDetails nevershow
ShowUninstDetails nevershow
VIProductVersion "${BAN}.0"
VIFileVersion "${BAN}.0"
VIAddVersionKey ProductName "${TEN}"
VIAddVersionKey FileDescription "Bộ cài ${TEN}"
VIAddVersionKey FileVersion "${BAN}"
VIAddVersionKey ProductVersion "${BAN}"
VIAddVersionKey LegalCopyright ""

!define MUI_ICON "..\assets\icon.ico"
!define MUI_UNICON "..\assets\icon.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "anh.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "anh.bmp"
!define MUI_ABORTWARNING

!define MUI_WELCOMEPAGE_TITLE "Cài ${TEN} ${BAN}"
!define MUI_WELCOMEPAGE_TEXT "Con trỏ chuột thành một chấm đen nhỏ, có mèo đen, hồ ly trắng, quả cam hoặc phù thủy nhỏ chạy theo.$\r$\n$\r$\nApp cài cho riêng bạn, không cần quyền quản trị. Nếu ${TEN} đang chạy, bộ cài sẽ tắt giúp.$\r$\n$\r$\nBấm Cài đặt để bắt đầu."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TITLE "Đã cài xong ${TEN}"
!define MUI_FINISHPAGE_TEXT "Mở menu ở biểu tượng cạnh đồng hồ để đổi nhân vật, chỉnh cỡ hoặc thoát. Ctrl+Alt+M để bật tắt nhanh."
!define MUI_FINISHPAGE_RUN "$INSTDIR\mouse-cursor.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Mở ${TEN} ngay"
; Ô thứ hai của trang cuối vốn dành cho README, ở đây dùng để bật chạy cùng Windows
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Mở cùng Windows"
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION BatChayCungWindows
!define MUI_PAGE_CUSTOMFUNCTION_SHOW HienTrangCuoi
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE XongTrangCuoi
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
; NN là bản sao tệp ngôn ngữ của NSIS với dấu tiếng Việt dạng dựng sẵn (bản gốc dùng dấu rời), xem dong-goi.sh
!ifdef NN
  !insertmacro MUI_LANGUAGEEX "${NN}" "Vietnamese"
!else
  !insertmacro MUI_LANGUAGE "Vietnamese"
!endif

Var CapNhat   ; 1 nếu được app gọi để cập nhật

; Tắt app đang chạy theo đường bình thường (WM_CLOSE) để nó tự trả lại con trỏ. $R9 = 1 nếu đã tắt.
!macro TatApp un
Function ${un}TatApp
  StrCpy $R9 0
  StrCpy $R6 0
  ${For} $R8 1 60            ; tối đa khoảng 12 giây
    FindWindow $R7 "${LOP_CUA_SO}"
    ${If} $R7 == 0
      FindWindow $R7 "${MA_CU}.DieuKhien"   ; tên cũ
    ${EndIf}
    ${If} $R7 == 0
      StrCpy $R9 1
      ${Break}
    ${EndIf}
    ${If} $R7 != $R6         ; mỗi cửa sổ chỉ nhắn một lần
      StrCpy $R6 $R7
      System::Call 'user32::PostMessageW(p R7, i 0x10, p 0, p 0)'
    ${EndIf}
    Sleep 200
  ${Next}
FunctionEnd
!macroend
!insertmacro TatApp ""
!insertmacro TatApp "un."

; Thay mouse-cursor.exe bằng mouse-cursor.moi. Tiến trình canh có thể giữ tệp thêm một chút nên thử vài lần.
; Đổi tên chứ không ghi đè, để lúc nào cũng có một bản chạy được. $R9 = 1 nếu xong.
Function ThayTep
  StrCpy $R9 0
  ${For} $R8 1 40            ; tối đa khoảng 10 giây
    Delete "$INSTDIR\mouse-cursor.cu"
    ClearErrors
    ${If} ${FileExists} "$INSTDIR\mouse-cursor.exe"
      Rename "$INSTDIR\mouse-cursor.exe" "$INSTDIR\mouse-cursor.cu"
    ${EndIf}
    ${IfNot} ${Errors}
      Rename "$INSTDIR\mouse-cursor.moi" "$INSTDIR\mouse-cursor.exe"
      ${IfNot} ${Errors}
        StrCpy $R9 1
        ${Break}
      ${EndIf}
      Rename "$INSTDIR\mouse-cursor.cu" "$INSTDIR\mouse-cursor.exe"
    ${EndIf}
    Sleep 250
  ${Next}
FunctionEnd

; Dọn bản tên cũ, sau khi bản mới đã nằm đúng chỗ. Không đụng tới bản zip vì không biết nó ở đâu.
Function DonBanTenCu
  ${IfNot} ${FileExists} "$APPDATA\${MA}\caidat.txt"
    CreateDirectory "$APPDATA\${MA}"
    Rename "$APPDATA\${MA_CU}\caidat.txt" "$APPDATA\${MA}\caidat.txt"
    RMDir "$APPDATA\${MA}"   ; chỉ xoá khi trống, tức là không có tuỳ chọn cũ
  ${EndIf}
  Delete "$APPDATA\${MA_CU}\caidat.txt"
  RMDir "$APPDATA\${MA_CU}"

  ReadRegStr $0 HKCU "${KHOA_CHAY}" "${MA_CU}"
  ${If} $0 != ""
    Call BatChayCungWindows
    DeleteRegValue HKCU "${KHOA_CHAY}" "${MA_CU}"
  ${EndIf}

  StrCpy $R5 "$LOCALAPPDATA\Programs\${MA_CU}"
  ${For} $R8 1 40
    ClearErrors
    Delete "$R5\MeoMun.exe"
    ${IfNot} ${Errors}
      ${Break}
    ${EndIf}
    Sleep 250
  ${Next}
  Delete "$R5\MeoMun.moi"
  Delete "$R5\MeoMun.cu"
  Delete "$R5\Go-cai-dat.exe"
  RMDir "$R5"
  Delete "$SMPROGRAMS\Mèo Mun\Mèo Mun.lnk"
  Delete "$SMPROGRAMS\Mèo Mun\Khôi phục con trỏ chuột.lnk"
  RMDir "$SMPROGRAMS\Mèo Mun"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${MA_CU}"
  ; Nếu chính bản cũ tự tải tệp này về thì nó đang chạy, chưa xoá được; lần cập nhật sau sẽ xoá
  Delete "$LOCALAPPDATA\${MA_CU}\cap-nhat\MeoMun-Cai-dat.exe"
  RMDir "$LOCALAPPDATA\${MA_CU}\cap-nhat"
  RMDir "$LOCALAPPDATA\${MA_CU}"
  ClearErrors
FunctionEnd

Function BatChayCungWindows
  WriteRegStr HKCU "${KHOA_CHAY}" "${MA}" '"$INSTDIR\mouse-cursor.exe"'
FunctionEnd

; Đang bật sẵn "Mở cùng Windows" thì tích sẵn ô đó; bỏ tích là tắt
Function HienTrangCuoi
  ReadRegStr $0 HKCU "${KHOA_CHAY}" "${MA}"
  ${If} $0 != ""
    SendMessage $mui.FinishPage.ShowReadme ${BM_SETCHECK} ${BST_CHECKED} 0
  ${EndIf}
FunctionEnd
Function XongTrangCuoi
  ${NSD_GetState} $mui.FinishPage.ShowReadme $0
  ${If} $0 <> ${BST_CHECKED}
    DeleteRegValue HKCU "${KHOA_CHAY}" "${MA}"
  ${EndIf}
FunctionEnd

Function .onInit
  ${IfNot} ${RunningX64}
  ${OrIfNot} ${AtLeastWin10}
    MessageBox MB_ICONSTOP "${TEN} cần Windows 10 hoặc 11 bản 64-bit." /SD IDOK
    SetErrorLevel 2
    Quit
  ${EndIf}
  ; Hai bộ cài cùng lúc thì bản sau thoát
  System::Call 'kernel32::CreateMutexW(p 0, i 0, w "Local\mouse-cursor.BoCai") p .r1 ?e'
  Pop $0
  ${If} $0 = 183
    SetErrorLevel 3
    Quit
  ${EndIf}
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/CAPNHAT" $R1
  ${IfNot} ${Errors}
    StrCpy $CapNhat 1
  ${EndIf}
FunctionEnd

!macro Hong LY_DO
  Delete "$INSTDIR\mouse-cursor.moi"
  ${If} $CapNhat == 1
    ${If} ${FileExists} "$INSTDIR\mouse-cursor.exe"   ; mở lại bản đang có
      Exec '"$INSTDIR\mouse-cursor.exe"'
    ${Else}
      Exec '"$LOCALAPPDATA\Programs\${MA_CU}\MeoMun.exe"'
    ${EndIf}
  ${EndIf}
  MessageBox MB_ICONSTOP "${LY_DO}" /SD IDOK
  SetErrorLevel 4
  Quit
!macroend

Section "${TEN}"
  Call TatApp
  ${If} $R9 != 1
    MessageBox MB_ICONSTOP "Không tắt được ${TEN} đang chạy. Bạn thoát app từ biểu tượng cạnh đồng hồ rồi cài lại nhé." /SD IDOK
    SetErrorLevel 4
    Quit
  ${EndIf}

  SetOutPath "$INSTDIR"
  ClearErrors
  File "/oname=mouse-cursor.moi" "${EXE}"
  ${If} ${Errors}
    !insertmacro Hong "Không ghi được tệp vào $INSTDIR."
  ${EndIf}
  Call ThayTep
  ${If} $R9 != 1
    !insertmacro Hong "Không thay được mouse-cursor.exe trong $INSTDIR."
  ${EndIf}
  Delete "$INSTDIR\mouse-cursor.cu"
  WriteUninstaller "$INSTDIR\Go-cai-dat.exe"

  CreateDirectory "$SMPROGRAMS\${TEN}"
  CreateShortcut "$SMPROGRAMS\${TEN}\${TEN}.lnk" "$INSTDIR\mouse-cursor.exe"
  CreateShortcut "$SMPROGRAMS\${TEN}\Khôi phục con trỏ chuột.lnk" "$INSTDIR\mouse-cursor.exe" "--khoi-phuc"

  WriteRegStr HKCU "${KHOA_GO}" "DisplayName" "${TEN}"
  WriteRegStr HKCU "${KHOA_GO}" "DisplayVersion" "${BAN}"
  WriteRegStr HKCU "${KHOA_GO}" "DisplayIcon" "$INSTDIR\mouse-cursor.exe"
  WriteRegStr HKCU "${KHOA_GO}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KHOA_GO}" "UninstallString" '"$INSTDIR\Go-cai-dat.exe"'
  WriteRegStr HKCU "${KHOA_GO}" "QuietUninstallString" '"$INSTDIR\Go-cai-dat.exe" /S'
  WriteRegDWORD HKCU "${KHOA_GO}" "NoModify" 1
  WriteRegDWORD HKCU "${KHOA_GO}" "NoRepair" 1
!ifdef KHO
  WriteRegStr HKCU "${KHOA_GO}" "Publisher" "${NHA_PHAT_HANH}"
  WriteRegStr HKCU "${KHOA_GO}" "URLInfoAbout" "https://github.com/${KHO}"
!endif
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${KHOA_GO}" "EstimatedSize" $0

  Call DonBanTenCu

  ; "Mở cùng Windows" đang trỏ tới bản chép tay thì chuyển sang bản vừa cài
  ReadRegStr $0 HKCU "${KHOA_CHAY}" "${MA}"
  ${If} $0 != ""
    Call BatChayCungWindows
  ${EndIf}

  ${If} $CapNhat == 1
    Exec '"$INSTDIR\mouse-cursor.exe" --vua-cap-nhat'
  ${EndIf}
SectionEnd

Section "Uninstall"
  Call un.TatApp
  ExecWait '"$INSTDIR\mouse-cursor.exe" --khoi-phuc'
  ${For} $R8 1 40
    ClearErrors
    Delete "$INSTDIR\mouse-cursor.exe"
    ${IfNot} ${Errors}
      ${Break}
    ${EndIf}
    Sleep 250
  ${Next}
  Delete "$INSTDIR\mouse-cursor.moi"
  Delete "$INSTDIR\mouse-cursor.cu"
  Delete "$INSTDIR\Go-cai-dat.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${TEN}\${TEN}.lnk"
  Delete "$SMPROGRAMS\${TEN}\Khôi phục con trỏ chuột.lnk"
  RMDir "$SMPROGRAMS\${TEN}"
  DeleteRegValue HKCU "${KHOA_CHAY}" "${MA}"
  DeleteRegKey HKCU "${KHOA_GO}"
  ; Tuỳ chọn đã lưu và bộ cài tải về khi cập nhật
  Delete "$APPDATA\${MA}\caidat.txt"
  RMDir "$APPDATA\${MA}"
  Delete "$LOCALAPPDATA\${MA}\cap-nhat\mouse-cursor-cai-dat.exe"
  RMDir "$LOCALAPPDATA\${MA}\cap-nhat"
  RMDir "$LOCALAPPDATA\${MA}"
SectionEnd
