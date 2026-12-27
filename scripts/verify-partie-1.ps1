$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$failed = @()
& (Join-Path (Join-Path $root "chapitre-04-controle-de-flux-et-fonctions") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-04-controle-de-flux-et-fonctions" }
& (Join-Path (Join-Path $root "chapitre-05-ownership-et-borrowing") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-05-ownership-et-borrowing" }
& (Join-Path (Join-Path $root "chapitre-06-lifetimes") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-06-lifetimes" }
& (Join-Path (Join-Path $root "chapitre-07-structs-enums-pattern-matching") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-07-structs-enums-pattern-matching" }
& (Join-Path (Join-Path $root "chapitre-08-collections-et-iterateurs") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-08-collections-et-iterateurs" }
& (Join-Path (Join-Path $root "chapitre-09-bilan-partie-1") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-09-bilan-partie-1" }
Write-Host ""
if ($failed.Count -gt 0) { throw "Partie 1 en echec : $($failed -join ', ')" }
Write-Host "PARTIE 1 VALIDEE" -ForegroundColor Green
