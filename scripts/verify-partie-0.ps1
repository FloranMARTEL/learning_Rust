$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$failed = @()
& (Join-Path (Join-Path $root "chapitre-01-installation-et-outillage") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-01-installation-et-outillage" }
& (Join-Path (Join-Path $root "chapitre-02-variables-et-types") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-02-variables-et-types" }
& (Join-Path (Join-Path $root "chapitre-03-bilan-partie-0") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-03-bilan-partie-0" }
Write-Host ""
if ($failed.Count -gt 0) { throw "Partie 0 en echec : $($failed -join ', ')" }
Write-Host "PARTIE 0 VALIDEE" -ForegroundColor Green
