Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
[StructLayout(LayoutKind.Sequential)] public struct ProbePoint { public int X; public int Y; }
public static class VeyraTest {
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr parent,IntPtr after,string cls,IntPtr title);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string cls, IntPtr title);
    [DllImport("user32.dll", CharSet = CharSet.Unicode, EntryPoint = "FindWindowW", ExactSpelling=true)] public static extern IntPtr FindDialog(string cls,string title);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [StructLayout(LayoutKind.Sequential)] public struct APPBARDATA {
        public uint size; public IntPtr hwnd; public uint msg, edge; public int x,y,r,b; public IntPtr param;
    }
    [DllImport("shell32.dll")] static extern UIntPtr SHAppBarMessage(uint msg, ref APPBARDATA data);
    [DllImport("user32.dll")] static extern bool GetLayeredWindowAttributes(IntPtr h,out uint key,out byte alpha,out uint flags);
    public static string State(IntPtr h) {
        var d=new APPBARDATA(); d.size=(uint)Marshal.SizeOf(d);
        var state=SHAppBarMessage(4,ref d);
        if(!GetLayeredWindowAttributes(h,out uint key,out byte alpha,out uint flags) || (flags & 2)==0) alpha=255;
        return state + "/" + IsWindowVisible(h) + "/" + alpha;
    }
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
$baseline = [VeyraTest]::State($tray)
"Explorer state before $baseline"
