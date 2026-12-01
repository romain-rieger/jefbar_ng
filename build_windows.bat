@echo off
setlocal EnableExtensions

cd /d "%~dp0"

rem ======================= PROPRE A L'APPLICATION =========================
set "APP=JEFBAR_NG"
set "APP_TITRE=JEFBAR NG - hyperstaticite d'un portique (TP GMtc2)"
rem =========================================================================
rem  Meme organisation et memes numeros d'options que build_windows.bat d'Instab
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

rem  Chemin court (8.3), sans espaces : les outils MinGW (dlltool, as) gerent
rem  mal les espaces, or le dossier s'appelle "TP GM".
for %%I in ("%~dp0.") do set "BASE=%%~sfI\"
rem  Repertoire courant en chemin court aussi : cargo en deduit les chemins des
rem  crates (CARGO_MANIFEST_DIR), transmis notamment a windres (icone).
cd /d "%BASE%"
set "RUSTUP_HOME=%BASE%outils\rustup"
set "CARGO_HOME=%BASE%outils\cargo"
set "CARGO_TARGET_DIR=%BASE%build"
set "CARGO=%CARGO_HOME%\bin\cargo.exe"
rem  MinGW-w64 portable (WinLibs, MSVCRT) : dlltool + as (exiges par les crates
rem  windows-*), windres (icone de l'exe). La chaine Rust GNU "minimal" ne
rem  fournit pas l'assembleur as.exe.
rem
rem  MinGW doit etre PHYSIQUEMENT dans un chemin sans espace : gcc retrouve son
rem  vrai chemin (meme via 8.3, subst ou jonction) et passe a ld le chemin de
rem  default-manifest.o sans guillemets -> "ld.exe: cannot find C:/.../TP".
rem  Si ce dossier contient un espace, MinGW est donc installe (ou deplace) dans
rem  %LOCALAPPDATA%\JEFBAR_NG, a defaut %PUBLIC%\JEFBAR_NG ou C:\JEFBAR_NG.
set "HERE=%~dp0"
set "MINGW_PARENT=%HERE%outils"
if "%HERE: =%"=="%HERE%" goto mingw_choisi
set "MINGW_PARENT=%LOCALAPPDATA%\JEFBAR_NG"
if "%MINGW_PARENT: =%"=="%MINGW_PARENT%" goto mingw_choisi
set "MINGW_PARENT=%PUBLIC%\JEFBAR_NG"
if "%MINGW_PARENT: =%"=="%MINGW_PARENT%" goto mingw_choisi
set "MINGW_PARENT=%SystemDrive%\JEFBAR_NG"
:mingw_choisi
set "MINGW=%MINGW_PARENT%\mingw64\bin"
set "MINGW_URL=https://github.com/brechtsanders/winlibs_mingw/releases/download/15.3.0posix-14.0.0-msvcrt-r1/winlibs-x86_64-posix-seh-gcc-15.3.0-mingw-w64msvcrt-14.0.0-r1.zip"
set "PATH=%CARGO_HOME%\bin;%MINGW%;%PATH%"
title %APP% - outils

rem  Migration : MinGW deja telecharge dans outils\mingw64 (chemin avec espace)
rem  -> deplace vers le nouvel emplacement (meme disque : instantane).
if exist "%MINGW%\as.exe" goto mingw_en_place
if not exist "%BASE%outils\mingw64\bin\as.exe" goto mingw_en_place
if /i "%MINGW_PARENT%"=="%HERE%outils" goto mingw_en_place
echo Deplacement de MinGW vers %MINGW_PARENT% (chemin sans espace)...
if not exist "%MINGW_PARENT%" mkdir "%MINGW_PARENT%"
move "%BASE%outils\mingw64" "%MINGW_PARENT%\" >nul
if not exist "%MINGW%\as.exe" robocopy "%BASE%outils\mingw64" "%MINGW_PARENT%\mingw64" /E /MOVE /NFL /NDL /NJH /NJS >nul
:mingw_en_place

rem  Mode non interactif : "build_windows.bat compiler" (ou "tests") compile
rem  directement puis quitte (utilise par compiler_journal.bat).
if /i "%~1"=="compiler" set "AUTO=compiler"
if /i "%~1"=="tests" set "AUTO=tests"
if not exist "%CARGO%" goto installer
if not exist "%MINGW%\as.exe" goto installer_mingw
goto apres_install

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

:installer_mingw
echo.
echo [MinGW] Telechargement de MinGW-w64 portable (~250 Mo, quelques minutes)...
if not exist "%MINGW_PARENT%" mkdir "%MINGW_PARENT%"
powershell -NoProfile -ExecutionPolicy Bypass -Command "$ProgressPreference='SilentlyContinue'; [Net.ServicePointManager]::SecurityProtocol='Tls12'; Invoke-WebRequest -UseBasicParsing '%MINGW_URL%' -OutFile '%MINGW_PARENT%\mingw.zip'"
if not exist "%MINGW_PARENT%\mingw.zip" goto echec_install
echo [MinGW] Decompression dans %MINGW_PARENT%\mingw64...
tar -xf "%MINGW_PARENT%\mingw.zip" -C "%MINGW_PARENT%"
del "%MINGW_PARENT%\mingw.zip"
if not exist "%MINGW%\as.exe" goto echec_install
if not exist "%MINGW%\dlltool.exe" goto echec_install
echo.
echo Installation terminee.

:apres_install
if defined AUTO goto %AUTO%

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
goto retour

rem ---- Compilation ------------------------------------------------------------
:compiler
echo.
rem  Purge unique de build\debug (compilations avec debuginfo=2, plusieurs Go)
rem  depuis le passage a debug = false dans Cargo.toml.
if exist "%CARGO_TARGET_DIR%\.purge_debug_v2" goto purge_faite
echo Nettoyage de build\debug (anciennes compilations volumineuses)...
if exist "%CARGO_TARGET_DIR%\debug" rmdir /s /q "%CARGO_TARGET_DIR%\debug"
if exist "%CARGO_TARGET_DIR%\tmp" rmdir /s /q "%CARGO_TARGET_DIR%\tmp"
if not exist "%CARGO_TARGET_DIR%" mkdir "%CARGO_TARGET_DIR%"
echo ok> "%CARGO_TARGET_DIR%\.purge_debug_v2"
:purge_faite
echo Tests automatiques avant compilation (calcul : jefbar-core)...
rem  Seul le noyau de calcul est teste ici : tester l'interface obligerait a
rem  compiler une seconde fois toute la pile graphique en mode dev (disque).
"%CARGO%" test -p jefbar-core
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
goto retour

rem  Retour au menu, ou sortie en mode non interactif.
:retour
if defined AUTO exit /b %errorlevel%
goto menu

rem ---- Erreurs ----------------------------------------------------------------
:echec_tests
echo.
echo ECHEC des tests automatiques : compilation annulee.
goto retour

:echec_compil
echo.
echo ERREUR de compilation. Causes frequentes : l'antivirus supprime l'exe
echo des sa creation (exclure ce dossier de l'antivirus), ou pas d'acces a
echo internet au premier lancement (telechargement des bibliotheques).
goto retour

:echec_install
echo.
echo ERREUR : installation de Rust impossible. Verifier la connexion internet ;
echo derriere le proxy de l'ecole, definir HTTPS_PROXY avant de relancer.
if not defined AUTO pause
exit /b 1

:fin
endlocal
exit /b 0
