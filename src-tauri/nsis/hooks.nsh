!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "PulseIsland" '"$INSTDIR\pulse-island.exe"'
  WriteRegBin HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "PulseIsland" 020000000000000000000000
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "PulseIsland"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "PulseIsland"
  ; Restore taskbar accent state and trigger DWM redraw on uninstall.
  ; Inspired by Win32 SetWindowCompositionAttribute (WCA_ACCENT_POLICY = 19, ACCENT_DISABLED = 0).
  System::Alloc 16
  Pop $R0
  System::Call "*$R0(i 0, i 0, i 0, i 0)"
  System::Alloc 24
  Pop $R1
  System::Call "*$R1(i 19, p $R0, i 16)"

  System::Call 'user32::FindWindowW(w "Shell_TrayWnd", p 0) p .R2'
  ${If} $R2 != 0
    System::Call 'user32::SetWindowCompositionAttribute(p $R2, p $R1) i'
    System::Call 'user32::PostMessageW(p $R2, i 0x031E, p 0, p 0) i'
  ${EndIf}

  StrCpy $R3 0
  ${Do}
    System::Call 'user32::FindWindowExW(p 0, p $R3, w "Shell_SecondaryTrayWnd", p 0) p .R3'
    ${If} $R3 == 0
      ${ExitDo}
    ${EndIf}
    System::Call 'user32::SetWindowCompositionAttribute(p $R3, p $R1) i'
    System::Call 'user32::PostMessageW(p $R3, i 0x031E, p 0, p 0) i'
  ${Loop}

  System::Free $R1
  System::Free $R0
!macroend
