# Knallfarben: Farbfilter, Crosshair und Stretched-Automatik fuer ROB RUN
# - Farben: Windows-Bildschirmlupe (MagSetFullscreenColorEffect), dieselbe Technik wie Farbfilter in Windows.
# - Stretched: stellt die Windows-Aufloesung um, solange ROB RUN laeuft, und danach wieder zurueck.
# Es wird nichts in das Spiel geladen und keine Spieldatei geaendert.
# Wird das Fenster geschlossen, sind Farben und Aufloesung wieder normal.
param([switch]$SelfTest, [int]$StepMs = 700, [switch]$TestDisplay, [switch]$Launch, [switch]$InstallCommand)

if ($InstallCommand) {
    # Adds the one-word command "knall": a small .cmd file in %USERPROFILE%\bin, and that folder on your PATH
    $bin = Join-Path $env:USERPROFILE 'bin'
    $app = Join-Path $PSScriptRoot 'Knallfarben.ps1'
    if ($app -match '[^\x20-\x7E]') { 'The folder name has special characters, which a .cmd file cannot hold. Move Knallfarben to a simpler folder.'; exit 1 }
    New-Item -ItemType Directory -Force $bin | Out-Null
    $lines = @(
        '@echo off',
        'rem knall = start ROB RUN together with Knallfarben. "knall app" = start only the app.',
        ('set "APP=' + $app + '"'),
        'powershell.exe -NoProfile -Command "if (Get-Item -LiteralPath $env:APP -Stream Zone.Identifier -ErrorAction SilentlyContinue) { exit 1 }"',
        'if errorlevel 1 (',
        '  echo Windows marked Knallfarben.ps1 as downloaded from the internet. Right-click it ^> Properties ^> tick "Unblock".',
        '  exit /b 1',
        ')',
        'set "EXTRA=-Launch"',
        'if /i "%~1"=="app" set "EXTRA="',
        'start "" powershell.exe -NoProfile -STA -WindowStyle Hidden -ExecutionPolicy RemoteSigned -File "%APP%" %EXTRA%'
    )
    [IO.File]::WriteAllText((Join-Path $bin 'knall.cmd'), (($lines -join "`r`n") + "`r`n"), [Text.Encoding]::ASCII)
    $path = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (($path -split ';') -notcontains $bin) {
        [Environment]::SetEnvironmentVariable('Path', ($path.TrimEnd(';') + ';' + $bin), 'User')
        "Added $bin to your PATH."
    }
    "Created $bin\knall.cmd"
    'Done. Open a NEW PowerShell window and type:  knall'
    '  knall       starts ROB RUN together with Knallfarben'
    '  knall app   starts only Knallfarben'
    exit 0
}

$ErrorActionPreference = 'Stop'
$GameProcess  = 'ROB RUN'
$GameFolder   = '\Rob Run\'
$SteamUrl     = 'steam://rungameid/4262460'
$SettingsFile = Join-Path $PSScriptRoot 'Knallfarben-Einstellungen.json'

