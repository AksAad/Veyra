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
    cargo build --workspace --release --locked
    if ($LASTEXITCODE) { throw 'Build failed' }

    $version = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).packages |
        Where-Object name -eq 'veyra-shell' | Select-Object -ExpandProperty version
    if (!$version) { throw 'No shell version' }
    if ((rustc -vV) -notcontains 'host: x86_64-pc-windows-msvc' -or $env:CARGO_BUILD_TARGET) {
        throw 'Use native x64 MSVC with the default target'
    }
    New-Item -ItemType Directory -Path dist -Force | Out-Null
    $common = @('LICENSE','assets/JetBrainsMono-OFL.txt','docs/SECURITY.md',
        'docs/WINDOWS_INTEGRATION.md','docs/THREAT_MODEL.md','docs/TESTING.md','docs/MODULES.md')
    $packages = [ordered]@{
        "Veyra-$version-preview.2-windows-x64.zip" = @('target/release/veyra.exe','docs/START-HERE.txt')
        "Veyra-Modules-$version-preview.2-windows-x64.zip" = @('target/release/veyra-modules.exe')
    }
    $sums = foreach ($name in $packages.Keys) {
        $files = $packages[$name] + $common
        Compress-Archive -LiteralPath $files -DestinationPath "dist/$name" -Force
        $hash = (Get-FileHash "dist/$name" -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $name"
    }
    $sums | Set-Content -Encoding ASCII dist/SHA256SUMS.txt
    Get-Content dist/SHA256SUMS.txt
} finally {
    Pop-Location
}
