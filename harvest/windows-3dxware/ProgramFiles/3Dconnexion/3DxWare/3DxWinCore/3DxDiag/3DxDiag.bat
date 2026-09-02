@echo off
rem Specifically launch the 64bit host. By default, the 32-bit host is launched when double clicking on the file.
rem Pass first arg for optional UI control
c:\Windows\System32\mshta.exe "%cd%\___3DxDiag.hta" %1

