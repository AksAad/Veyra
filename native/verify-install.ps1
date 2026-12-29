# Only for a clean Windows account with no current Veyra installation. This installs and removes the release.
param([switch]$ExerciseWindows)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/desktop-probe.ps1"
$source=(Resolve-Path 'target/release/veyra.exe').Path
$root="$env:LOCALAPPDATA/Programs/Veyra Native"
$installed=[IO.Path]::GetFullPath("$root/veyra.exe")
$remove=[IO.Path]::GetFullPath("$root/Uninstall Veyra.exe")
$key='HKCU:/Software/Microsoft/Windows/CurrentVersion/Uninstall/Veyra Native'
$links=@('Veyra Native','Uninstall Veyra') | ForEach-Object {Join-Path ([Environment]::GetFolderPath('Programs')) "$_.lnk"}
$startup=Get-ItemProperty -Path 'HKCU:/Software/Microsoft/Windows/CurrentVersion/Run'
if ($startup.'Veyra Native' -or (Get-Process veyra,smooth -ErrorAction SilentlyContinue)){throw 'Existing shell or startup entry'}
foreach($path in (@($root,$key)+$links)){if(Test-Path $path){throw "Already present $path"}}
$env:VEYRA_NATIVE_HOME=(New-Item -ItemType Directory -Path ("target/install-test-"+[guid]::NewGuid())).FullName
$note="$env:VEYRA_NATIVE_HOME/taskbar.txt"
$env:VEYRA_NATIVE_TEST=$null
function Invoke-RemovalDialog([int]$button){
    $dialog=Start-Process -FilePath $remove -WindowStyle Normal -PassThru
    for($i=0;$i -lt 60;$i++){
        $w=[VeyraTest]::FindDialog('#32770','Uninstall Veyra')
        [uint32]$dialogOwner=0
        [void][VeyraTest]::GetWindowThreadProcessId($w,[ref]$dialogOwner)
        if($dialogOwner -eq $dialog.Id){break}
        Start-Sleep -Milliseconds 200
    }
    if($dialogOwner -ne $dialog.Id){throw 'Missing uninstall confirmation'}
    [void][VeyraTest]::PostMessage($w,273,$button,0)
    if(!$dialog.WaitForExit(22000) -or $dialog.ExitCode){throw 'Uninstaller failed'}
}
try {
    $p=Start-Process -FilePath $source -ArgumentList '--install' -WindowStyle Hidden -PassThru
    if(!$p.WaitForExit(20000) -or $p.ExitCode){throw 'Install failed'}
    foreach($path in (@($installed,$remove,$key)+$links)){if(!(Test-Path $path)){throw "Missing $path"}}
    if((Get-ItemProperty $key).UninstallString -ne ('"'+$remove+'"')){throw 'Incorrect uninstall path'}
    if((Get-FileHash $installed).Hash -ne (Get-FileHash $source).Hash){throw 'Wrong installed binary'}
    Start-Sleep 8
    $w=[VeyraTest]::FindWindow('VeyraNativeShell',0)
    [uint32]$owner=0
    [void][VeyraTest]::GetWindowThreadProcessId($w,[ref]$owner)
    if(!$owner -or (Get-Process -Id $owner).Path -ne $installed){throw 'Installed shell missing'}
    $during=[VeyraTest]::State($tray)
    if(!(Test-Path $note) -or $during -notmatch '/0$|/False/'){throw 'Replacement did not activate'}
    "Installed program running with Explorer state $during"
    $ui=[Windows.Automation.AutomationElement]::FromHandle($w)
    foreach($name in 'Continue','Back','Continue','Continue'){
        $condition=[Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty,$name)
        $b=$ui.FindFirst([Windows.Automation.TreeScope]::Descendants,$condition)
        if(!$b){throw "Missing first run control $name"}
        $b.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 950
        "Welcome $name"
    }
    [void][VeyraTest]::PostMessage($w,256,27,0)
    Start-Sleep 1
    Invoke-RemovalDialog 7
    if(!(Test-Path $note) -or !(Get-Process -Id $owner).Responding){throw 'Cancel removed Veyra'}
    'Cancelled uninstall without losing shell'
    if ($ExerciseWindows) {
        cargo test --locked --profile fast --workspace --quiet -- --ignored --test-threads=1 show_desktop_minimizes_and_restores_a_window the_run_window_comes_to_the_front games_windows_has_seen_are_listed
        if($LASTEXITCODE){throw 'Interactive tests failed'}
    }
    Invoke-RemovalDialog 6
    for($i=0;$i -lt 60 -and (Test-Path $root);$i++){Start-Sleep -Milliseconds 250}
    foreach($path in (@($installed,$remove,$key,$note,$root)+$links)){if(Test-Path $path){throw "Unexpected leftover $path"}}
    if([VeyraTest]::State($tray) -ne $baseline){throw 'Wrong Explorer state'}
    "Confirmed removal, Explorer state $baseline and shortcuts restored"
} finally {
    if(Test-Path $note){Start-Process -FilePath $source -ArgumentList '--restore' -WindowStyle Hidden -Wait}
    [void][VeyraTest]::SetThreadDpiAwarenessContext($prior)
}