Add-Type -AssemblyName PresentationFramework, PresentationCore, WindowsBase
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class ScreenColor {
    [DllImport("Magnification.dll")] static extern bool MagInitialize();
    [DllImport("Magnification.dll")] static extern bool MagUninitialize();
    [DllImport("Magnification.dll")] static extern bool MagSetFullscreenColorEffect([In] float[] m);
    [DllImport("Magnification.dll")] static extern bool MagGetFullscreenColorEffect([Out] float[] m);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);

    public static bool Start() { return MagInitialize(); }
    public static void Stop()  { Apply(1, 1, 0, 0, 0); MagUninitialize(); }
    public static float[] Current() { var m = new float[25]; return MagGetFullscreenColorEffect(m) ? m : null; }
    public static uint ForegroundPid() { uint p; GetWindowThreadProcessId(GetForegroundWindow(), out p); return p; }

    // Zeilenvektor [r g b a 1] * M. sat/con: 1 = unveraendert, bri/cool/red: 0 = unveraendert
    public static float[] Matrix(double sat, double con, double bri, double cool, double red) {
        double[] lum  = { 0.2126, 0.7152, 0.0722 };
        double[] gain = { 1 - cool * 0.5, 1, 1 + cool };
        var m = new float[25];
        for (int i = 0; i < 3; i++)
            for (int j = 0; j < 3; j++)
                m[i * 5 + j] = (float)((lum[i] * (1 - sat) + (i == j ? sat : 0)) * con * gain[j]);
        // Weniger Rot: Rot vor der Saettigung zum Teil durch Gruen ersetzen. Grautoene bleiben dabei grau.
        for (int j = 0; j < 3; j++) { float r = m[j]; m[j] = (float)(r * (1 - red)); m[5 + j] += (float)(r * red); }
        for (int j = 0; j < 3; j++) m[20 + j] = (float)((1 - con) / 2 + bri);
        m[18] = 1; m[24] = 1;
        return m;
    }
    public static bool Apply(double sat, double con, double bri, double cool, double red) {
        return MagSetFullscreenColorEffect(Matrix(sat, con, bri, cool, red));
    }
}
public static class Display {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct DEV {
        public int cb;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)]  public string Name;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)] public string Text;
        public int Flags;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)] public string Id;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)] public string Key;
    }
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct MODE {
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string Dev;
        public short Spec, Drv, Size, Extra;
        public int Fields, X, Y, Orient, Fixed;
        public short Color, Duplex, YRes, TT, Collate;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string Form;
        public short LogPix;
        public int Bpp, W, H, DFlags, Hz, a, b, c, d, e, f, g, i;
    }
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool EnumDisplayDevicesW(string d, int i, ref DEV x, int f);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool EnumDisplaySettingsExW(string d, int i, ref MODE m, int f);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int ChangeDisplaySettingsExW(string d, ref MODE m, IntPtr h, int f, IntPtr p);
    [DllImport("user32.dll", CharSet = CharSet.Unicode, EntryPoint = "ChangeDisplaySettingsExW")] static extern int ResetAll(string d, IntPtr m, IntPtr h, int f, IntPtr p);
    const int CURRENT = -1, SAVED = -2, TEST = 2, UPDATEREG = 1, NORESET = 0x10000000;
    const int F_POS = 0x20, F_W = 0x80000, F_H = 0x100000, F_HZ = 0x400000, F_FIXED = 0x20000000;

    static List<DEV> Active() {
        var l = new List<DEV>();
        for (int i = 0; ; i++) {
            var x = new DEV(); x.cb = Marshal.SizeOf(x);
            if (!EnumDisplayDevicesW(null, i, ref x, 0)) return l;
            if ((x.Flags & 1) != 0) l.Add(x);
        }
    }
    static string Primary() { foreach (var x in Active()) if ((x.Flags & 4) != 0) return x.Name; return null; }
    static bool Get(string dev, int which, out MODE m) {
        m = new MODE(); m.Size = (short)Marshal.SizeOf(m); return EnumDisplaySettingsExW(dev, which, ref m, 0);
    }
    static int[] Read(int which) { MODE m; Get(Primary(), which, out m); return new[] { m.W, m.H, m.Hz }; }
    public static int[] Current() { return Read(CURRENT); }
    public static int[] Saved()   { return Read(SAVED); }
    public static List<int[]> Modes(int hz) {
        var l = new List<int[]>(); var seen = new HashSet<long>(); var dev = Primary(); MODE m;
        for (int i = 0; Get(dev, i, out m); i++) if (m.Hz == hz && seen.Add(m.W * 100000L + m.H)) l.Add(new[] { m.W, m.H });
        return l;
    }
    public static int[] Largest() {
        var b = new[] { 0, 0, 0 }; var dev = Primary(); MODE m;
        for (int i = 0; Get(dev, i, out m); i++) {
            long n = (long)m.W * m.H, o = (long)b[0] * b[1];
            if (n > o || (n == o && m.Hz > b[2])) b = new[] { m.W, m.H, m.Hz };
        }
        return b;
    }
    static int Change(int w, int h, int hz, int from, int flags) {
        MODE m; var dev = Primary(); Get(dev, from, out m);
        var max = Largest(); bool native = w == max[0] && h == max[1];
        m.W = w; m.H = h; m.Hz = hz; m.Fixed = native ? 0 : 1;   // 0 = Standard, 1 = auf ganzen Monitor strecken
        m.Fields = F_W | F_H | F_HZ | F_FIXED;
        return ChangeDisplaySettingsExW(dev, ref m, IntPtr.Zero, flags, IntPtr.Zero);
    }
    public static int Test(int w, int h, int hz)  { return Change(w, h, hz, CURRENT, TEST); }
    // Nur voruebergehend, nicht gespeichert: nach einem Neustart gilt immer die normale Aufloesung
    public static int Apply(int w, int h, int hz) { return Change(w, h, hz, CURRENT, 0); }
    public static int Restore() { return ResetAll(null, IntPtr.Zero, IntPtr.Zero, 0, IntPtr.Zero); }
    // Normale Aufloesung speichern, ohne das Bild jetzt umzuschalten. Monitore rechts daneben ruecken mit.
    public static int SaveNormal(int w, int h, int hz) {
        var old = Saved(); var prim = Primary();
        int r = Change(w, h, hz, SAVED, UPDATEREG | NORESET);
        if (r != 0) return r;
        foreach (var x in Active()) {
            MODE m; if (x.Name == prim || !Get(x.Name, SAVED, out m) || m.X < old[0]) continue;
            m.X += w - old[0]; m.Fields = F_POS;
            ChangeDisplaySettingsExW(x.Name, ref m, IntPtr.Zero, UPDATEREG | NORESET, IntPtr.Zero);
        }
        return 0;
    }
}
'@

