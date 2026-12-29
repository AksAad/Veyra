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

    Push-Location native
    try {
        cargo fmt --all --check
        if ($LASTEXITCODE) { throw 'Native formatting failed' }
        cargo test --locked --workspace --profile fast --quiet -- --test-threads=1
        if ($LASTEXITCODE) { throw 'Native tests failed' }
        cargo build --locked --release -p smooth-shell -j 2
        if ($LASTEXITCODE) { throw 'Native build failed' }
        $native = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).packages |
            Where-Object name -eq 'smooth-shell' | Select-Object -ExpandProperty version
        if (!$native) { throw 'No native version' }
    } finally {
        Pop-Location
    }
    $version = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).packages |
        Where-Object name -eq 'veyra-shell' | Select-Object -ExpandProperty version
    if (!$version) { throw 'No shell version' }
    if ((rustc -vV) -notcontains 'host: x86_64-pc-windows-msvc' -or $env:CARGO_BUILD_TARGET) {
        throw 'Use native x64 MSVC with the default target'
    }
    New-Item -ItemType Directory -Path dist -Force | Out-Null
    $common = @('LICENSE','docs/SECURITY.md',
        'docs/WINDOWS_INTEGRATION.md','docs/THREAT_MODEL.md','docs/TESTING.md','docs/MODULES.md')
    $packages = [ordered]@{
        "Veyra-Classic-$version-preview.3-windows-x64.zip" = @('target/release/veyra.exe','docs/START-HERE.txt')
        "Veyra-Modules-$version-preview.3-windows-x64.zip" = @('target/release/veyra-modules.exe')
    }
    $nativeName = "Veyra-$native-windows-x64.zip"
    $packages[$nativeName] = @('native/target/release/veyra.exe','native/START-HERE.txt','native/NOTICE.md',
        'native/LICENSE','native/TESTING.md','native/crates/compose/LICENSE-APACHE','native/crates/compose/LICENSE-MIT')
    $sums = foreach ($name in $packages.Keys) {
        $files = $packages[$name]
        if ($name -ne $nativeName) { $files += $common }
        Compress-Archive -LiteralPath $files -DestinationPath "dist/$name" -Force
        $hash = (Get-FileHash "dist/$name" -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $name"
    }
    # Native's update reader verifies the standalone asset against GitHub's SHA-256.
    Copy-Item -LiteralPath 'native/target/release/veyra.exe' -Destination 'dist/veyra.exe' -Force
    $sums += (Get-FileHash 'dist/veyra.exe').Hash.ToLowerInvariant() + '  veyra.exe'
    $sums | Set-Content -Encoding ASCII dist/SHA256SUMS.txt
    Get-Content dist/SHA256SUMS.txt
} finally {
    Pop-Location
}
