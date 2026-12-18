@echo off
setlocal

where link.exe >nul 2>&1
if %ERRORLEVEL% equ 0 (
    if defined LIB goto :run_cargo
)

set "VCVARS="
for %%R in ("%ProgramFiles%" "%ProgramFiles(x86)%") do (
    for %%E in (Community Professional Enterprise BuildTools) do (
        if exist "%%~R\Microsoft Visual Studio\2022\%%E\VC\Auxiliary\Build\vcvars64.bat" (
            set "VCVARS=%%~R\Microsoft Visual Studio\2022\%%E\VC\Auxiliary\Build\vcvars64.bat"
            goto :found_vcvars
        )
    )
)

where link.exe >nul 2>&1
if %ERRORLEVEL% neq 0 (
    echo error: MSVC link.exe not found and no VS 2022 vcvars64.bat detected. >&2
    exit /b 1
)
goto :run_cargo

:found_vcvars
call "%VCVARS%" >nul 2>&1
if %ERRORLEVEL% neq 0 (
    echo error: failed to initialize MSVC environment via "%VCVARS%". >&2
    exit /b %ERRORLEVEL%
)

:run_cargo
cargo %*
exit /b %ERRORLEVEL%
