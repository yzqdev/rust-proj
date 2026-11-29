Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public struct RECT { public int L, T, R, B; }
public class Drag {
    [DllImport("user32.dll")] public static extern uint SendInput(uint n, INPUT[] inputs, int size);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [StructLayout(LayoutKind.Sequential)]
    public struct INPUT { public uint type; public MOUSEINPUT mi; }
    [StructLayout(LayoutKind.Sequential)]
    public struct MOUSEINPUT { public int dx, dy; public uint mouseData, dwFlags, time; public IntPtr extraInfo; }
    public const uint LEFTDOWN = 0x0002, LEFTUP = 0x0004, MOVE = 0x0001;
    public static void Send(ushort flags) {
        INPUT[] inp = new INPUT[1];
        inp[0].type = 0; // INPUT_MOUSE
        inp[0].mi.dwFlags = flags;
        SendInput(1, inp, Marshal.SizeOf(typeof(INPUT)));
    }
}
"@
$proc = Get-Process gacha-tool -ErrorAction Stop
$h = $proc.MainWindowHandle
$before = New-Object RECT
[Drag]::GetWindowRect($h, [ref]$before) | Out-Null
Write-Output ("BEFORE: ({0},{1})-({2},{3})" -f $before.L, $before.T, $before.R, $before.B)

# 标题栏起点：窗口内 (400, 20)（逻辑位置），分 25 步拖 (+450, +330)
$sx = $before.L + 400; $sy = $before.T + 20
[Drag]::SetCursorPos($sx, $sy) | Out-Null
Start-Sleep -Milliseconds 120   # 人手按下前的停顿
[Drag]::Send([Drag]::LEFTDOWN)
Start-Sleep -Milliseconds 120   # 按住停顿（真实人手节奏，留足 IPC 时间）
for ($i = 1; $i -le 25; $i++) {
    $x = $sx + 450 * $i / 25
    $y = $sy + 330 * $i / 25
    [Drag]::SetCursorPos([int]$x, [int]$y) | Out-Null
    Start-Sleep -Milliseconds 20
}
Start-Sleep -Milliseconds 120
[Drag]::Send([Drag]::LEFTUP)
Start-Sleep -Milliseconds 300
$after = New-Object RECT
[Drag]::GetWindowRect($h, [ref]$after) | Out-Null
Write-Output ("AFTER: ({0},{1})-({2},{3})" -f $after.L, $after.T, $after.R, $after.B)
Write-Output ("MOVED: dx={0} dy={1}" -f ($after.L - $before.L), ($after.T - $before.T))
