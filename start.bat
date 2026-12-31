@echo off
title Orbo
cd /d "%~dp0"
where py >nul 2>nul
if errorlevel 1 (
  echo Orbo needs Python. Install it from https://www.python.org/downloads/ and run this again.
  pause
  exit /b 1
)
py -3 -c "import sys; sys.exit(sys.version_info < (3, 11))"
if errorlevel 1 (
  echo Orbo needs Python 3.11 or newer. Install it from https://www.python.org/downloads/ and run this again.
  pause
  exit /b 1
)
if not exist ".venv\ready" (
  echo Setting up Orbo. This only happens once.
  py -3 -m venv .venv || goto fail
  ".venv\Scripts\python" -m pip install --quiet --disable-pip-version-check -r requirements.txt || goto fail
  echo ok> ".venv\ready"
)
".venv\Scripts\python" -m orbo %*
if errorlevel 1 pause
exit /b
:fail
echo.
echo Setup did not finish. The message above says why.
pause
exit /b 1
