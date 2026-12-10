param([string]$Out, [int]$Wheel = 0)
# Captures the demo window and scrolls it by posted messages: never moves the mouse or takes focus.
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public class C {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  public struct R { public int L, T, Rt, B; }
}
'@
[C]::SetProcessDPIAware() | Out-Null
$p = Get-Process gallery -ErrorAction Stop | Select-Object -First 1
$h = $p.MainWindowHandle
$r = New-Object C+R; [C]::GetWindowRect($h, [ref]$r) | Out-Null
if ($Wheel -ne 0) {
  $x = $r.L + 1100; $y = $r.T + 600
  $l = [IntPtr](($y -shl 16) -bor ($x -band 0xFFFF))
  # A pointer move first, so the app knows which element the wheel is over.
  [C]::PostMessage($h, 0x0200, [IntPtr]0, [IntPtr]((600 -shl 16) -bor 1100)) | Out-Null
  1..[math]::Abs($Wheel) | ForEach-Object { [C]::PostMessage($h, 0x020A, [IntPtr]((-120 * [math]::Sign($Wheel)) -shl 16), $l) | Out-Null; Start-Sleep -Milliseconds 40 }
  Start-Sleep -Milliseconds 700
}
$b = New-Object System.Drawing.Bitmap ($r.Rt-$r.L), ($r.B-$r.T)
$g = [System.Drawing.Graphics]::FromImage($b); $dc = $g.GetHdc(); [C]::PrintWindow($h, $dc, 2) | Out-Null; $g.ReleaseHdc($dc)
$b.Save($Out)
