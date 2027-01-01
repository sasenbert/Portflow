!include nsDialogs.nsh
!include "${TAURIDIR}\..\src\locales\en\installer.nsh"
!define PORTFLOW_SETTINGS "Software\de.tenkayro.portflow"
Var PortflowAdmin

!macro NSIS_HOOK_PREFINISHPAGE
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW PortflowOptions
!macroend

Function PortflowOptions
  IfRebootFlag done
  ${NSD_CreateCheckbox} 120u 140u 195u 12u "${PORTFLOW_ADMIN_CAPTION}"
  Pop $PortflowAdmin
  SetCtlColors $PortflowAdmin 000000 FFFFFF
  ${NSD_CreateLabel} 130u 154u 184u 24u "${PORTFLOW_ADMIN_HINT}"
  Pop $0
  SetCtlColors $0 555555 FFFFFF
  ClearErrors
  ReadRegDWORD $0 HKCU "${PORTFLOW_SETTINGS}" "RequestAdmin"
  IfErrors 0 +2
    StrCpy $0 1
  ${NSD_SetState} $PortflowAdmin $0
  ${NSD_OnClick} $PortflowAdmin PortflowAdminChanged
  Call PortflowSaveAdmin
  done:
FunctionEnd

Function PortflowAdminChanged
  Pop $0
  Call PortflowSaveAdmin
FunctionEnd

Function PortflowSaveAdmin
  ${NSD_GetState} $PortflowAdmin $0
  WriteRegDWORD HKCU "${PORTFLOW_SETTINGS}" "RequestAdmin" $0
FunctionEnd

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    DeleteRegValue HKCU "${PORTFLOW_SETTINGS}" "RequestAdmin"
    DeleteRegKey /ifempty HKCU "${PORTFLOW_SETTINGS}"
  ${EndIf}
!macroend
