Option Explicit
' Lanza el servicio de pases sin ventana visible y espera a que /api/health responda.
Dim fso, shell, root, exePath, logDir, cmd, waited
Set fso = CreateObject("Scripting.FileSystemObject")
Set shell = CreateObject("WScript.Shell")

root = fso.GetParentFolderName(fso.GetParentFolderName(WScript.ScriptFullName))
exePath = root & "\backend\target\release\pases-server.exe"
logDir = root & "\logs"

If Not fso.FolderExists(logDir) Then fso.CreateFolder(logDir)

If ServiceIsUp() Then
    WScript.Quit 0
End If

If Not fso.FileExists(exePath) Then
    MsgBox "No se encontro el ejecutable:" & vbCrLf & exePath & vbCrLf & vbCrLf & _
           "Ejecute scripts\build.bat antes de iniciar el servicio.", 16, "Pases Jardines del Lago"
    WScript.Quit 1
End If

shell.CurrentDirectory = root
cmd = "cmd /c """ & root & "\scripts\run-server.bat"""
shell.Run cmd, 0, False

For waited = 1 To 45
    WScript.Sleep 1000
    If ServiceIsUp() Then WScript.Quit 0
Next

Dim logFile
logFile = logDir & "\service.log"
If fso.FileExists(logFile) Then
    Dim stream
    Set stream = fso.OpenTextFile(logFile, 8, True)
    stream.WriteLine "[" & Now & "] ERROR: el servicio no respondio en 45 segundos."
    stream.Close
End If

MsgBox "El servicio no respondio en 45 segundos." & vbCrLf & _
       "Revise logs\service.log y el puerto 8090.", 48, "Pases Jardines del Lago"
WScript.Quit 2

Function ServiceIsUp()
    On Error Resume Next
    Dim http
    Set http = CreateObject("MSXML2.ServerXMLHTTP.6.0")
    If Err.Number <> 0 Then
        Err.Clear
        Set http = CreateObject("MSXML2.XMLHTTP")
    End If
    If Err.Number <> 0 Then
        ServiceIsUp = False
        Err.Clear
        Exit Function
    End If
    http.setTimeouts 2000, 2000, 2000, 2000
    http.Open "GET", "http://127.0.0.1:8090/api/health", False
    http.Send
    ServiceIsUp = (Err.Number = 0 And http.Status = 200)
    Err.Clear
    On Error GoTo 0
End Function
