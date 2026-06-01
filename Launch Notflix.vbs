Option Explicit

' ---------------------------------------------------------------------------
' Launch Notflix — double-click to start the backend and open the browser.
' Requires: Python in PATH (pythonw.exe, same dir as python.exe).
' Before first run: npm run build  (rebuilds whenever you change the frontend).
' For live dev instead: open two terminals —
'   terminal 1:  cd backend && set NOTFLIX_DEV=1 && python main.py
'   terminal 2:  npm run dev
' ---------------------------------------------------------------------------

Dim sh, scriptDir

Set sh = CreateObject("WScript.Shell")
scriptDir = Left(WScript.ScriptFullName, InStrRev(WScript.ScriptFullName, "\"))

' Start the backend with no console window (window style 0 = hidden).
' pythonw is Python's windowless variant; reload is disabled so it stays
' as a single process (no child-process windows can leak through).
sh.CurrentDirectory = scriptDir & "backend"
sh.Run "pythonw main.py", 0, False

' Give uvicorn ~3 s to bind the port before we open the browser.
WScript.Sleep 3000

sh.Run "http://127.0.0.1:8000"

Set sh = Nothing
