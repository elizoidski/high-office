# Builds HIGH OFFICE (Rust edition). Usage:  .\build.ps1            (release build)
#                                          .\build.ps1 -Debug     (faster compile, slower game)
param([switch]$Debug)
$env:Path = "$env:USERPROFILE\.cargo\bin;" + $env:Path
# The GNU Rust toolchain needs MinGW's dlltool + assembler for Windows import libraries.
$mingw = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages" -Directory -ErrorAction SilentlyContinue |
  Where-Object Name -like 'BrechtSanders.WinLibs*' | Select-Object -First 1
if ($mingw) { $env:Path = (Join-Path $mingw.FullName 'mingw64\bin') + ';' + $env:Path }
Set-Location $PSScriptRoot
if ($Debug) { cargo build } else { cargo build --release }
if ($LASTEXITCODE -eq 0 -and -not $Debug) {
  Copy-Item target\release\high_office.exe ..\HighOffice.exe -Force
  Write-Host "Built ..\HighOffice.exe"
}
