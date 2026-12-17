// Crosshair: Formen und ein durchklickbares Fenster, das sie in der Bildschirmmitte zeigt.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;

public class Crosshair : FrameworkElement
{
    // Bausteine: D Punkt, B dicker Punkt, Rw Strahl ab Luecke, Fw Linie durch die Mitte, Sw Strahl ausserhalb des Kreises,
    // O Kreis, o innerer Kreis, p kleines Plus, Aa:b Bogen, Q Quadrat, K Ecken, V Raute, T Dreieck, C Pfeil, c zweiter Pfeil, H Herz
    // w, a, b sind Winkel in Grad: 0 rechts, 90 unten, 180 links, 270 oben
    public static readonly string[][] Shapes = {
        new[] { "Plus", "F0 F90" },                          new[] { "Cross", "R0 R90 R180 R270" },
        new[] { "Cross with dot", "R0 R90 R180 R270 D" },   new[] { "Dot", "D" },
        new[] { "Big dot", "B" },                       new[] { "T-shape", "R0 R90 R180" },
        new[] { "T-shape with dot", "R0 R90 R180 D" },       new[] { "T upside down", "R0 R180 R270" },
        new[] { "X", "F45 F135" },                           new[] { "X open", "R45 R135 R225 R315" },
        new[] { "X with dot", "R45 R135 R225 R315 D" },     new[] { "Star", "R0 R45 R90 R135 R180 R225 R270 R315" },
        new[] { "Y", "R90 R210 R330" },                      new[] { "Y with dot", "R90 R210 R330 D" },
        new[] { "Y upside down", "R270 R30 R150" },            new[] { "Side lines", "R0 R180" },
        new[] { "Side lines with dot", "R0 R180 D" },    new[] { "Circle", "O" },
        new[] { "Circle with dot", "O D" },                  new[] { "Circle with plus", "O p" },
        new[] { "Circle with cross", "O R0 R90 R180 R270" },   new[] { "Double circle", "O o" },
        new[] { "Scope", "O S0 S90 S180 S270" },      new[] { "Scope with dot", "O S0 S90 S180 S270 D" },
        new[] { "Dashed circle", "A5:40 A50:85 A95:130 A140:175 A185:220 A230:265 A275:310 A320:355" },
        new[] { "Four arcs", "A20:70 A110:160 A200:250 A290:340" },
        new[] { "Four arcs with dot", "A20:70 A110:160 A200:250 A290:340 D" },
        new[] { "Brackets", "A-50:50 A130:230" },            new[] { "Brackets with dot", "A-50:50 A130:230 D" },
        new[] { "Square", "Q" },                            new[] { "Square with dot", "Q D" },
        new[] { "Corners", "K" },                              new[] { "Corners with dot", "K D" },
        new[] { "Corners with plus", "K p" },                   new[] { "Diamond", "V" },
        new[] { "Diamond with dot", "V D" },                  new[] { "Triangle", "T" },
        new[] { "Triangle with dot", "T D" },                new[] { "Arrow", "C" },
        new[] { "Double arrow", "C c" },                      new[] { "Arrow with lines", "C R0 R180" },
        new[] { "Heart", "H" }
    };

    public string Shape = "Plus";
    public double Size = 12, Gap = 4, Thick = 4, Outline = 2;
    public double ScaleX = 1;                // gleicht Stretched aus, damit die Form nicht breitgezogen wird
    public Color Color = Colors.Lime;

    static Point At(double deg, double r) { double a = deg * Math.PI / 180; return new Point(r * Math.Cos(a), r * Math.Sin(a)); }
    static Geometry Poly(bool closed, params Point[] p)
    {
        var f = new PathFigure { StartPoint = p[0], IsClosed = closed, IsFilled = false };
        for (int i = 1; i < p.Length; i++) f.Segments.Add(new LineSegment(p[i], true));
        return new PathGeometry(new[] { f });
    }
    static Geometry Arc(double a, double b, double r)
    {
        var f = new PathFigure { StartPoint = At(a, r), IsFilled = false };
        f.Segments.Add(new ArcSegment(At(b, r), new System.Windows.Size(r, r), 0, b - a > 180, SweepDirection.Clockwise, true));
        return new PathGeometry(new[] { f });
    }
    static double Num(string s) { return double.Parse(s, CultureInfo.InvariantCulture); }

