$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$failed = @()
& (Join-Path (Join-Path $root "chapitre-10-traits-et-generiques") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-10-traits-et-generiques" }
& (Join-Path (Join-Path $root "chapitre-11-gestion-des-erreurs") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-11-gestion-des-erreurs" }
& (Join-Path (Join-Path $root "chapitre-12-modules-crates-workspaces") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-12-modules-crates-workspaces" }
& (Join-Path (Join-Path $root "chapitre-13-tests-formatage-clippy") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-13-tests-formatage-clippy" }
& (Join-Path (Join-Path $root "chapitre-14-bilan-partie-2") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-14-bilan-partie-2" }
Write-Host ""
if ($failed.Count -gt 0) { throw "Partie 2 en echec : $($failed -join ', ')" }
Write-Host "PARTIE 2 VALIDEE" -ForegroundColor Green