Add-Type -Path (Join-Path $PSScriptRoot 'Crosshair.cs') -ReferencedAssemblies PresentationFramework, PresentationCore, WindowsBase, System.Xaml

$presets = [ordered]@{
    'Normal'  = @(1.0, 1.0,  0.0,  0.0,  0.0)
    'Vivid'   = @(1.4, 1.04, 0.01, 0.02, 0.0)
    'Punchy' = @(1.8, 1.08, 0.02, 0.04, 0.0)
    'Extreme' = @(2.4, 1.15, 0.03, 0.06, 0.35)
}

# Normale Aufloesung: was in Windows gespeichert ist. Ist dort schon eine gestreckte gespeichert, die groesste des Monitors.
$Normal = [Display]::Saved(); $max = [Display]::Largest()
if ([Math]::Abs($Normal[0] / $Normal[1] - $max[0] / $max[1]) -gt 0.05) { $Normal = $max }

# Volle Monitorhoehe ist am schaerfsten, weil nur noch in der Breite gestreckt wird
$stretchModes = @([Display]::Modes($Normal[2]) | Where-Object {
    ($_[1] -eq $Normal[1] -and $_[0] -ge 1280 -and $_[0] -lt $Normal[0]) -or ($_[0] -eq 1680 -and $_[1] -eq 1050) -or ($_[0] -eq 1280 -and $_[1] -eq 960)
} | ForEach-Object { '{0}x{1}' -f $_[0], $_[1] })

if ($SelfTest) {
    if (-not [ScreenColor]::Start()) { 'FEHLER: MagInitialize'; exit 1 }
    foreach ($k in $presets.Keys) {
        $v = $presets[$k]; $ok = [ScreenColor]::Apply($v[0], $v[1], $v[2], $v[3], $v[4])
        $want = [ScreenColor]::Matrix($v[0], $v[1], $v[2], $v[3], $v[4]); $have = [ScreenColor]::Current()
        $diff = 0; for ($i = 0; $i -lt 25; $i++) { $diff = [Math]::Max($diff, [Math]::Abs($want[$i] - $have[$i])) }
        "{0,-8} gesetzt={1} Abweichung={2:N5}" -f $k, $ok, $diff
        Start-Sleep -Milliseconds $StepMs
    }
    [ScreenColor]::Stop(); 'Zurueckgesetzt'; exit 0
}
if ($TestDisplay) {   # prueft nur, schaltet nichts um
    'Jetzt {0}, gespeichert {1}' -f ([Display]::Current() -join 'x'), ([Display]::Saved() -join 'x')
    'Normal {0}: {1}' -f ($Normal -join 'x'), [Display]::Test($Normal[0], $Normal[1], $Normal[2])
    foreach ($m in $stretchModes) { $p = $m -split 'x'; '{0}: {1}' -f $m, [Display]::Test($p[0], $p[1], $Normal[2]) }
    exit 0
}

$created = $false
$mutex = New-Object Threading.Mutex($true, 'Local\KnallfarbenRobRun', [ref]$created)
if (-not $created) {
    if ($Launch) { Start-Process $SteamUrl }
    else { [void][Windows.MessageBox]::Show('Knallfarben is already running. Check your taskbar.', 'Knallfarben') }
    exit
}

