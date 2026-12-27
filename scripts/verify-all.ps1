$ErrorActionPreference = "Stop"
Set-Location -LiteralPath $PSScriptRoot
$root = Split-Path -Parent $PSScriptRoot
$chapters = Get-ChildItem -LiteralPath $root -Directory -Filter "chapitre-*"
$failed = @()
foreach ($c in $chapters) {
    Write-Host ""
    Write-Host "################ $($c.Name) ################" -ForegroundColor Yellow
    & (Join-Path $c.FullName "verify.ps1")
    if ($LASTEXITCODE -ne 0 -or -not $?) { $failed += $c.Name }
}
Write-Host ""
if ($failed.Count -gt 0) {
    throw "Chapitres en echec : $($failed -join ', ')"
}
Write-Host "TOUS LES CHAPITRES SONT VALIDES ($($chapters.Count)/$($chapters.Count))" -ForegroundColor Green
