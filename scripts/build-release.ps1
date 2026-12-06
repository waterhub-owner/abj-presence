param(
    [switch]$SkipTests
)

$ErrorActionPreference = 'Stop'
$root = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))

function Assert-Command {
    param([string]$Name)
    if (-not (Get-Command $Name -ErrorAction SilentlyContinue)) {
        throw "Required command '$Name' was not found in PATH."
    }
}

function Assert-ExitCode {
    param([string]$Step, [int]$Code)
    if ($Code -ne 0) {
        throw "$Step failed with exit code $Code"
    }
}

Push-Location $root
try {
    Assert-Command node
    Assert-Command npm
    Assert-Command cargo

    Write-Host '==> TypeScript / Svelte check' -ForegroundColor Cyan
    npm run check
    Assert-ExitCode 'svelte-check' $LASTEXITCODE

    Write-Host '==> Vite production build' -ForegroundColor Cyan
    npm run build
    Assert-ExitCode 'vite build' $LASTEXITCODE

    Push-Location (Join-Path $root 'src-tauri')
    try {
        if (-not $SkipTests) {
            Write-Host '==> Rust tests' -ForegroundColor Cyan
            cargo test
            Assert-ExitCode 'cargo test' $LASTEXITCODE
        }
        Write-Host '==> Rust release build' -ForegroundColor Cyan
        cargo build --release --features custom-protocol
        Assert-ExitCode 'cargo build' $LASTEXITCODE
    } finally {
        Pop-Location
    }

    $executable = Join-Path $root 'src-tauri\target\release\ABJ.exe'
    if (-not (Test-Path $executable)) {
        throw "Release executable was not generated at $executable"
    }

    Write-Host '==> Native installer' -ForegroundColor Cyan
    Push-Location (Join-Path $root 'installer')
    try {
        cargo build --release
        Assert-ExitCode 'installer build' $LASTEXITCODE
    } finally {
        Pop-Location
    }

    $release = Join-Path $root 'release'
    New-Item -ItemType Directory -Force -Path $release | Out-Null
    $installer = Join-Path $release 'ABJ-Setup-1.0.0.exe'
    Copy-Item (Join-Path $root 'installer\target\release\ABJ-Setup.exe') $installer -Force

    $portable = Join-Path $release 'ABJ-1.0.0-portable.zip'
    if (Test-Path $portable) { Remove-Item $portable -Force }
    Compress-Archive -Path $executable -DestinationPath $portable -Force

    Write-Host ''
    Write-Host "Executable: $executable" -ForegroundColor Green
    Write-Host "Installer:  $installer" -ForegroundColor Green
    Write-Host "Portable:   $portable" -ForegroundColor Green
} finally {
    Pop-Location
}