[xml]$xaml = @'
<Window xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
        Title="Knallfarben for ROB RUN" Width="440" SizeToContent="Height" ResizeMode="CanMinimize"
        Background="#16181D" Foreground="#E8EAED" FontFamily="Segoe UI" FontSize="14" WindowStartupLocation="CenterScreen">
  <Window.Resources>
    <Style TargetType="Button">
      <Setter Property="Foreground" Value="#E8EAED"/><Setter Property="Background" Value="#2A2E37"/>
      <Setter Property="BorderBrush" Value="Transparent"/>
      <Setter Property="Margin" Value="0,0,6,0"/><Setter Property="Height" Value="36"/>
      <Setter Property="Template"><Setter.Value><ControlTemplate TargetType="Button">
        <Border x:Name="b" Background="{TemplateBinding Background}" CornerRadius="6" BorderThickness="2" BorderBrush="{TemplateBinding BorderBrush}">
          <ContentPresenter HorizontalAlignment="Center" VerticalAlignment="Center"/></Border>
        <ControlTemplate.Triggers>
          <Trigger Property="IsMouseOver" Value="True"><Setter TargetName="b" Property="BorderBrush" Value="#5A6272"/></Trigger>
          <Trigger Property="IsKeyboardFocused" Value="True"><Setter TargetName="b" Property="BorderBrush" Value="#8AB4F8"/></Trigger>
        </ControlTemplate.Triggers></ControlTemplate></Setter.Value></Setter>
    </Style>
    <Style x:Key="Tab" TargetType="RadioButton">
      <Setter Property="Foreground" Value="#A4ABB8"/><Setter Property="FontWeight" Value="SemiBold"/>
      <Setter Property="Template"><Setter.Value><ControlTemplate TargetType="RadioButton">
        <Border x:Name="b" Background="Transparent" BorderThickness="0,0,0,2" BorderBrush="#2A2E37" Padding="0,8">
          <ContentPresenter HorizontalAlignment="Center"/></Border>
        <ControlTemplate.Triggers>
          <Trigger Property="IsMouseOver" Value="True"><Setter Property="Foreground" Value="#E8EAED"/></Trigger>
          <Trigger Property="IsKeyboardFocused" Value="True"><Setter TargetName="b" Property="Background" Value="#2A2E37"/></Trigger>
          <Trigger Property="IsChecked" Value="True"><Setter TargetName="b" Property="BorderBrush" Value="#8AB4F8"/><Setter Property="Foreground" Value="#E8EAED"/></Trigger>
        </ControlTemplate.Triggers></ControlTemplate></Setter.Value></Setter>
    </Style>
    <Style TargetType="CheckBox"><Setter Property="Foreground" Value="#E8EAED"/><Setter Property="Margin" Value="0,6,0,0"/></Style>
    <Style TargetType="RadioButton"><Setter Property="Foreground" Value="#E8EAED"/><Setter Property="Margin" Value="0,0,18,0"/></Style>
    <Style TargetType="Slider"><Setter Property="Margin" Value="0,2,0,8"/><Setter Property="IsMoveToPointEnabled" Value="True"/></Style>
  </Window.Resources>
  <StackPanel Margin="20,10,20,20">
    <UniformGrid Rows="1" Margin="0,0,0,16">
      <RadioButton x:Name="TabColor" Style="{StaticResource Tab}" GroupName="Tabs" Content="Colors" IsChecked="True"/>
      <RadioButton x:Name="TabCross" Style="{StaticResource Tab}" GroupName="Tabs" Content="Crosshair"/>
      <RadioButton x:Name="TabStretch" Style="{StaticResource Tab}" GroupName="Tabs" Content="Stretched"/>
    </UniformGrid>
    <StackPanel x:Name="PageColor">
      <TextBlock x:Name="Status" FontSize="15" FontWeight="SemiBold" TextWrapping="Wrap" Margin="0,0,0,14"/>
      <UniformGrid x:Name="Presets" Rows="1" Margin="0,0,-6,18"/>
      <StackPanel x:Name="ColorSliders"/>
      <CheckBox x:Name="On" Content="Filter on" IsChecked="True"/>
      <CheckBox x:Name="Always" Content="Show colors outside ROB RUN too"/>
    </StackPanel>
    <StackPanel x:Name="PageCross" Visibility="Collapsed">
      <Border Height="120" CornerRadius="6" Margin="0,0,0,12" ClipToBounds="True">
        <Border.Background><LinearGradientBrush StartPoint="0,0" EndPoint="0,1">
          <GradientStop Color="#6FB7DD" Offset="0"/><GradientStop Color="#A9CFDD" Offset="0.5"/>
          <GradientStop Color="#6E8A48" Offset="0.5"/><GradientStop Color="#55703A" Offset="1"/></LinearGradientBrush></Border.Background>
        <ContentControl x:Name="Preview" IsTabStop="False" HorizontalContentAlignment="Stretch" VerticalContentAlignment="Stretch"/>
      </Border>
      <WrapPanel x:Name="ShapeList" Margin="0,0,-4,8"/>
      <DockPanel Margin="0,0,0,12" LastChildFill="False">
        <WrapPanel x:Name="Swatches"/>
        <TextBox x:Name="Hex" DockPanel.Dock="Right" Width="78" Height="28" MaxLength="7" VerticalContentAlignment="Center" TextAlignment="Center"
                 Background="#2A2E37" Foreground="#E8EAED" CaretBrush="#E8EAED" BorderBrush="#5A6272" AutomationProperties.Name="Color as hex value"/>
      </DockPanel>
      <StackPanel x:Name="CrossSliders"/>
      <CheckBox x:Name="CrossOn" Content="Show crosshair in ROB RUN" IsChecked="True"/>
      <CheckBox x:Name="CrossAlways" Content="Show crosshair outside ROB RUN too"/>
    </StackPanel>
    <StackPanel x:Name="PageStretch" Visibility="Collapsed">
      <TextBlock x:Name="StretchStatus" FontSize="15" FontWeight="SemiBold" TextWrapping="Wrap" Margin="0,0,0,6"/>
      <CheckBox x:Name="Stretch" Content="Stretched while ROB RUN is running" IsChecked="True" Margin="0,0,0,12"/>
      <WrapPanel x:Name="Modes"/>
      <TextBlock Foreground="#A4ABB8" FontSize="12" TextWrapping="Wrap" Margin="0,12,0,0"
        Text="The resolution that uses the full height of your monitor looks sharpest. Stretched does not widen the crosshair."/>
    </StackPanel>
    <TextBlock Foreground="#A4ABB8" FontSize="12" TextWrapping="Wrap" Margin="0,16,0,0"
      Text="Keep this window open or minimized while you play. Closing it resets everything."/>
  </StackPanel>
