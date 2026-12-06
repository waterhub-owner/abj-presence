param(
    [string]$Remote = ''
)

$ErrorActionPreference = 'Stop'

if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    throw 'Git is not installed. Install it from https://git-scm.com/download/win or with: winget install --id Git.Git'
}

$root = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
Push-Location $root
try {
    if (-not (Test-Path '.git')) {
        Write-Host '==> Initializing repository on branch main' -ForegroundColor Cyan
        git init -b main
    }

    Write-Host '==> Staging files (build output is ignored by .gitignore)' -ForegroundColor Cyan
    git add .

    $staged = git diff --cached --name-only
    if (-not $staged) {
        Write-Host 'Nothing new to commit.' -ForegroundColor Yellow
    } else {
        $large = @()
        foreach ($file in $staged) {
            if (Test-Path -LiteralPath $file) {
                $size = (Get-Item -LiteralPath $file).Length
                if ($size -gt 5MB) { $large += ('{0} ({1:N1} MB)' -f $file, ($size / 1MB)) }
            }
        }
        if ($large.Count -gt 0) {
            throw ("Refusing to commit files larger than 5 MB:`n" + ($large -join "`n") + "`nCheck .gitignore before continuing.")
        }

        Write-Host '==> Creating the first commit' -ForegroundColor Cyan
        git commit -m 'Initial commit: ABJ - Game Identity Engine and Discord Rich Presence'
    }

    if ($Remote) {
        $existing = git remote
        if ($existing -contains 'origin') { git remote remove origin }
        git remote add origin $Remote
        Write-Host ''
        Write-Host "Remote configured: $Remote" -ForegroundColor Green
        Write-Host 'Publish with: git push -u origin main' -ForegroundColor Green
    } else {
        Write-Host ''
        Write-Host 'Next steps:' -ForegroundColor Green
        Write-Host '  1. Create an empty public repository on github.com (without README or license).'
        Write-Host '  2. Run: git remote add origin https://github.com/<USER>/<REPO>.git'
        Write-Host '  3. Run: git push -u origin main'
        Write-Host '  4. Create a GitHub Release and upload release\ABJ-Setup-1.0.0.exe and the portable ZIP.'
    }
} finally {
    Pop-Location
}
