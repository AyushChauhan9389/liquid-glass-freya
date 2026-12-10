param([string]$Proc = "gallery", [int]$X, [int]$Y, [string]$Prefix, [string]$Delays = "0")
# Posts a click at (X, Y) in window-capture coordinates, then captures frames after each delay (ms, comma list).
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public class P {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern bool ScreenToClient(IntPtr h, ref PT p);
  public struct R { public int L, T, Rt, B; }
  public struct PT { public int X, Y; }
}
'@
[P]::SetProcessDPIAware() | Out-Null
$p = Get-Process $Proc -ErrorAction Stop | Select-Object -First 1
$h = $p.MainWindowHandle
$r = New-Object P+R; [P]::GetWindowRect($h, [ref]$r) | Out-Null
function Grab($name) { $b = New-Object System.Drawing.Bitmap ($r.Rt-$r.L), ($r.B-$r.T); $g=[System.Drawing.Graphics]::FromImage($b); $dc=$g.GetHdc(); [P]::PrintWindow($h,$dc,2)|Out-Null; $g.ReleaseHdc($dc); $b.Save($name) }
$pt = New-Object P+PT; $pt.X = $r.L + $X; $pt.Y = $r.T + $Y; [P]::ScreenToClient($h, [ref]$pt) | Out-Null
$l = [IntPtr](($pt.Y -shl 16) -bor ($pt.X -band 0xFFFF))
[P]::PostMessage($h, 0x0200, [IntPtr]0, $l) | Out-Null; Start-Sleep -Milliseconds 60
[P]::PostMessage($h, 0x0201, [IntPtr]1, $l) | Out-Null; Start-Sleep -Milliseconds 70
[P]::PostMessage($h, 0x0202, [IntPtr]0, $l) | Out-Null
$t0 = [Diagnostics.Stopwatch]::StartNew()
foreach ($d in $Delays.Split(',')) { while ($t0.ElapsedMilliseconds -lt [int]$d) { Start-Sleep -Milliseconds 5 }; Grab "$Prefix-$d.png" }