</Window>
'@
$win = [Windows.Markup.XamlReader]::Load((New-Object Xml.XmlNodeReader $xaml))
$ui = @{}
foreach ($n in $xaml.SelectNodes('//@*[local-name()="Name"]')) { if ($n.Prefix -eq 'x' -and $n.Value -ne 'b') { $ui[$n.Value] = $win.FindName($n.Value) } }

# Regler: Name, Beschriftung, von, bis, Schritt, Anzeige (Faktor und Format)
$fmt = @{}
function Add-Slider($panel, $name, $label, $min, $max, $step, $factor, $format) {
    $row = New-Object Windows.Controls.DockPanel
    $val = New-Object Windows.Controls.TextBlock; [Windows.Controls.DockPanel]::SetDock($val, 'Right')
    $txt = New-Object Windows.Controls.TextBlock; $txt.Text = $label
    [void]$row.Children.Add($val); [void]$row.Children.Add($txt)
    $s = New-Object Windows.Controls.Slider
    $s.Minimum = $min; $s.Maximum = $max; $s.TickFrequency = $step; $s.IsSnapToTickEnabled = $true; $s.SmallChange = $step; $s.LargeChange = $step * 4
    [Windows.Automation.AutomationProperties]::SetName($s, $label)
    [void]$panel.Children.Add($row); [void]$panel.Children.Add($s)
    $ui[$name] = $s; $fmt[$name] = @($val, $factor, $format)
}
function Show-Value($name) { $f = $fmt[$name]; $f[0].Text = $f[2] -f ($ui[$name].Value * $f[1]) }
Add-Slider $ui.ColorSliders 'Sat' 'Saturation'    1    3    0.05 100 '{0:N0} %'
Add-Slider $ui.ColorSliders 'Con' 'Contrast'      0.8  1.4  0.01 100 '{0:N0} %'
Add-Slider $ui.ColorSliders 'Bri' 'Brightness'   -0.1  0.2  0.01 100 '{0:+0;-0;0}'
Add-Slider $ui.ColorSliders 'Coo' 'Blue sky' 0    0.25 0.01 100 '{0:N0}'
Add-Slider $ui.ColorSliders 'Red' 'Less red'   0    0.6  0.05 100 '{0:N0} %'
Add-Slider $ui.CrossSliders 'CSize'    'Size'       2   60 1 1 '{0:N0}'
Add-Slider $ui.CrossSliders 'CThick'   'Thickness'       1   14 1 1 '{0:N0}'
Add-Slider $ui.CrossSliders 'CGap'     'Gap'       0   40 1 1 '{0:N0}'
Add-Slider $ui.CrossSliders 'COutline' 'Black outline' 0 5 1 1 '{0:N0}'
Add-Slider $ui.CrossSliders 'CAlpha'   'Opacity'   0.2 1  0.05 100 '{0:N0} %'
$colorNames = 'Sat','Con','Bri','Coo','Red'
$crossNames = 'CSize','CThick','CGap','COutline','CAlpha'

