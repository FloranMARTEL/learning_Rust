$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$failed = @()
& (Join-Path (Join-Path $root "chapitre-15-smart-pointers") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-15-smart-pointers" }
& (Join-Path (Join-Path $root "chapitre-16-closures-et-iterateurs-avances") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-16-closures-et-iterateurs-avances" }
& (Join-Path (Join-Path $root "chapitre-17-concurrence-std-thread") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-17-concurrence-std-thread" }
& (Join-Path (Join-Path $root "chapitre-18-async-rust-et-tokio") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-18-async-rust-et-tokio" }
& (Join-Path (Join-Path $root "chapitre-19-bas-niveau-et-macros") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-19-bas-niveau-et-macros" }
& (Join-Path (Join-Path $root "chapitre-20-bilan-partie-3") "verify.ps1")
if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += "chapitre-20-bilan-partie-3" }
Write-Host ""
if ($failed.Count -gt 0) { throw "Partie 3 en echec : $($failed -join ', ')" }
Write-Host "PARTIE 3 VALIDEE" -ForegroundColor Green