    Geometry Build()
    {
        string spec = "F0 F90";
        foreach (var s in Shapes) if (s[0] == Shape) spec = s[1];
        double r = Math.Max(1, Gap + Size), dot = Math.Max(1, Thick * 0.5);
        var lines = new List<Geometry>(); var fills = new List<Geometry>(); var o = new Point(0, 0);
        foreach (var t in spec.Split(' '))
        {
            string v = t.Substring(1);
            switch (t[0])
            {
                case 'D': fills.Add(new EllipseGeometry(o, dot, dot)); break;
                case 'B': fills.Add(new EllipseGeometry(o, Size / 2, Size / 2)); break;
                case 'R': lines.Add(new LineGeometry(At(Num(v), Gap), At(Num(v), r))); break;
                case 'F': lines.Add(new LineGeometry(At(Num(v) + 180, Size), At(Num(v), Size))); break;
                case 'S': lines.Add(new LineGeometry(At(Num(v), r * 0.75), At(Num(v), r * 1.4))); break;
                case 'O': lines.Add(new EllipseGeometry(o, r, r)); break;
                case 'o': lines.Add(new EllipseGeometry(o, r * 0.45, r * 0.45)); break;
                case 'p': lines.Add(new LineGeometry(new Point(-r * 0.4, 0), new Point(r * 0.4, 0)));
                          lines.Add(new LineGeometry(new Point(0, -r * 0.4), new Point(0, r * 0.4))); break;
                case 'A': var ab = v.Split(':'); lines.Add(Arc(Num(ab[0]), Num(ab[1]), r)); break;
                case 'Q': lines.Add(new RectangleGeometry(new Rect(-r, -r, 2 * r, 2 * r))); break;
                case 'K': double k = r * 0.45;
                          foreach (int x in new[] { -1, 1 }) foreach (int y in new[] { -1, 1 })
                              lines.Add(Poly(false, new Point(x * k, y * r), new Point(x * r, y * r), new Point(x * r, y * k)));
                          break;
                case 'V': lines.Add(Poly(true, At(0, r), At(90, r), At(180, r), At(270, r))); break;
                case 'T': lines.Add(Poly(true, At(270, r), At(30, r), At(150, r))); break;
                case 'C': lines.Add(Poly(false, new Point(-Size * 0.8, Size * 0.8), o, new Point(Size * 0.8, Size * 0.8))); break;
                case 'c': double d = Gap + Thick;
                          lines.Add(Poly(false, new Point(-Size * 0.8, Size * 0.8 + d), new Point(0, d), new Point(Size * 0.8, Size * 0.8 + d))); break;
                case 'H': var h = Geometry.Parse("M0,0.9 C-1.5,-0.1 -0.8,-1.1 0,-0.4 C0.8,-1.1 1.5,-0.1 0,0.9 Z").Clone();
                          h.Transform = new ScaleTransform(Size, Size); fills.Add(h); break;
            }
        }
        var pen = new Pen(Brushes.Black, Thick); Geometry all = Geometry.Empty;
        foreach (var l in lines) all = Geometry.Combine(all, l.GetWidenedPathGeometry(pen), GeometryCombineMode.Union, null);
        foreach (var f in fills) all = Geometry.Combine(all, f, GeometryCombineMode.Union, null);
        return all;
    }

    protected override void OnRender(DrawingContext dc)
    {
        double odd = ScaleX == 1 && (int)Thick % 2 == 1 ? 0.5 : 0;   // ungerade Dicke liegt sonst zwischen zwei Pixeln
        dc.PushTransform(new TranslateTransform(Math.Round(ActualWidth / 2) + odd, Math.Round(ActualHeight / 2) + odd));
        dc.PushTransform(new ScaleTransform(ScaleX, 1));
        var g = Build();
        if (Outline > 0) dc.DrawGeometry(null, new Pen(Brushes.Black, Outline * 2) { LineJoin = PenLineJoin.Miter }, g);
        dc.DrawGeometry(new SolidColorBrush(Color), null, g);
        dc.Pop(); dc.Pop();
    }
}

public class CrosshairWindow : Window
{
    [DllImport("user32.dll")] static extern int GetWindowLong(IntPtr h, int i);
    [DllImport("user32.dll")] static extern int SetWindowLong(IntPtr h, int i, int v);
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int w, int hh, uint f);
    public readonly Crosshair Cross = new Crosshair();

    public CrosshairWindow()
    {
        Title = "Crosshair"; WindowStyle = WindowStyle.None; ResizeMode = ResizeMode.NoResize; AllowsTransparency = true;
        Background = Brushes.Transparent; Topmost = true; ShowInTaskbar = false; ShowActivated = false; IsHitTestVisible = false;
        WindowStartupLocation = WindowStartupLocation.Manual; Width = Height = 320; Content = Cross;
    }
    protected override void OnSourceInitialized(EventArgs e)
    {
        base.OnSourceInitialized(e);
        var h = new WindowInteropHelper(this).Handle;
        SetWindowLong(h, -20, GetWindowLong(h, -20) | 0x20 | 0x80 | 0x08000000);   // durchklickbar, nicht in Alt+Tab, nie im Fokus
    }
    // Zeigt das Crosshair in der Mitte des Hauptmonitors. nativeAspect: Seitenverhaeltnis des Monitors ohne Stretched
    public void Place(double nativeAspect)
    {
        double w = SystemParameters.PrimaryScreenWidth, hh = SystemParameters.PrimaryScreenHeight;
        double s = Math.Round(w / hh / nativeAspect, 3); if (Math.Abs(s - 1) < 0.02) s = 1;
        if (s != Cross.ScaleX) { Cross.ScaleX = s; Cross.InvalidateVisual(); }
        Left = (w - Width) / 2; Top = (hh - Height) / 2;
        if (!IsVisible) Show();
        SetWindowPos(new WindowInteropHelper(this).Handle, new IntPtr(-1), 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0010);   // ueber dem Spiel halten
    }
}
