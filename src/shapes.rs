//! Crosshair shapes and a small software renderer, shared by the overlay and the preview.

use serde::{Deserialize, Serialize};

pub struct Shape {
    pub name: &'static str,
    /// D dot, B big dot, Rw ray starting at the gap, Fw full line, Sw ray across the circle, O circle,
    /// o inner circle, p small plus, Aa:b arc, Q square, K corners, V diamond, T triangle,
    /// C arrow, c second arrow, H heart. Angles in degrees: 0 right, 90 down, 180 left, 270 up.
    spec: &'static str,
}

const fn s(name: &'static str, spec: &'static str) -> Shape {
    Shape { name, spec }
}

pub const SHAPES: &[Shape] = &[
    s("Plus", "F0 F90"),
    s("Cross", "R0 R90 R180 R270"),
    s("Cross with dot", "R0 R90 R180 R270 D"),
    s("Dot", "D"),
    s("Big dot", "B"),
    s("T-shape", "R0 R90 R180"),
    s("T-shape with dot", "R0 R90 R180 D"),
    s("T upside down", "R0 R180 R270"),
    s("X", "F45 F135"),
    s("X open", "R45 R135 R225 R315"),
    s("X with dot", "R45 R135 R225 R315 D"),
    s("Star", "R0 R45 R90 R135 R180 R225 R270 R315"),
    s("Y", "R90 R210 R330"),
    s("Y with dot", "R90 R210 R330 D"),
    s("Y upside down", "R270 R30 R150"),
    s("Side lines", "R0 R180"),
    s("Side lines with dot", "R0 R180 D"),
    s("Circle", "O"),
    s("Circle with dot", "O D"),
    s("Circle with plus", "O p"),
    s("Circle with cross", "O R0 R90 R180 R270"),
    s("Double circle", "O o"),
    s("Scope", "O S0 S90 S180 S270"),
    s("Scope with dot", "O S0 S90 S180 S270 D"),
    s("Dashed circle", "A5:40 A50:85 A95:130 A140:175 A185:220 A230:265 A275:310 A320:355"),
    s("Four arcs", "A20:70 A110:160 A200:250 A290:340"),
    s("Four arcs with dot", "A20:70 A110:160 A200:250 A290:340 D"),
    s("Brackets", "A-50:50 A130:230"),
    s("Brackets with dot", "A-50:50 A130:230 D"),
    s("Square", "Q"),
    s("Square with dot", "Q D"),
    s("Corners", "K"),
    s("Corners with dot", "K D"),
    s("Corners with plus", "K p"),
    s("Diamond", "V"),
    s("Diamond with dot", "V D"),
    s("Triangle", "T"),
    s("Triangle with dot", "T D"),
    s("Arrow", "C"),
    s("Double arrow", "C c"),
    s("Arrow with lines", "C R0 R180"),
    s("Heart", "H"),
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cross {
    pub shape: String,
    pub color: [u8; 3],
    pub size: f32,
    pub thick: f32,
    pub gap: f32,
    pub outline: f32,
    pub opacity: f32,
}

impl Default for Cross {
    fn default() -> Self {
        Self { shape: "Plus".into(), color: [0, 255, 0], size: 14.0, thick: 4.0, gap: 4.0, outline: 2.0, opacity: 1.0 }
    }
}

type P = (f32, f32);

enum Prim {
    Bar { center: P, dir: P, half: f32 },
    Disc(f32),
    Ring(f32),
    Arc { mid: f32, half: f32, radius: f32 },
    /// Outline of a regular polygon: number of edges, angle of the first edge normal, distance of the edges
    Poly { edges: u32, first: f32, inner: f32 },
    Heart(f32),
}

fn at(deg: f32, r: f32) -> P {
    let a = deg.to_radians();
    (r * a.cos(), r * a.sin())
}

/// Straight line from a to b, made longer by `ext` at b (closes the joint where two lines meet at 90 degrees)
fn bar(a: P, b: P, ext: f32) -> Prim {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt().max(0.001);
    let dir = (dx / len, dy / len);
    let end = (b.0 + dir.0 * ext, b.1 + dir.1 * ext);
    Prim::Bar { center: ((a.0 + end.0) / 2.0, (a.1 + end.1) / 2.0), dir, half: (len + ext) / 2.0 }
}

fn arrow(out: &mut Vec<Prim>, arm: f32, y: f32, thick: f32) {
    out.push(bar((-arm, y + arm), (0.0, y), thick / 2.0));
    out.push(bar((arm, y + arm), (0.0, y), thick / 2.0));
}

fn build(c: &Cross) -> Vec<Prim> {
    let spec = SHAPES.iter().find(|s| s.name == c.shape).map_or(SHAPES[0].spec, |s| s.spec);
    let r = (c.gap + c.size).max(1.0);
    let mut out = Vec::new();
    for token in spec.split(' ') {
        let (kind, rest) = token.split_at(1);
        let angle = rest.parse::<f32>().unwrap_or(0.0);
        match kind {
            "D" => out.push(Prim::Disc((c.thick / 2.0).max(1.0))),
            "B" => out.push(Prim::Disc(c.size / 2.0)),
            "R" => out.push(bar(at(angle, c.gap), at(angle, r), 0.0)),
            "F" => out.push(bar(at(angle + 180.0, c.size), at(angle, c.size), 0.0)),
            "S" => out.push(bar(at(angle, r * 0.75), at(angle, r * 1.4), 0.0)),
            "O" => out.push(Prim::Ring(r)),
            "o" => out.push(Prim::Ring(r * 0.45)),
            "p" => {
                out.push(bar((-r * 0.4, 0.0), (r * 0.4, 0.0), 0.0));
                out.push(bar((0.0, -r * 0.4), (0.0, r * 0.4), 0.0));
            }
            "A" => {
                if let Some((a, b)) = rest.split_once(':') {
                    let (a, b) = (a.parse::<f32>().unwrap_or(0.0), b.parse::<f32>().unwrap_or(0.0));
                    out.push(Prim::Arc { mid: (a + b) / 2.0, half: (b - a) / 2.0, radius: r });
                }
            }
            "Q" => out.push(Prim::Poly { edges: 4, first: 0.0, inner: r }),
            "V" => out.push(Prim::Poly { edges: 4, first: 45.0, inner: r * std::f32::consts::FRAC_1_SQRT_2 }),
            "T" => out.push(Prim::Poly { edges: 3, first: 90.0, inner: r / 2.0 }),
            "K" => {
                for x in [-1.0, 1.0] {
                    for y in [-1.0, 1.0] {
                        out.push(bar((x * r * 0.45, y * r), (x * r, y * r), c.thick / 2.0));
                        out.push(bar((x * r, y * r * 0.45), (x * r, y * r), c.thick / 2.0));
                    }
                }
            }
            "C" => arrow(&mut out, c.size * 0.8, 0.0, c.thick),
            "c" => arrow(&mut out, c.size * 0.8, c.gap + c.thick, c.thick),
            "H" => out.push(Prim::Heart(c.size * 1.7)),
            _ => {}
        }
    }
    out
}

/// Signed distance to the shape: negative inside, positive outside. Corners stay sharp.
fn distance(prim: &Prim, thick: f32, (x, y): P) -> f32 {
    let half_t = thick / 2.0;
    let len = (x * x + y * y).sqrt();
    match *prim {
        Prim::Bar { center, dir, half } => {
            let (dx, dy) = (x - center.0, y - center.1);
            let along = (dx * dir.0 + dy * dir.1).abs() - half;
            let across = (dx * dir.1 - dy * dir.0).abs() - half_t;
            along.max(across)
        }
        Prim::Disc(r) => len - r,
        Prim::Ring(r) => (len - r).abs() - half_t,
        Prim::Arc { mid, half, radius } => {
            let (sin, cos) = mid.to_radians().sin_cos();
            let (qx, qy) = (x * cos + y * sin, (y * cos - x * sin).abs());
            let (hs, hc) = half.to_radians().sin_cos();
            ((len - radius).abs() - half_t).max(qy * hc - qx * hs)
        }
        Prim::Poly { edges, first, inner } => {
            let d = (0..edges)
                .map(|i| {
                    let n = at(first + 360.0 / edges as f32 * i as f32, 1.0);
                    x * n.0 + y * n.1 - inner
                })
                .fold(f32::MIN, f32::max);
            d.abs() - half_t
        }
        Prim::Heart(scale) => {
            let (px, py) = ((x / scale).abs(), 0.55 - y / scale);
            let dist = |ax: f32, ay: f32| ((px - ax).powi(2) + (py - ay).powi(2)).sqrt();
            let d = if px + py > 1.0 {
                dist(0.25, 0.75) - std::f32::consts::SQRT_2 / 4.0
            } else {
                let m = 0.5 * (px + py).max(0.0);
                dist(0.0, 1.0).min(dist(m, m)) * if px < py { -1.0 } else { 1.0 }
            };
            d * scale
        }
    }
}

/// Draws the crosshair into the middle of a transparent image (RGBA, premultiplied alpha).
/// `scale_x` below 1 makes it narrower, so it looks right once the monitor stretches the picture.
pub fn render(c: &Cross, width: usize, height: usize, scale_x: f32) -> Vec<u8> {
    const SUB: usize = 4;
    const SAMPLES: f32 = (SUB * SUB) as f32;
    let prims = build(c);
    let reach = (c.gap + c.size) * 1.5 + c.thick + c.outline + 2.0;
    // An odd thickness would otherwise fall between two pixels
    let odd = if scale_x == 1.0 && c.thick as i32 % 2 == 1 { 0.5 } else { 0.0 };
    let (cx, cy) = ((width / 2) as f32 + odd, (height / 2) as f32 + odd);
    let mut out = vec![0u8; width * height * 4];
    for py in 0..height {
        for px in 0..width {
            if (px as f32 + 0.5 - cx).abs() > reach || (py as f32 + 0.5 - cy).abs() > reach {
                continue;
            }
            let (mut fill, mut any) = (0.0f32, 0.0f32);
            for i in 0..SUB * SUB {
                let sx = px as f32 + ((i % SUB) as f32 + 0.5) / SUB as f32;
                let sy = py as f32 + ((i / SUB) as f32 + 0.5) / SUB as f32;
                let p = ((sx - cx) / scale_x, sy - cy);
                let d = prims.iter().map(|q| distance(q, c.thick, p)).fold(f32::MAX, f32::min);
                if d <= 0.0 {
                    fill += 1.0;
                }
                if d <= c.outline.max(0.0) {
                    any += 1.0;
                }
            }
            let o = (py * width + px) * 4;
            for k in 0..3 {
                out[o + k] = (c.color[k] as f32 * fill / SAMPLES * c.opacity).round() as u8;
            }
            out[o + 3] = (255.0 * any / SAMPLES * c.opacity).round() as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(img: &[u8], w: usize) -> (usize, usize, usize, usize) {
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        for (i, p) in img.chunks(4).enumerate() {
            if p[3] > 0 {
                let (x, y) = (i % w, i / w);
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            }
        }
        (x0, y0, x1, y1)
    }

    #[test]
    fn names_are_unique() {
        let mut names: Vec<_> = SHAPES.iter().map(|s| s.name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 42);
    }

    #[test]
    fn every_shape_fits_at_maximum_size() {
        for s in SHAPES {
            let c = Cross { shape: s.name.into(), size: 60.0, gap: 40.0, thick: 14.0, outline: 5.0, ..Default::default() };
            let (x0, y0, x1, y1) = bounds(&render(&c, 340, 340, 1.0), 340);
            assert!(x0 > 0 && y0 > 0 && x1 < 339 && y1 < 339, "{} touches the border", s.name);
        }
    }

    #[test]
    fn plus_is_exactly_centered_and_crisp() {
        let c = Cross { outline: 0.0, ..Default::default() };
        let img = render(&c, 64, 64, 1.0);
        assert_eq!(bounds(&img, 64), (18, 18, 45, 45));
        assert!(img.chunks(4).all(|p| p[3] == 0 || p[3] == 255), "edges must sit on whole pixels");
    }

    #[test]
    fn stretched_correction_makes_it_narrower() {
        let c = Cross { shape: "Circle".into(), size: 40.0, ..Default::default() };
        let (x0, y0, x1, y1) = bounds(&render(&c, 200, 200, 0.75), 200);
        let ratio = (x1 - x0 + 1) as f32 / (y1 - y0 + 1) as f32;
        assert!((ratio - 0.75).abs() < 0.03, "ratio {ratio}");
    }

    #[test]
    fn colors_never_exceed_alpha() {
        let c = Cross { shape: "Heart".into(), color: [255, 255, 255], opacity: 0.5, ..Default::default() };
        assert!(render(&c, 80, 80, 1.0).chunks(4).all(|p| p[0] <= p[3] && p[1] <= p[3] && p[2] <= p[3]));
    }

    /// Writes all shapes to target/shapes.bmp so that they can be checked by eye
    #[test]
    fn contact_sheet() {
        const CELL: usize = 64;
        let (w, h) = (CELL * 7, CELL * 6);
        let mut px = vec![0u8; w * h * 3];
        for (i, s) in SHAPES.iter().enumerate() {
            let img = render(&Cross { shape: s.name.into(), size: 12.0, ..Default::default() }, CELL, CELL, 1.0);
            for (j, p) in img.chunks(4).enumerate() {
                let (x, y) = (i % 7 * CELL + j % CELL, i / 7 * CELL + j / CELL);
                let o = ((h - 1 - y) * w + x) * 3; // BMP is stored bottom-up as BGR
                for (k, bg) in [74u32, 122, 90].into_iter().enumerate() {
                    px[o + k] = (p[2 - k] as u32 + bg * (255 - p[3] as u32) / 255) as u8;
                }
            }
        }
        let mut f = b"BM".to_vec();
        for v in [54 + px.len() as u32, 0, 54, 40, w as u32, h as u32, 1 | 24 << 16, 0, px.len() as u32, 0, 0, 0, 0] {
            f.extend(v.to_le_bytes());
        }
        f.extend(px);
        std::fs::create_dir_all("target").unwrap();
        std::fs::write("target/shapes.bmp", f).unwrap();
    }
}
