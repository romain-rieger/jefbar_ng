@echo off
setlocal EnableExtensions
cd /d "%~dp0"

rem ======================= PROPRE A L'APPLICATION =========================
set "APP=JEFBAR_NG"
set "APP_TITRE=JEFBAR NG - hyperstaticite d'un portique (TP GMtc2)"
rem =========================================================================
rem  Meme organisation et memes numeros d'options que construire_windows.bat d'Instab
rem  et d'Extensometrie, pour une application Rust (pas de Python ici).
rem
rem  Double-clic, sur un PC Windows CONNECTE A INTERNET :
rem   - 1er lancement : installe Rust DANS CE DOSSIER (sous-dossiers
rem     outils\rustup et outils\cargo), rien ailleurs sur le PC, sans droits
rem     administrateur ni Visual Studio (chaine GNU autonome) ;
rem   - ensuite : menu (lancer, compiler l'exe, tests).
rem  L'exe produit dans dist\ est autonome : il se copie seul sur les postes,
rem  sans Rust ni internet.
rem =========================================================================

set "BASE=%~dp0"
set "RUSTUP_HOME=%BASE%outils\rustup"
set "CARGO_HOME=%BASE%outils\cargo"
set "CARGO_TARGET_DIR=%BASE%build"
set "CARGO=%CARGO_HOME%\bin\cargo.exe"
set "PATH=%CARGO_HOME%\bin;%PATH%"
title %APP% - outils

if not exist "%CARGO%" goto installer
goto menu

rem ---- Installation de Rust (dans ce dossier) ------------------------------
:installer
echo.
echo Installation de Rust dans ce dossier (outils\), quelques minutes...
if not exist "%BASE%outils" mkdir "%BASE%outils"
echo [1/2] Telechargement de rustup-init.exe...
powershell -NoProfile -ExecutionPolicy Bypass -Command "Invoke-WebRequest -UseBasicParsing 'https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe' -OutFile '%BASE%outils\rustup-init.exe'"
if not exist "%BASE%outils\rustup-init.exe" goto echec_install
echo [2/2] Installation de la chaine Rust stable (GNU, sans Visual Studio)...
"%BASE%outils\rustup-init.exe" -y --no-modify-path --profile minimal --default-host x86_64-pc-windows-gnu --default-toolchain stable
if errorlevel 1 goto echec_install
if not exist "%CARGO%" goto echec_install
echo.
echo Installation terminee.

rem ---- Menu -----------------------------------------------------------------
rem  Numeros identiques a Instab : 1 lancer, 3 compiler, 5 tests, 7 reinstaller.
:menu
echo.
echo ==============================================================
echo  %APP_TITRE%
echo ==============================================================
echo   1 - Lancer l'application sans produire l'exe (version enseignant)
echo   3 - Compiler l'exe  -  dist\%APP%.exe
echo   5 - Lancer les tests automatiques
echo   7 - Reinstaller Rust
echo   Q - Quitter
echo.
choice /c 1357Q /n /m "Choix : "
if errorlevel 5 goto fin
if errorlevel 4 goto installer
if errorlevel 3 goto tests
if errorlevel 2 goto compiler
if errorlevel 1 goto lancer
goto menu

:lancer
echo Compilation (la premiere fois : plusieurs minutes, internet requis)...
"%CARGO%" run --release -p jefbar-gui
goto menu

:tests
"%CARGO%" test --workspace
goto menu

rem ---- Compilation ------------------------------------------------------------
:compiler
echo.
echo Tests automatiques avant compilation...
"%CARGO%" test --workspace
if errorlevel 1 goto echec_tests
if exist "%BASE%dist\%APP%.exe" del "%BASE%dist\%APP%.exe"
echo.
echo Compilation de l'exe (mode release)...
"%CARGO%" build --release -p jefbar-gui
if errorlevel 1 goto echec_compil
if not exist "%CARGO_TARGET_DIR%\release\%APP%.exe" goto echec_compil
if not exist "%BASE%dist" mkdir "%BASE%dist"
copy /Y "%CARGO_TARGET_DIR%\release\%APP%.exe" "%BASE%dist\" >nul
if not exist "%BASE%dist\%APP%.exe" goto echec_compil
echo.
echo ==============================================================
echo  OK : %BASE%dist\%APP%.exe
echo  Exe autonome, a copier seul sur les postes de TP.
echo ==============================================================
goto menu

rem ---- Erreurs ----------------------------------------------------------------
:echec_tests
echo.
echo ECHEC des tests automatiques : compilation annulee.
goto menu

:echec_compil
echo.
echo ERREUR de compilation. Causes frequentes : l'antivirus supprime l'exe
echo des sa creation (exclure ce dossier de l'antivirus), ou pas d'acces a
echo internet au premier lancement (telechargement des bibliotheques).
goto menu

:echec_install
echo.
echo ERREUR : installation de Rust impossible. Verifier la connexion internet ;
echo derriere le proxy de l'ecole, definir HTTPS_PROXY avant de relancer.
pause
exit /b 1

:fin
endlocal
exit /b 0
