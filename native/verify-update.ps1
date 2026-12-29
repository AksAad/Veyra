# Test the actual handover binary with isolated files. No network or desktop takeover.
$ErrorActionPreference='Stop'
$exe=(Resolve-Path 'target/release/veyra.exe').Path
$baseline=(Get-FileHash $exe).Hash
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
    $p=Start-Process -FilePath $prior -WindowStyle Hidden -ArgumentList '--handover 0 0.6.3 --version' -PassThru
    if(!$p.WaitForExit(27000) -or $p.ExitCode){throw "Handover failed"}
    if((Get-FileHash $next).Hash -ne $baseline){throw 'No working binary at the original path'}
    if($broken){
        if((Get-Content -Raw "$dir/update.json"|ConvertFrom-Json).failed -ne '0.6.3'){throw 'Rollback missing version marker'}
        'Restored the working copy after invalid candidate'
    } elseif(!(Test-Path $prior)){throw 'Unexpected rollback'} else {'Valid candidate started'}
}
