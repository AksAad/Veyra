# Run from the repository root with MSVC Rust and Windows SDK available.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    cargo fmt --all --check
    if ($LASTEXITCODE) { throw 'Formatting failed' }
    cargo clippy --workspace --all-targets --locked -- -D warnings
    if ($LASTEXITCODE) { throw 'Clippy failed' }
    cargo test --workspace --locked
    if ($LASTEXITCODE) { throw 'Tests failed' }
    cargo build --release --locked
    if ($LASTEXITCODE) { throw 'Build failed' }

    $version = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).packages |
        Where-Object name -eq 'veyra-shell' | Select-Object -ExpandProperty version
    if (!$version) { throw 'No shell version' }
    $name = "Veyra-$version-preview.1-windows-x64.zip"
    New-Item -ItemType Directory -Path dist -Force | Out-Null
    $files = @('target/release/veyra.exe','LICENSE','assets/OFL.txt','docs/START-HERE.txt',
        'docs/SECURITY.md','docs/WINDOWS_INTEGRATION.md','docs/THREAT_MODEL.md','docs/TESTING.md')
    Compress-Archive -LiteralPath $files -DestinationPath "dist/$name" -Force
    $hash = (Get-FileHash "dist/$name" -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $name" | Set-Content -Encoding ASCII dist/SHA256SUMS.txt
    Get-Content dist/SHA256SUMS.txt
} finally {
    Pop-Location
}
