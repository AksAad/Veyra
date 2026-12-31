# Test the actual handover binary with isolated files. No network or desktop takeover.
$ErrorActionPreference='Stop'
$exe=(Resolve-Path 'target/release/veyra.exe').Path
$baseline=(Get-FileHash $exe).Hash
$version=(Select-String -Path "$PSScriptRoot/Cargo.toml" -Pattern '^version\s*=\s*"([0-9.]+)"').Matches.Groups[1].Value
if(!$version){throw 'Missing workspace version'}
foreach($broken in @($false,$true)){
    $dir=(New-Item -ItemType Directory -Path ("target/update-test-"+[guid]::NewGuid())).FullName
    $env:VEYRA_NATIVE_HOME=$dir
    $env:VEYRA_NATIVE_TEST='1'
    $prior="$dir/veyra.old.exe"
    $next="$dir/veyra.exe"
    Copy-Item -LiteralPath $exe -Destination $prior
    if($broken){
        [IO.File]::WriteAllBytes($next,[byte[]](1,2,3,4))
    } else {
        Copy-Item -LiteralPath $exe -Destination $next
    }
    # The predecessor has already exited. Use only the version command to verify startup.
    $p=Start-Process -FilePath $prior -WindowStyle Hidden -ArgumentList "--handover 0 $version --version" -PassThru
    # Some Windows versions ask about a 16-bit program when given four bytes.
    # Dismiss only this test process's warning for our intentionally broken file.
    $deadline=[DateTime]::UtcNow.AddSeconds(27)
    while(!$p.WaitForExit(250)){
        $p.Refresh()
        if ($broken -and $p.MainWindowTitle -eq 'Unsupported 16-Bit Application' -and $p.Path -eq [IO.Path]::GetFullPath($prior)){
            [void]$p.CloseMainWindow()
        }
        if([DateTime]::UtcNow -gt $deadline){throw 'Handover timed out'}
    }
    if($p.ExitCode){throw "Handover failed"}
    if((Get-FileHash $next).Hash -ne $baseline){throw 'No working binary at the original path'}
    if($broken){
        if((Get-Content -Raw "$dir/update.json"|ConvertFrom-Json).failed -ne $version){throw 'Rollback missing version marker'}
        'Restored the working copy after invalid candidate'
    } elseif(!(Test-Path $prior)){throw 'Unexpected rollback'} else {'Valid candidate started'}
}
