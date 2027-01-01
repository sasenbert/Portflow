!include nsDialogs.nsh
!define PORTFLOW_SETTINGS "Software\de.tenkayro.portflow"
!define PORTFLOW_DATA "Portflow Data"
Var PortflowAdmin
Var PortflowDataDir

!macro NSIS_HOOK_PREFINISHPAGE
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW PortflowOptions
!macroend

Function PortflowOptions
  IfRebootFlag done
  ${NSD_CreateCheckbox} 120u 140u 195u 12u "$(portflowAdminCaption)"
  Pop $PortflowAdmin
  SetCtlColors $PortflowAdmin 000000 FFFFFF
  ${NSD_CreateLabel} 130u 154u 184u 24u "$(portflowAdminHint)"
  Pop $0
  SetCtlColors $0 555555 FFFFFF
  ClearErrors
  StrCpy $PortflowDataDir "$INSTDIR\${PORTFLOW_DATA}"
  CreateDirectory "$PortflowDataDir"
  ${If} ${Errors}
    StrCpy $PortflowDataDir "$LOCALAPPDATA\de.tenkayro.portflow\${PORTFLOW_DATA}"
    CreateDirectory "$PortflowDataDir"
  ${EndIf}
  ClearErrors
  FileOpen $1 "$PortflowDataDir\admin-start.txt" r
  ${IfNot} ${Errors}
    FileRead $1 $0 1
    FileClose $1
  ${Else}
    ClearErrors
    ReadRegDWORD $0 HKCU "${PORTFLOW_SETTINGS}" "RequestAdmin"
    IfErrors 0 +2
      StrCpy $0 1
  ${EndIf}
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
  ClearErrors
  FileOpen $1 "$PortflowDataDir\admin-start.txt" w
  ${IfNot} ${Errors}
    FileWrite $1 "$0"
    FileClose $1
  ${EndIf}
FunctionEnd

!macro NSIS_HOOK_PREUNINSTALL
  ; Tauri's confirmation checkbox stores the checked state as "delete".
  ; Only invert the interactive choice. /DELETEAPPDATA retains its CLI meaning.
  ${If} $UpdateMode <> 1
  ${AndIf} $PassiveMode <> 1
    IfSilent portflow_keep_choice_done
    ${If} $DeleteAppDataCheckboxState = 1
      StrCpy $DeleteAppDataCheckboxState 0
    ${Else}
      StrCpy $DeleteAppDataCheckboxState 1
    ${EndIf}
    portflow_keep_choice_done:
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    DeleteRegValue HKCU "${PORTFLOW_SETTINGS}" "RequestAdmin"
    DeleteRegKey /ifempty HKCU "${PORTFLOW_SETTINGS}"
    RMDir /r "$INSTDIR\${PORTFLOW_DATA}"
    RMDir "$INSTDIR"
  ${EndIf}
!macroend
