$ErrorActionPreference = "Stop"
$chapter = Split-Path -Leaf $PSScriptRoot
$root = Split-Path -Parent $PSScriptRoot
$env:CARGO_TARGET_DIR = Join-Path $root "_target"
Set-Location -LiteralPath $PSScriptRoot

Write-Host "== $chapter : cargo fmt --check ==" -ForegroundColor Cyan
& cargo fmt --check
if ($LASTEXITCODE -ne 0) { throw "cargo fmt --check a echoue : lance 'cargo fmt'" }

Write-Host "== $chapter : cargo clippy ==" -ForegroundColor Cyan
& cargo clippy --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw "cargo clippy a echoue" }

Write-Host "== $chapter : cargo test ==" -ForegroundColor Cyan
& cargo test
if ($LASTEXITCODE -ne 0) { throw "cargo test a echoue (exercice incomplet ?)" }

$hidden = @(Get-ChildItem -LiteralPath "checks\hidden" -Filter "*.rs" -ErrorAction SilentlyContinue)
if ($hidden.Count -gt 0) {
    $copied = @()
    try {
        foreach ($f in $hidden) {
            $dest = Join-Path "tests" "_hidden_$($f.Name)"
            Copy-Item -LiteralPath $f.FullName -Destination $dest -Force
            $copied += $dest
        }
        Write-Host "== $chapter : tests caches ==" -ForegroundColor Cyan
        & cargo test --tests
        if ($LASTEXITCODE -ne 0) { throw "Tests caches echoues" }
    }
    finally {
        foreach ($dest in $copied) {
            if (Test-Path -LiteralPath $dest) { Remove-Item -LiteralPath $dest -Force }
        }
    }
}

Write-Host "OK : $chapter valide" -ForegroundColor Green
