# Opt-in desktop check for the standard yellow File Explorer icon on Windows 11.
# Called only for the test shell. No global pointer movement or image files.
param([IntPtr]$Window, $Explorer, $Search)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$box=$Explorer.Current.BoundingRectangle
function Send-DockPoint([double]$fraction) {
    # Opening a preview grows the input window upwards. Resolve its origin
    # again for each point so a stationary screen point stays on the bar.
    $client=[ProbePoint]@{X=[int]($box.Left+$box.Width/2);Y=[int]($box.Top+$box.Height/2)}
    if (![VeyraTest]::ScreenToClient($Window,[ref]$client)) { throw 'No taskbar client coordinates' }
    $x=$client.X+[int]($fraction*$box.Width)
    if (![VeyraTest]::PostMessage($Window,512,0,($x -bor ($client.Y -shl 16)))) {throw 'Unable to send pointer sample'}
}
function Measure-ExplorerIcon {
    # Aggregate the horizontal extent of the folder in this button alone.
    $bitmap=[Drawing.Bitmap]::new([int]$box.Width,[int]$box.Height)
    $g=[Drawing.Graphics]::FromImage($bitmap)
    try {
        $g.CopyFromScreen([int]$box.Left,[int]$box.Top,0,0,$bitmap.Size)
        $left=$bitmap.Width
        $right=-1
        for($x=0;$x -lt $bitmap.Width;$x++) {
            for($y=0;$y -lt $bitmap.Height;$y++){
                $p=$bitmap.GetPixel($x,$y)
                if ($p.R -ge 205 -and $p.G -ge 142 -and $p.B -lt 130 -and $p.R -gt $p.G){
                    $left=[math]::Min($left,$x)
                    $right=$x
                    break
                }
            }
        }
        if($right -le $left){throw 'Standard Explorer folder not visible in its button'}
        [pscustomobject]@{Width=$right-$left+1;Centre=($right+$left+1)/2}
    } finally { $g.Dispose(); $bitmap.Dispose() }
}
$rest=Measure-ExplorerIcon
"Explorer at rest $rest"
try {
    # Cross the seam, pause and reverse quickly, then enter from both sides.
    foreach($step in 0..44){Send-DockPoint ($step/40);Start-Sleep -Milliseconds 16}
    Start-Sleep -Milliseconds 120
    foreach($step in 11..0){Send-DockPoint ($step/10);Start-Sleep -Milliseconds 10}
    $widths=@()
    $last=0.0
    foreach($position in -0.32,0.0,0.32,0.0,1.1,2.2,0.0){
        # Traverse intervening buttons as a mouse does, then hold still.
        foreach($step in 1..12) {
            Send-DockPoint ($last+($position-$last)*$step/12)
            Start-Sleep -Milliseconds 12
        }
        $last=$position
        Start-Sleep -Milliseconds 420
        $hover=Measure-ExplorerIcon
        "Explorer at $position $hover"
        if($Explorer.Current.BoundingRectangle -ne $box){throw 'Button moved during hover'}
        if([math]::Abs($hover.Centre-$rest.Centre) -gt 2){throw 'Folder moved horizontally during hover'}
        $widths+=$hover.Width
        if([math]::Abs($position) -lt 0.5 -and $hover.Width -lt 1.2*$rest.Width){throw 'Folder did not grow'}
    }
    if($widths[4] -ge $widths[3] -or $widths[4] -le $rest.Width){throw 'Missing falloff over the adjacent icon'}
    if([math]::Abs($widths[5]-$rest.Width) -gt 2 -or [math]::Abs($widths[6]-$widths[3]) -gt 2){throw 'Zoom failed to follow the pointer back'}
} finally {
    # In preview QA, real mouse-leave events are ignored. Send a synthetic
    # move into the search button so the same pointer path drives zoom-out.
    $exitBox=$Search.Current.BoundingRectangle
    Send-DockPoint (($exitBox.Left+$exitBox.Width/2-$box.Left-$box.Width/2)/$box.Width)
}
Start-Sleep -Milliseconds 550
$after=Measure-ExplorerIcon
"Explorer after exit $after"
if([math]::Abs($rest.Width-$after.Width) -gt 2){throw 'Folder failed to settle'}
