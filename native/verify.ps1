# Run from the native directory in a fresh PowerShell 7 process on an English Windows desktop.
param([ValidateSet('fast','release')][string]$Profile = 'fast')
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
[StructLayout(LayoutKind.Sequential)] public struct ProbePoint { public int X; public int Y; }
public static class VeyraTest {
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr parent,IntPtr after,string cls,IntPtr title);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string cls, IntPtr title);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern bool ScreenToClient(IntPtr h, ref ProbePoint p);
    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
}
'@
$prior = [VeyraTest]::SetThreadDpiAwarenessContext([IntPtr]::new(-4))
$tray = [IntPtr]::Zero
do {
    $tray = [VeyraTest]::FindWindowEx(0,$tray,'Shell_TrayWnd',0)
    if($tray.ToInt64() -eq 0){throw 'Explorer taskbar missing'}
    [uint32] $trayOwner = 0
    [void][VeyraTest]::GetWindowThreadProcessId($tray,[ref]$trayOwner)
} until ((Get-Process -Id $trayOwner).ProcessName -eq 'explorer')
$visible = [VeyraTest]::IsWindowVisible($tray)
$exe = (Resolve-Path "target/$Profile/veyra.exe").Path
if(Get-Process veyra,smooth -ErrorAction SilentlyContinue){throw 'Another shell is running'}
$env:VEYRA_NATIVE_TEST = '1'
$env:VEYRA_NATIVE_HOME = (New-Item -ItemType Directory -Path ("target/smoke-"+[guid]::NewGuid())).FullName
$p = Start-Process -FilePath $exe -WindowStyle Hidden -PassThru
try {
    Start-Sleep 7
    $h = [VeyraTest]::FindWindow('VeyraNativeShell',0)
    [uint32] $owner = 0
    [void][VeyraTest]::GetWindowThreadProcessId($h,[ref]$owner)
    if($owner -ne $p.Id){throw 'Test shell window missing'}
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
        $b.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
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
    Assert-VeyraControl '^In the background$'
    $button = Find-VeyraNode '^Explorer(,|$)|^File Explorer(,|$)'
    $b = $button.Current.BoundingRectangle
    $pt = [ProbePoint]@{X=[int]($b.Left+$b.Width/2);Y=[int]($b.Top+$b.Height/2)}
    if([VeyraTest]::ScreenToClient($h,[ref]$pt)){
        [void][VeyraTest]::PostMessage($h,512,0,($pt.X -bor ($pt.Y -shl 16)))
        Start-Sleep -Milliseconds 800
        [void][VeyraTest]::PostMessage($h,675,0,0)
        Start-Sleep -Milliseconds 400
    }
    Assert-VeyraPanel '^Start$' '^Search apps'
    Send-VeyraEscape
    Assert-VeyraPanel '^Search$' '^Search apps'
    Send-VeyraEscape
    Assert-VeyraPanel '^Home(,|$)' '^Timer 5 min'
    Send-VeyraEscape
    Assert-VeyraPanel '^Quick settings(,|$)' '^Volume'
    Invoke-VeyraButton '^Customize$'
    Assert-VeyraControl '^Tint'
    Send-VeyraEscape
    $p.Refresh()
    if($p.HasExited -or !$p.Responding){throw 'Preview stopped responding'}
} finally {
    if(!$p.HasExited){
        Start-Process -FilePath $exe -ArgumentList '--quit' -WindowStyle Hidden -Wait
        if (!$p.WaitForExit(12000)) {throw 'Slow exit'}
    }
    [void][VeyraTest]::SetThreadDpiAwarenessContext($prior)
}
if ($p.ExitCode -or (Test-Path "$env:VEYRA_NATIVE_HOME/crash.txt")){throw "Exit $($p.ExitCode)"}
if ([VeyraTest]::IsWindowVisible($tray) -ne $visible){throw 'Explorer visibility changed'}
'Exited cleanly with Explorer unchanged'
