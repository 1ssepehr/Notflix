    Not that much, actually — you have a few options at different effort levels:

    Easy (1–2 hours): Windows batch/PowerShell launcher
    A single .bat file at the repo root that starts both processes and keeps them running:
    start "Notflix Backend" /D "%~dp0backend" python main.py
    timeout /t 2
    start "" http://localhost:5173
    cd /D "%~dp0"
    npm run dev
    Double-click it, both servers start, browser opens. Downside: two terminal windows visible (can be minimized or hidden with pythonw/start /min).

    Medium (half day): System tray app with auto-start
    Use something like Pystray (https://github.com/moses-palmer/pystray) to wrap the backend in a tray icon. Run the Vite dev server in the background. Adds a "Stop Notflix" right-click option. Can
     drop a shortcut into shell:startup to launch on login.

    Best (1–2 days): Proper packaging
    - Frontend: npm run build produces a static dist/ folder. Mount it as StaticFiles in FastAPI alongside /api — then there's only one server (port 8000), no Vite needed at runtime.
    - Backend: Package with PyInstaller (https://pyinstaller.org/) or Nuitka (https://nuitka.net/) into a single .exe, bundling the Python runtime. Ship as Notflix.exe.
    - Result: double-click Notflix.exe, it starts the server, opens http://127.0.0.1:8000 in the default browser. No terminals, no npm, no Python install required.

    The FastAPI-serves-built-frontend approach is the key insight — once Vite's output is static files, the backend can serve them directly:
    app.mount("/", StaticFiles(directory="dist", html=True), name="frontend")
    and you go from two processes to one.

    My recommendation: Do the "build + mount" step first (a couple hours), which eliminates the npm terminal entirely. Then decide if you want a .exe or are fine just running python main.py from
    one terminal.