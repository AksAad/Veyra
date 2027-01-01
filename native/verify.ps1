# Run from the native directory in a fresh PowerShell 7 process on an English Windows desktop.
param([ValidateSet('fast','release')][string]$Profile = 'fast', [switch]$Replace, [switch]$Crash, [switch]$MeasureDock, [switch]$SeparatePower)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/desktop-probe.ps1"
if ($Crash -and !$Replace){throw 'Crash check requires replacement'}
$exe = (Resolve-Path "target/$Profile/veyra.exe").Path
if($Replace -and (Get-Process veyra,smooth -ErrorAction SilentlyContinue)){throw 'Another shell is running'}
$env:VEYRA_NATIVE_TEST = '1'
$env:VEYRA_NATIVE_HOME = (New-Item -ItemType Directory -Path ("target/smoke-"+[guid]::NewGuid())).FullName
$options = @{ FilePath=$exe; WindowStyle='Hidden'; PassThru=$true }
if (!$Replace) { $options.ArgumentList='--try' }
$p = Start-Process @options
try {
    Start-Sleep 7
    # Preview probes can coexist with an installed shell. Never drive that other window.
    $h=[IntPtr]::Zero
    do {
        $h=[VeyraTest]::FindWindowEx(0,$h,'VeyraNativeShell',0)
        if(!$h.ToInt64()){throw 'Test shell window missing'}
        [uint32] $owner=0
        [void][VeyraTest]::GetWindowThreadProcessId($h,[ref]$owner)
    } until ($owner -eq $p.Id)
    if ($Replace) {
        $active=[VeyraTest]::State($tray)
        "Explorer state during $active"
        if (!(Test-Path "$env:VEYRA_NATIVE_HOME/taskbar.txt") -or $active -notmatch '/0$|/False/'){throw 'Replacement did not cover Explorer'}
    }
    $ui = [System.Windows.Automation.AutomationElement]::FromHandle($h)
    function Find-VeyraNode([string]$match) {
        for($n=0;$n -lt 22;$n++){
            $all = $ui.FindAll([Windows.Automation.TreeScope]::Descendants,[Windows.Automation.Condition]::TrueCondition)
            foreach($item in $all) {
                if($item.Current.Name -match $match -and $item.Current.ControlType -ne [Windows.Automation.ControlType]::Group){ return $item }
            }
            Start-Sleep -Milliseconds 170
        }
        throw "Missing control $match"
    }
    function Invoke-VeyraButton([string]$regex) {
        $b = Find-VeyraNode $regex
        if ($regex -in '^Whole month$','^Volume mixer$') {
            $b.GetCurrentPattern([Windows.Automation.TogglePattern]::Pattern).Toggle()
        } else {
            $b.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
        }
        "Invoked $regex"
        Start-Sleep -Milliseconds 850
    }
    function Assert-VeyraControl([string]$regex) {
        $b = Find-VeyraNode $regex
        if($b.Current.BoundingRectangle.Width -le 0){throw "Invalid bounds for $regex"}
        "Found $regex"
    }
    function Send-VeyraEscape {
        [void][VeyraTest]::PostMessage($h,256,27,0)
        Start-Sleep -Milliseconds 800
    }
    function Assert-VeyraPanel([string]$action,[string]$content) {
        $anchor=(Find-VeyraNode $action).Current.BoundingRectangle
        Invoke-VeyraButton $action
        $item=(Find-VeyraNode $content).Current.BoundingRectangle
        if($item.Bottom -ge $anchor.Top){throw "Panel failed to open above $action"}
        $still=(Find-VeyraNode $action).Current.BoundingRectangle
        if([Math]::Abs($still.Left-$anchor.Left) -gt 1){throw "Anchor moved for $action"}
        "Opened $action above its trigger"
    }
    Assert-VeyraControl '^Start$'
    Assert-VeyraControl '^Search$'
    Assert-VeyraControl '^Task View$'
    if($MeasureDock){
        & "$PSScriptRoot/measure-dock.ps1" -Window $h -Explorer (Find-VeyraNode '^Explorer(,|$)|^File Explorer(,|$)') -Search (Find-VeyraNode '^Search$')
        Send-VeyraEscape
    }
    Assert-VeyraPanel '^Workspaces, Personal$' '^Manage workspaces$'
    Invoke-VeyraButton '^Coding$'
    Invoke-VeyraButton '^Workspaces, Coding$'
    Invoke-VeyraButton '^Personal$'
    Assert-VeyraControl '^Workspaces, Personal$'
    Assert-VeyraControl '^In the background$'
    Assert-VeyraPanel '^Search$' '^Search apps'
    foreach($ch in "workspace study".ToCharArray()){[void][VeyraTest]::PostMessage($h,258,[int]$ch,0)}
    Start-Sleep -Milliseconds 850
    Invoke-VeyraButton '^Switch to Study\. Workspace$'
    Invoke-VeyraButton '^Workspaces, Study$'
    Invoke-VeyraButton '^Personal$'
    # Ask only for the existence of a preview, never log app or window titles.
    $button = Find-VeyraNode ', [0-9]+ windows?$'
    $b = $button.Current.BoundingRectangle
    $pt = [ProbePoint]@{X=[int]($b.Left+$b.Width/2);Y=[int]($b.Top+$b.Height/2)}
    if([VeyraTest]::ScreenToClient($h,[ref]$pt)){
        [void][VeyraTest]::PostMessage($h,512,0,($pt.X -bor ($pt.Y -shl 16)))
        Start-Sleep -Milliseconds 1000
        Assert-VeyraControl '^Close .+'
        [void][VeyraTest]::PostMessage($h,675,0,0)
        Start-Sleep -Milliseconds 650
        Send-VeyraEscape
        $b=(Find-VeyraNode '^Explorer(,|$)|^File Explorer(,|$)').Current.BoundingRectangle
        $pt=[ProbePoint]@{X=[int]($b.Left+$b.Width/2);Y=[int]($b.Top+$b.Height/2)}
        if(![VeyraTest]::ScreenToClient($h,[ref]$pt)){throw 'Missing client'}
        $xy=($pt.X -bor ($pt.Y -shl 16))
        [void][VeyraTest]::PostMessage($h,512,0,$xy)
        Start-Sleep -Milliseconds 70
        [void][VeyraTest]::PostMessage($h,516,2,$xy)
        Start-Sleep -Milliseconds 70
        [void][VeyraTest]::PostMessage($h,517,0,$xy)
        Start-Sleep -Milliseconds 550
        Assert-VeyraControl '^(Unpin from|Pin to) the bar$'
        Send-VeyraEscape
    } else {throw 'Cannot address running app'}
    Assert-VeyraPanel '^Start$' '^Search apps'
    Send-VeyraEscape
    Assert-VeyraPanel '^Search$' '^Search apps'
    foreach($ch in "notepad".ToCharArray()){[void][VeyraTest]::PostMessage($h,258,[int]$ch,0)}
    Start-Sleep -Milliseconds 850
    Assert-VeyraControl '^Notepad\. '
    Send-VeyraEscape
    Send-VeyraEscape
    Assert-VeyraPanel '^Home(,|$)' '^Timer 5 min'
    Invoke-VeyraButton '^To do$'
    Assert-VeyraControl '^Add a to-do$'
    Invoke-VeyraButton '^Stash$'
    Assert-VeyraControl '^Privacy$'
    Invoke-VeyraButton '^Timer 5 min$'
    Assert-VeyraControl '^End$'
    # Only operate the controls beside the timer's End button. Never touch the media player.
    foreach($label in 'Pause','Resume'){
        $end=(Find-VeyraNode '^End$').Current.BoundingRectangle
        $items=$ui.FindAll([Windows.Automation.TreeScope]::Descendants,[Windows.Automation.Condition]::TrueCondition)
        $timer=@($items | Where-Object {
            $r=$_.Current.BoundingRectangle
            $_.Current.Name -eq $label -and [Math]::Abs($r.Top-$end.Top) -lt 3 -and [Math]::Abs($r.Right-$end.Left) -lt 20
        })
        if($timer.Count -ne 1){throw "Missing timer $label"}
        $timer[0].GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 1000
        "Timer $label"
    }
    Invoke-VeyraButton '^End$'
    Assert-VeyraControl '^Timer 5 min$'
    Invoke-VeyraButton '^Whole month$'
    Invoke-VeyraButton '^Later$'
    Invoke-VeyraButton '^Today$'
    Invoke-VeyraButton '^Whole month$'
    Send-VeyraEscape
    if($Replace) {
        Assert-VeyraPanel '^In the background$' '^Volume'
        Send-VeyraEscape
    }
    Assert-VeyraPanel '^Quick settings(,|$)' '^Volume'
    Invoke-VeyraButton '^Volume mixer$'
    Invoke-VeyraButton '^Volume mixer$'
    foreach($name in 'Sound','Power','Bluetooth','(Wi-Fi|Network)'){
        $label="^$name`: more$"
        try { $null=Find-VeyraNode $label } catch {
            if($name -in 'Sound','Power'){throw}
            "Unavailable $name"
            continue
        }
        Invoke-VeyraButton $label
        if($SeparatePower -and $name -eq 'Power'){
            Assert-VeyraControl '^Battery saver settings$'
            foreach($source in 'On battery','Plugged in'){
                $selected=0
                foreach($mode in 'Power efficiency','Balanced','Performance'){
                    $item=Find-VeyraNode "^$mode, $source`$"
                    if($item.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern).Current.IsSelected){
                        "$source selected $mode"
                        $selected++
                    }
                }
                if($selected -ne 1){throw "Expected one mode for $source"}
            }
        }
        Invoke-VeyraButton '^Back$'
    }
    Invoke-VeyraButton '^Customize$'
    Assert-VeyraControl '^Tint'
    function Get-VeyraTab([string]$name) {
        $items = $ui.FindAll([Windows.Automation.TreeScope]::Descendants,[Windows.Automation.Condition]::TrueCondition)
        foreach($i in $items) {
            if ($i.Current.Name -eq $name -and $i.Current.ControlType -eq [Windows.Automation.ControlType]::RadioButton) {return $i}
        }
        throw "Missing settings tab $name"
    }
    foreach($tab in 'General','Workspaces','Bar','Islands','Apps and windows','Home panel','Quick settings','Start and search','Notifications','Shortcuts','AI limits','Weather and accounts','Privacy','About','Appearance'){
        (Get-VeyraTab $tab).GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 700
        if (!(Get-VeyraTab $tab).GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern).Current.IsSelected){throw "Failed to select $tab"}
        "Selected $tab"
        if ($tab -eq 'Workspaces') {
            Invoke-VeyraButton '^Switch to Work$'
            Invoke-VeyraButton '^Duplicate$'
            Assert-VeyraControl '^Move Work copy up$'
            Invoke-VeyraButton '^Move Work copy up$'
            Invoke-VeyraButton '^Switch to Personal$'
            Invoke-VeyraButton '^Delete Work copy$'
            Invoke-VeyraButton '^Delete workspace$'
            Invoke-VeyraButton '^New$'
            $nameField=Find-VeyraNode '^Workspace name(,|$)'
            $nameField.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern).SetValue('Design')
            Start-Sleep -Milliseconds 300
            [void][VeyraTest]::PostMessage($h,256,13,0)
            Start-Sleep -Milliseconds 600
            Assert-VeyraControl '^Move Design up$'
            Invoke-VeyraButton '^Switch to Personal$'
            Invoke-VeyraButton '^Delete Design$'
            Invoke-VeyraButton '^Delete workspace$'
            Assert-VeyraControl '^Save$'
            $null=Find-VeyraNode '^Manage, Apps and pins,'
            $null=Find-VeyraNode '^Edit, Home and focus,'
        }
        if ($tab -eq 'Apps and windows') {
            $range=[Windows.Automation.RangeValuePattern]::Pattern
            foreach($value in 100,0,50) {
                $hover=Find-VeyraNode '^Hover size$'
                $hover.GetCurrentPattern($range).SetValue($value)
                Start-Sleep -Milliseconds 450
                if((Find-VeyraNode '^Hover size$').GetCurrentPattern($range).Current.Value -ne $value){
                    throw "Hover size failed at $value percent of the slider"
                }
                "Hover scale = $(110+0.9*$value)%"
            }
            $toggle=[Windows.Automation.TogglePattern]::Pattern
            foreach ($expected in 'Off','On'){
                (Find-VeyraNode '^Magnify icons$').GetCurrentPattern($toggle).Toggle()
                Start-Sleep -Milliseconds 450
                if((Find-VeyraNode '^Magnify icons$').GetCurrentPattern($toggle).Current.ToggleState.ToString() -ne $expected){throw 'Magnify toggle did not change'}
            }
            Assert-VeyraControl '^Hover size$'
        }
    }
    Send-VeyraEscape
    $p.Refresh()
    if($p.HasExited -or !$p.Responding){throw 'Preview stopped responding'}
    if ($Crash) {
        if ($p.Path -ne $exe -or $p.Id -ne $owner) {throw 'Unexpected desktop process'}
        $p.Kill()
        if (!$p.WaitForExit(4000)){throw 'Test process did not exit'}
        Start-Sleep 4
        "Forced test exit, checked guard"
    }
} finally {
    if(!$p.HasExited){
        Start-Process -FilePath $exe -ArgumentList '--quit' -WindowStyle Hidden -Wait
        if (!$p.WaitForExit(12000)) {throw 'Slow exit'}
    }
    if($Replace){
        Start-Sleep 3
        if(Test-Path "$env:VEYRA_NATIVE_HOME/taskbar.txt"){
            Start-Process -FilePath $exe -ArgumentList '--restore' -WindowStyle Hidden -Wait
            throw 'Recovery required manual restore'
        }
    }
    [void][VeyraTest]::SetThreadDpiAwarenessContext($prior)
}
if (($p.ExitCode -and !$Crash) -or (Test-Path "$env:VEYRA_NATIVE_HOME/crash.txt")){throw "Exit $($p.ExitCode)"}
$after=[VeyraTest]::State($tray)
if ($after -ne $baseline){throw "Explorer state changed from $baseline to $after"}
"Restored Explorer state $after"