$script:applied = ''
$script:pidNames = @{}
$script:tick = 0
$script:goneCount = 0
$script:gameSeen = $false
$script:gameOn = $false
$script:failedMode = ''
$script:mode = if ($stretchModes -contains '1440x1080') { '1440x1080' } else { $stretchModes[0] }
$script:shape = 'Plus'
$script:color = '#00FF00'
$script:ready = $false
$shapeNames = @([Crosshair]::Shapes | ForEach-Object { $_[0] })
# Formnamen der deutschen Version, damit alte Einstellungen weiter gelten (gleiche Reihenfolge)
$germanShapes = 'Plus','Kreuz','Kreuz mit Punkt','Punkt','Dicker Punkt','T-Form','T-Form mit Punkt','T umgedreht','X','X offen','X mit Punkt','Stern','Y','Y mit Punkt','Y umgedreht','Seitenstriche','Seitenstriche mit Punkt','Kreis','Kreis mit Punkt','Kreis mit Plus','Kreis mit Kreuz','Doppelkreis','Zielfernrohr','Zielfernrohr mit Punkt','Strichkreis','Vier Bögen','Vier Bögen mit Punkt','Klammern','Klammern mit Punkt','Quadrat','Quadrat mit Punkt','Ecken','Ecken mit Punkt','Ecken mit Plus','Raute','Raute mit Punkt','Dreieck','Dreieck mit Punkt','Pfeil','Doppelpfeil','Pfeil mit Strichen','Herz'
$preview = New-Object Crosshair; $ui.Preview.Content = $preview
$overlay = New-Object CrosshairWindow
$shapeButtons = @{}

function Set-Values($v) { for ($i = 0; $i -lt 5; $i++) { $ui[$colorNames[$i]].Value = $v[$i] } }

# Liefert 'spiel', 'fenster' (dieses Programm) oder ''
function Get-Front {
    $id = [ScreenColor]::ForegroundPid()
    if ($id -eq $PID) { return 'fenster' }
    if (-not $id) { return '' }
    if (-not $script:pidNames.ContainsKey($id)) {
        $p = Get-Process -Id $id -ErrorAction SilentlyContinue
        if (-not $p) { return '' }
        if ($script:pidNames.Count -gt 200) { $script:pidNames.Clear() }
        $script:pidNames[$id] = $p.ProcessName
    }
    if ($script:pidNames[$id] -eq $GameProcess) { return 'spiel' }
    return ''
}

function Update-Effect {
    $front = Get-Front
    $on = $ui.On.IsChecked
    $preview1 = $front -eq 'fenster' -and $ui.PageColor.IsVisible   # beim Einstellen der Farben live zeigen
    $active = $on -and ($ui.Always.IsChecked -or $front -eq 'spiel' -or $preview1)
    $v = if ($active) { @($colorNames | ForEach-Object { $ui[$_].Value }) } else { @(1, 1, 0, 0, 0) }
    $key = ($v | ForEach-Object { '{0:N3}' -f $_ }) -join '|'
    if ($key -ne $script:applied) {
        if ([ScreenColor]::Apply($v[0], $v[1], $v[2], $v[3], $v[4])) { $script:applied = $key } else { $script:applied = '' }
    }
    $ui.Status.Text = if (-not $on) { 'Colors are off' } elseif (-not $script:applied) { 'Windows is not accepting the filter right now' } elseif ($active) { 'Colors are active' } else { 'Colors are waiting for ROB RUN' }
    foreach ($n in $colorNames) { Show-Value $n }

    if ($ui.CrossOn.IsChecked -and ($front -eq 'spiel' -or $ui.CrossAlways.IsChecked)) { $overlay.Place($Normal[0] / $Normal[1]) }
    elseif ($overlay.IsVisible) { $overlay.Hide() }
}

function Update-Cross {
    if (-not $script:ready) { return }
    $c = [Windows.Media.ColorConverter]::ConvertFromString($script:color)
    foreach ($x in $preview, $overlay.Cross) {
        $x.Shape = $script:shape; $x.Size = $ui.CSize.Value; $x.Thick = $ui.CThick.Value; $x.Gap = $ui.CGap.Value
        $x.Outline = $ui.COutline.Value; $x.Opacity = $ui.CAlpha.Value; $x.Color = $c; $x.InvalidateVisual()
    }
    foreach ($n in $crossNames) { Show-Value $n }
    foreach ($k in $shapeButtons.Keys) {
        $b = $shapeButtons[$k]; $b.Content.Color = $c; $b.Content.InvalidateVisual()
        if ($k -eq $script:shape) { $b.BorderBrush = [Windows.Media.Brushes]::White } else { $b.ClearValue([Windows.Controls.Control]::BorderBrushProperty) }
    }
}

