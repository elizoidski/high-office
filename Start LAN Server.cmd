@echo off
title HIGH OFFICE - LAN server
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0lan\lan-server.ps1" -Port 8777 -Open
pause
