Option Explicit
Dim fso, shell, startup, linkPath
Set fso = CreateObject("Scripting.FileSystemObject")
Set shell = CreateObject("WScript.Shell")

startup = shell.SpecialFolders("Startup")
linkPath = startup & "\Pases Jardines del Lago.lnk"

If fso.FileExists(linkPath) Then
    fso.DeleteFile linkPath, True
    MsgBox "Inicio automatico desinstalado.", 64, "Pases Jardines del Lago"
Else
    MsgBox "No se encontro el acceso directo de inicio automatico.", 48, "Pases Jardines del Lago"
End If
