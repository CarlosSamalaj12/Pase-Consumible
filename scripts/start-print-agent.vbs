Option Explicit
' Lanza el Agente Puente de impresion sin ventana visible (para usar con VPS).
Dim fso, shell, root, exePath, cfgPath, cmd
Set fso = CreateObject("Scripting.FileSystemObject")
Set shell = CreateObject("WScript.Shell")

root = fso.GetParentFolderName(fso.GetParentFolderName(WScript.ScriptFullName))
exePath = root & "\backend\target\release\pases-print-agent.exe"
cfgPath = root & "\data\print-agent.json"

If Not fso.FileExists(exePath) Then
    MsgBox "No se encontro pases-print-agent.exe." & vbCrLf & "Ejecute scripts\build.bat primero.", 16, "Agente Puente · Pase Consumible"
    WScript.Quit 1
End If

If Not fso.FileExists(cfgPath) Then
    MsgBox "Falta el archivo data\print-agent.json." & vbCrLf & vbCrLf & _
           "Copie la configuracion desde Configuracion -> Impresion -> Agentes Puente y guardela en data\print-agent.json.", 48, "Agente Puente · Pase Consumible"
    WScript.Quit 1
End If

shell.CurrentDirectory = root
cmd = "cmd /c """ & root & "\scripts\run-print-agent.bat"""
shell.Run cmd, 0, False
