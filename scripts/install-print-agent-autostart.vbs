Option Explicit
Dim fso, shell, root, startup, linkPath, shortcut
Set fso = CreateObject("Scripting.FileSystemObject")
Set shell = CreateObject("WScript.Shell")

root = fso.GetParentFolderName(fso.GetParentFolderName(WScript.ScriptFullName))
startup = shell.SpecialFolders("Startup")
linkPath = startup & "\Agente Puente Pase Consumible.lnk"

Set shortcut = shell.CreateShortcut(linkPath)
shortcut.TargetPath = "wscript.exe"
shortcut.Arguments = Chr(34) & root & "\scripts\start-print-agent.vbs" & Chr(34)
shortcut.WorkingDirectory = root
shortcut.WindowStyle = 7
shortcut.Description = "Agente Puente de Impresion - Pase Consumible Jardines del Lago"
shortcut.Save

MsgBox "Inicio automatico del Agente Puente instalado." & vbCrLf & vbCrLf & linkPath, 64, "Agente Puente · Pase Consumible"
