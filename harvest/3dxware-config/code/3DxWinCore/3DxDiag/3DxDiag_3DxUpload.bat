@echo off
rem Specifically launch the 64bit host. By default, the 32-bit host is launched when double clicking on the file.
rem Pass the -file and -silent args for 3DxUpload.  This writes a specific file (passed in) and does not show any UI
c:\Windows\System32\mshta.exe "%cd%\___3DxDiag.hta" -silent -file %1