function Set-Color([string]$hex) {
    if ($hex -notmatch '^#[0-9A-Fa-f]{6}$') { return }
    $script:color = $hex.ToUpper(); if ($ui.Hex.Text -ne $script:color) { $ui.Hex.Text = $script:color }; Update-Cross
}

# Der Starter (Easy Anti-Cheat) laeuft schon vor dem Spiel. So ist die Aufloesung umgestellt, bevor das Spielfenster aufgeht.
function Test-GameRunning {
    if ([Diagnostics.Process]::GetProcessesByName($GameProcess).Length) { return $true }
    foreach ($p in [Diagnostics.Process]::GetProcessesByName('start_protected_game')) {
        try { if ($p.MainModule.FileName -like "*$GameFolder*") { return $true } } catch { }
    }
    return $false
}

function Restore-Normal {
    $r = [Display]::Restore(); $script:stretchActive = $false; $script:applied = ''
    if ($r -ne 0) { $ui.StretchStatus.Text = "Could not switch back (code $r)." }
}

function Update-Stretch {
    if (Test-GameRunning) { $script:gameOn = $true; $script:gameSeen = $true; $script:goneCount = 0 }
    elseif ($script:gameOn) { if (++$script:goneCount -ge 3) { $script:gameOn = $false } }

    if ($ui.Stretch.IsChecked -and $script:gameOn -and $script:mode) {
        $p = $script:mode -split 'x' | ForEach-Object { [int]$_ }; $c = [Display]::Current()
        if (($c[0] -ne $p[0] -or $c[1] -ne $p[1]) -and $script:failedMode -ne $script:mode) {
            $r = [Display]::Apply($p[0], $p[1], $Normal[2])
            if ($r -ne 0) { $script:failedMode = $script:mode; $ui.StretchStatus.Text = "$($script:mode) was rejected (code $r)."; return }
            $script:applied = ''
        }
        if ($script:failedMode -ne $script:mode) { $script:stretchActive = $true; $ui.StretchStatus.Text = "Stretched is active: $($script:mode)" }
    } else {
        if ($script:stretchActive) { Restore-Normal }
        $ui.StretchStatus.Text = if ($ui.Stretch.IsChecked) { 'Stretched is waiting for ROB RUN' } else { 'Stretched is off' }
    }
    if ($Launch -and $script:gameSeen -and -not $script:gameOn) { $win.Close() }
}

Set-Values $presets['Punchy']
$ui.CSize.Value = 14; $ui.CThick.Value = 4; $ui.CGap.Value = 4; $ui.COutline.Value = 2; $ui.CAlpha.Value = 1
if (Test-Path $SettingsFile) {
    try {
        $s = Get-Content $SettingsFile -Raw | ConvertFrom-Json
        foreach ($n in $colorNames + $crossNames) { if ($null -ne $s.$n) { $ui[$n].Value = [double]$s.$n } }
        foreach ($n in 'Always','Stretch','CrossOn','CrossAlways') { if ($null -ne $s.$n) { $ui[$n].IsChecked = [bool]$s.$n } }
        if ($stretchModes -contains $s.Mode) { $script:mode = $s.Mode }
        $old = [Array]::IndexOf($germanShapes, [string]$s.Shape); if ($old -ge 0) { $s.Shape = $shapeNames[$old] }
        if ($shapeNames -contains $s.Shape) { $script:shape = $s.Shape }
        if ($s.Color -match '^#[0-9A-Fa-f]{6}$') { $script:color = $s.Color }
    } catch { Set-Values $presets['Punchy'] }
}

