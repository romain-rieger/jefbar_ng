@echo off
rem  Compile l'exe sans menu et ecrit tout dans journal_compilation.txt.
cd /d "%~dp0"
echo Compilation en cours, journal : journal_compilation.txt
call "%~dp0build_windows.bat" compiler > "%~dp0journal_compilation.txt" 2>&1
echo. >> "%~dp0journal_compilation.txt"
echo ===== FIN (code %errorlevel%) ===== >> "%~dp0journal_compilation.txt"
