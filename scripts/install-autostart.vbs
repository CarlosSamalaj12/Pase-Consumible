Option Explicit
' Instala un acceso directo en la carpeta de Inicio de Windows.
Dim fso, shell, root, startup, linkPath, shortcut
Set fso = CreateObject("Scripting.FileSystemObject")
Set shell = CreateObject("WScript.Shell")

root = fso.GetParentFolderName(fso.GetParentFolderName(WScript.ScriptFullName))
startup = shell.SpecialFolders("Startup")
linkPath = startup & "\Pases Jardines del Lago.lnk"

Set shortcut = shell.CreateShortcut(linkPath)
shortcut.TargetPath = "wscript.exe"
shortcut.Arguments = Chr(34) & root & "\scripts\start-service.vbs" & Chr(34)
shortcut.WorkingDirectory = root
shortcut.WindowStyle = 7
shortcut.Description = "Servicio de pases Jardines del Lago"
shortcut.Save

MsgBox "Inicio automatico instalado." & vbCrLf & vbCrLf & linkPath, 64, "Pases Jardines del Lago"
