@echo off
rem Double-click to open the todo window.
cd /d "%~dp0"
call bundle check >nul 2>&1 || call bundle install || (pause & exit /b 1)
start "" rubyw bin\todo-gui
