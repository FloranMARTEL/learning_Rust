$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$failed = @()
& (Join-Path (Join-Path $root "chapitre-21-http-et-json") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-21-http-et-json" }
& (Join-Path (Join-Path $root "chapitre-22-axum") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-22-axum" }
& (Join-Path (Join-Path $root "chapitre-23-sqlx-et-sqlite") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-23-sqlx-et-sqlite" }
& (Join-Path (Join-Path $root "chapitre-24-architecture-api") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-24-architecture-api" }
& (Join-Path (Join-Path $root "chapitre-25-authentification-securite") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-25-authentification-securite" }
& (Join-Path (Join-Path $root "chapitre-26-tests-e2e-ci-deploiement") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-26-tests-e2e-ci-deploiement" }
& (Join-Path (Join-Path $root "chapitre-27-projet-final-capstone") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-27-projet-final-capstone" }
& (Join-Path (Join-Path $root "chapitre-28-bilan-final") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-28-bilan-final" }
Write-Host ""
if ($failed.Count -gt 0) { throw "Partie 4 en echec : $($failed -join ', ')" }
Write-Host "PARTIE 4 VALIDEE" -ForegroundColor Green
