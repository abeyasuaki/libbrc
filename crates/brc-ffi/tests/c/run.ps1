# Builds brc.dll, compiles test_brc.c with MSVC and runs it.
#
# Usage: run.ps1 [path to a .brc file]
# With a file, the test program also prints a summary of it.

param([string]$Sample)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '../../../..')).Path
$release = Join-Path $root 'target/release'
$out = Join-Path $root 'target/c-test'

cargo build --release -p brc-ffi --manifest-path (Join-Path $root 'Cargo.toml')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# Set up the MSVC environment of the newest Visual Studio with C++ tools.
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
$vs = & $vswhere -latest -products * `
    -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $vs) { throw 'Visual Studio with the C++ build tools was not found' }
# VsDevCmd looks for vswhere on the PATH.
$env:PATH = "$(Split-Path $vswhere);$env:PATH"
Import-Module (Join-Path $vs 'Common7/Tools/Microsoft.VisualStudio.DevShell.dll')
Enter-VsDevShell -VsInstallPath $vs -SkipAutomaticLocation `
    -DevCmdArguments '-arch=x64 -host_arch=x64 -no_logo' | Out-Null

New-Item -ItemType Directory -Force $out | Out-Null
Push-Location $out
try {
    cl /nologo /std:c11 /W4 /WX `
        /I (Join-Path $root 'crates/brc-ffi/include') `
        (Join-Path $PSScriptRoot 'test_brc.c') (Join-Path $release 'brc.dll.lib') `
        /Fetest_brc.exe
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Copy-Item (Join-Path $release 'brc.dll') . -Force

    if ($Sample) { ./test_brc.exe $Sample } else { ./test_brc.exe }
    exit $LASTEXITCODE
}
finally {
    Pop-Location
}
