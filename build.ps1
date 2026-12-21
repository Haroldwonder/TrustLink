# TrustLink Build Script for Windows
# Uses Stellar CLI for WASM build and wasm-opt optimization (same as Makefile)
Write-Host "Building TrustLink Smart Contract..." -ForegroundColor Cyan

# Verify Stellar CLI is available
if (-not (Get-Command stellar -ErrorAction SilentlyContinue)) {
    Write-Host "Stellar CLI is required. Install with: cargo install --locked stellar-cli --features opt" -ForegroundColor Yellow
    exit 1
}

# Verify wasm-opt is available
if (-not (Get-Command wasm-opt -ErrorAction SilentlyContinue)) {
    Write-Host "wasm-opt is required. Install with: cargo install --locked wasm-opt" -ForegroundColor Yellow
    exit 1
}

# Build the contract using Stellar CLI (matches 'make build')
Write-Host "`nStep 1: Building contract..." -ForegroundColor Yellow
stellar contract build

if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ Build successful!" -ForegroundColor Green
    
    # Optimize WASM (matches 'make optimize')
    Write-Host "`nStep 2: Optimizing WASM with wasm-opt -Oz..." -ForegroundColor Yellow
    $wasm = "target/wasm32-unknown-unknown/release/trustlink.wasm"
    $wasm_opt = "target/wasm32-unknown-unknown/release/trustlink.optimized.wasm"
    
    if (Test-Path $wasm) {
        wasm-opt -Oz --enable-bulk-memory --strip-debug $wasm -o $wasm_opt
        Write-Host "✓ Optimization complete!" -ForegroundColor Green
    }
    
    # Run tests (matches 'make test')
    Write-Host "`nStep 3: Running tests..." -ForegroundColor Yellow
    cargo test
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✓ All tests passed!" -ForegroundColor Green
    } else {
        Write-Host "✗ Tests failed" -ForegroundColor Red
        exit 1
    }
} else {
    Write-Host "✗ Build failed" -ForegroundColor Red
    exit 1
}

Write-Host "`n✓ TrustLink is ready!" -ForegroundColor Green