foreach ($k in $presets.Keys) {
    $b = New-Object Windows.Controls.Button; $b.Content = $k; $b.Tag = $presets[$k]
    $b.Add_Click({ Set-Values $this.Tag; Update-Effect })
    [void]$ui.Presets.Children.Add($b)
}
foreach ($k in $shapeNames) {
    $x = New-Object Crosshair; $x.Shape = $k; $x.Size = 8; $x.Gap = 3; $x.Thick = 2; $x.Outline = 1; $x.Width = 40; $x.Height = 36
    $b = New-Object Windows.Controls.Button; $b.Content = $x; $b.Tag = $k; $b.ToolTip = $k; $b.Width = 46; $b.Height = 40; $b.Margin = '0,0,4,4'; $b.Background = '#3B4350'
    [Windows.Automation.AutomationProperties]::SetName($b, $k)
    $b.Add_Click({ $script:shape = [string]$this.Tag; Update-Cross })
    $shapeButtons[$k] = $b; [void]$ui.ShapeList.Children.Add($b)
}
foreach ($c in @('Green','#00FF00'), @('Cyan','#00FFFF'), @('Yellow','#FFFF00'), @('Pink','#FF00FF'), @('Red','#FF2020'), @('Orange','#FF9900'), @('Blue','#3C82FF'), @('White','#FFFFFF')) {
    $b = New-Object Windows.Controls.Button; $b.Background = $c[1]; $b.Tag = $c[1]; $b.ToolTip = $c[0]; $b.Width = 28; $b.Height = 28
    [Windows.Automation.AutomationProperties]::SetName($b, $c[0])
    $b.Add_Click({ Set-Color ([string]$this.Tag) })
    [void]$ui.Swatches.Children.Add($b)
}
foreach ($m in $stretchModes) {
    $b = New-Object Windows.Controls.RadioButton; $b.Content = $m; $b.GroupName = 'Modes'; $b.IsChecked = ($m -eq $script:mode)
    $b.Add_Click({ $script:mode = [string]$this.Content; $script:failedMode = ''; Update-Stretch })
    [void]$ui.Modes.Children.Add($b)
}
foreach ($n in $colorNames) { $ui[$n].Add_ValueChanged({ Update-Effect }) }
foreach ($n in $crossNames) { $ui[$n].Add_ValueChanged({ Update-Cross }) }
foreach ($n in 'On','Always','CrossOn','CrossAlways') { $ui[$n].Add_Click({ Update-Effect }) }
foreach ($n in 'Color','Cross','Stretch') {
    $ui["Tab$n"].Tag = $n
    $ui["Tab$n"].Add_Checked({ foreach ($q in 'Color','Cross','Stretch') { $ui["Page$q"].Visibility = if ($q -eq $this.Tag) { 'Visible' } else { 'Collapsed' } }; Update-Effect })
}
# Die Seiten sind verschieden hoch: Fenster immer ganz auf dem Bildschirm halten
$win.Add_SizeChanged({
    $a = [Windows.SystemParameters]::WorkArea
    if ($win.Top + $win.ActualHeight -gt $a.Bottom -and $win.WindowState -eq 'Normal') { $win.Top = [Math]::Max($a.Top, $a.Bottom - $win.ActualHeight) }
})
$ui.Hex.Add_TextChanged({ Set-Color $ui.Hex.Text })
$ui.Stretch.Add_Click({ $script:failedMode = ''; Update-Stretch })
$script:ready = $true; Set-Color $script:color

if (-not [ScreenColor]::Start()) { [void][Windows.MessageBox]::Show('The color filter could not be started.', 'Knallfarben'); exit 1 }

# Windows soll sich die normale Aufloesung merken. Laeuft der Desktop noch gestreckt, wird er ohne Spiel zurueckgestellt.
$script:stretchActive = $false
if ($ui.Stretch.IsChecked) {
    if (([Display]::Saved() -join 'x') -ne ($Normal -join 'x')) { [void][Display]::SaveNormal($Normal[0], $Normal[1], $Normal[2]) }
    $c = [Display]::Current(); $script:stretchActive = $stretchModes -contains ('{0}x{1}' -f $c[0], $c[1])
}

$timer = New-Object Windows.Threading.DispatcherTimer
$timer.Interval = [TimeSpan]::FromMilliseconds(400)
$timer.Add_Tick({ Update-Effect; if ($script:tick++ % 3 -eq 0) { Update-Stretch } })
$win.Add_Closing({
    $timer.Stop()
    $out = [ordered]@{}
    foreach ($n in $colorNames + $crossNames) { $out[$n] = [Math]::Round($ui[$n].Value, 3) }
    foreach ($n in 'Always','Stretch','CrossOn','CrossAlways') { $out[$n] = [bool]$ui[$n].IsChecked }
    $out.Mode = $script:mode; $out.Shape = $script:shape; $out.Color = $script:color
    $out | ConvertTo-Json | Set-Content $SettingsFile -Encoding UTF8
    $overlay.Close()
})
try {
    Update-Effect; Update-Stretch; $timer.Start()
    if ($Launch) { Start-Process $SteamUrl; $win.WindowState = 'Minimized' }
    [void]$win.ShowDialog()
}
finally { if ($script:stretchActive) { [void][Display]::Restore() }; [ScreenColor]::Stop(); $mutex.ReleaseMutex() }
