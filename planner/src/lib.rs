//! A piece of furniture described by a few numbers: how it is drawn, which boards it needs and how it is told in one
//! message. The generator draws the first version into the page; the browser runs the same code while someone edits.

use std::fmt::Write;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Placard,
    Biblioteca,
    Cocina,
}
impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Placard, Kind::Biblioteca, Kind::Cocina];
    pub fn key(self) -> &'static str {
        ["placard", "biblioteca", "cocina"][self as usize]
    }
    pub fn label(self) -> &'static str {
        ["Placard", "Biblioteca", "Cocina"][self as usize]
    }
    /// What a module can hold, in the order a click walks through.
    pub fn fills(self) -> &'static [Fill] {
        match self {
            Kind::Placard => &[Fill::Hang, Fill::Shelves, Fill::Drawers, Fill::Doors],
            Kind::Biblioteca => &[Fill::Shelves, Fill::Doors, Fill::Drawers, Fill::Open],
            Kind::Cocina => &[Fill::Doors, Fill::Drawers, Fill::Oven, Fill::Open],
        }
    }
    /// (min, max, first value) in cm of width, height and depth.
    pub fn limits(self) -> [(u32, u32, u32); 3] {
        match self {
            Kind::Placard => [(60, 600, 240), (120, 300, 250), (40, 80, 60)],
            Kind::Biblioteca => [(40, 600, 280), (60, 300, 230), (20, 50, 30)],
            Kind::Cocina => [(60, 600, 320), (80, 300, 230), (50, 80, 60)],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fill {
    Hang,
    Shelves,
    Drawers,
    Doors,
    Oven,
    Open,
}
impl Fill {
    const ALL: [Fill; 6] = [Fill::Hang, Fill::Shelves, Fill::Drawers, Fill::Doors, Fill::Oven, Fill::Open];
    fn letter(self) -> char {
        ['c', 'e', 'j', 'p', 'h', 'v'][self as usize]
    }
    pub fn label(self) -> &'static str {
        ["para colgar", "estantes", "cajones", "puertas", "horno", "abierto"][self as usize]
    }
}

pub struct Wood {
    pub name: &'static str,
    pub note: &'static str,
    pub base: &'static str,
    pub grain: &'static str,
    /// Printed board without a real grain.
    pub flat: bool,
}
pub const WOODS: [Wood; 5] = [
    Wood { name: "Roble", note: "Veta marcada y muy estable. Frentes de cocina y mesas.", base: "#c39a68", grain: "#6a4524", flat: false },
    Wood { name: "Petiribí", note: "Nativa del litoral, tono miel oscuro. Bibliotecas y muebles de living.", base: "#a06a42", grain: "#5c3a22", flat: false },
    Wood { name: "Guatambú", note: "Clara y pareja, de Misiones. Placares, vestidores e interiores.", base: "#e2cf9f", grain: "#a2844a", flat: false },
    Wood { name: "Paraíso", note: "Rojiza y liviana. Puertas, sillas y piezas especiales.", base: "#b67b4f", grain: "#77462a", flat: false },
    Wood { name: "Melamina", note: "Resistente y fácil de limpiar. Interiores y muebles de uso diario.", base: "#d9d2c4", grain: "#bdb4a3", flat: true },
];

pub const MAX_MODULES: usize = 8;
/// Board thickness in mm.
const T: u32 = 18;
/// Kick board in mm.
const PLINTH: u32 = 80;
/// Kitchen: worktop height and the free space above it, in mm.
const TOP: u32 = 900;
const SPLASH: u32 = 600;
/// A standard board, in mm.
const SHEET: (u32, u32) = (2600, 1830);

#[derive(Clone, PartialEq, Debug)]
pub struct Design {
    pub kind: Kind,
    /// cm
    pub w: u32,
    pub h: u32,
    pub d: u32,
    pub wood: usize,
    pub fills: Vec<Fill>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Piece {
    pub name: &'static str,
    pub qty: u32,
    /// mm
    pub a: u32,
    pub b: u32,
}

impl Design {
    pub fn new(kind: Kind) -> Design {
        let l = kind.limits();
        let mut d = Design { kind, w: l[0].2, h: l[1].2, d: l[2].2, wood: [2, 1, 0][kind as usize], fills: vec![] };
        d.set_modules(d.advised());
        d
    }
    /// Modules of 60 to 90 cm carry their load without bending.
    pub fn advised(&self) -> usize {
        (self.w as usize).div_ceil(85).clamp(1, MAX_MODULES)
    }
    /// How many modules fit without getting narrower than 30 cm.
    pub fn most(&self) -> usize {
        (self.w as usize / 30).clamp(1, MAX_MODULES)
    }
    pub fn set_modules(&mut self, n: usize) {
        let n = n.clamp(1, self.most());
        let all = self.kind.fills();
        while self.fills.len() < n {
            self.fills.push(all[self.fills.len() % if self.kind == Kind::Biblioteca { 2 } else { 3 }]);
        }
        self.fills.truncate(n);
    }
    pub fn set_size(&mut self, w: u32, h: u32, d: u32) {
        let l = self.kind.limits();
        self.w = w.clamp(l[0].0, l[0].1);
        self.h = h.clamp(l[1].0, l[1].1);
        self.d = d.clamp(l[2].0, l[2].1);
        self.set_modules(self.fills.len());
    }
    pub fn cycle(&mut self, i: usize) {
        let all = self.kind.fills();
        if let Some(f) = self.fills.get_mut(i) {
            *f = all[(all.iter().position(|x| x == f).unwrap_or(0) + 1) % all.len()];
        }
    }
    /// Short form for links: `placard-240-250-60-2-cej`.
    pub fn code(&self) -> String {
        let f: String = self.fills.iter().map(|f| f.letter()).collect();
        format!("{}-{}-{}-{}-{}-{f}", self.kind.key(), self.w, self.h, self.d, self.wood)
    }
    pub fn parse(s: &str) -> Option<Design> {
        let v: Vec<&str> = s.split('-').collect();
        let [k, w, h, d, wood, f] = v[..] else { return None };
        let kind = Kind::ALL.into_iter().find(|x| x.key() == k)?;
        let fills: Vec<Fill> = f.chars().map(|c| Fill::ALL.into_iter().find(|x| x.letter() == c && kind.fills().contains(x))).collect::<Option<_>>()?;
        if fills.is_empty() || fills.len() > MAX_MODULES {
            return None;
        }
        let mut x = Design { kind, w: 0, h: 0, d: 0, wood: wood.parse().ok().filter(|w| *w < WOODS.len())?, fills };
        x.set_size(w.parse().ok()?, h.parse().ok()?, d.parse().ok()?);
        Some(x)
    }
    fn has_upper(&self) -> bool {
        self.kind == Kind::Cocina && self.h * 10 >= TOP + SPLASH + 300
    }
    /// Clear width inside each module in mm; the odd millimetres go to the first ones.
    pub fn clear(&self) -> Vec<u32> {
        let n = self.fills.len() as u32;
        let free = self.w * 10 - (n + 1) * T;
        (0..n).map(|i| free / n + u32::from(i < free % n)).collect()
    }
    fn shelves(clear_h: u32) -> u32 {
        (clear_h / 340).max(1)
    }

    pub fn pieces(&self) -> Vec<Piece> {
        let (w, h, d) = (self.w * 10, self.h * 10, self.d * 10);
        let n = self.fills.len() as u32;
        let clear = self.clear();
        let mut out: Vec<Piece> = vec![];
        let mut add = |name, qty, a, b| {
            if qty == 0 {
                return;
            }
            match out.iter_mut().find(|p| p.name == name && p.a == a && p.b == b) {
                Some(p) => p.qty += qty,
                None => out.push(Piece { name, qty, a, b }),
            }
        };
        let body = |add: &mut dyn FnMut(&'static str, u32, u32, u32), height: u32, d: u32, plinth: u32, fills: &[Fill]| {
            let inner = height - plinth - 2 * T;
            add("Lateral", 2, height, d);
            add("Divisor", n - 1, inner, d);
            add("Base y techo", 2, w - 2 * T, d);
            if plinth > 0 {
                add("Zócalo", 1, w - 2 * T, plinth);
            }
            for (f, c) in fills.iter().zip(&clear) {
                let k = Self::shelves(inner);
                match f {
                    Fill::Hang => add("Estante", 1, *c, d - 20),
                    Fill::Shelves => add("Estante", k, *c, d - 20),
                    Fill::Drawers => {
                        let (m, front) = drawers(inner);
                        add("Frente de cajón", m, *c - 6, front - 4);
                        add("Lateral de cajón", 2 * m, d - 60, front - 60);
                        add("Contrafrente de cajón", 2 * m, *c - 62, front - 60);
                        add("Estante", Self::shelves(inner - m * front).min(k), *c, d - 20);
                    }
                    Fill::Doors => {
                        add("Estante", k, *c, d - 20);
                        let leaves = if *c > 500 { 2 } else { 1 };
                        add("Puerta", leaves, inner - 4, (*c + T) / leaves - 4);
                    }
                    Fill::Oven => add("Apoyo de horno", 1, *c, d - 20),
                    Fill::Open => {}
                }
            }
        };
        if self.kind == Kind::Cocina {
            let low = h.min(TOP) - 40;
            body(&mut add, low, d, 100, &self.fills);
            add("Mesada (aparte)", 1, w, d + 20);
            if self.has_upper() {
                body(&mut add, h - TOP - SPLASH, 350.min(d), 0, &vec![Fill::Doors; n as usize]);
            }
        } else {
            body(&mut add, h, d, PLINTH, &self.fills);
        }
        out
    }
    /// Square metres of 18 mm board.
    pub fn area(&self) -> f64 {
        self.pieces().iter().filter(|p| !p.name.starts_with("Mesada")).map(|p| f64::from(p.qty) * f64::from(p.a) * f64::from(p.b) / 1e6).sum()
    }
    /// Boards to buy, with 15 % lost in cuts.
    pub fn sheets(&self) -> u32 {
        (self.area() * 1.15 / (f64::from(SHEET.0) * f64::from(SHEET.1) / 1e6)).ceil() as u32
    }
    /// Something worth knowing about these measures.
    pub fn advice(&self) -> Option<String> {
        let c = self.clear()[0];
        if c > 1000 {
            Some(format!("Módulos de {} cm: un estante tan largo se curva con el peso. Conviene dividir en {}.", c / 10, self.advised()))
        } else if self.kind == Kind::Placard && self.d < 55 && self.fills.contains(&Fill::Hang) {
            Some("Con menos de 55 cm de profundidad las perchas no entran de frente.".into())
        } else if self.kind != Kind::Cocina && self.h > 260 {
            Some("Más de 2,60 m de alto: lo resolvemos en dos cuerpos para poder entrarlo y armarlo.".into())
        } else {
            None
        }
    }
    pub fn summary(&self) -> String {
        let mut parts: Vec<(Fill, usize)> = vec![];
        for f in &self.fills {
            match parts.iter_mut().find(|p| p.0 == *f) {
                Some(p) => p.1 += 1,
                None => parts.push((*f, 1)),
            }
        }
        let l: Vec<String> = parts.iter().map(|(f, n)| if *n > 1 { format!("{n} con {}", f.label()) } else { format!("1 con {}", f.label()) }).collect();
        let l = l.join(", ").replace("con para", "para").replace("con abierto", "abierto").replace("con horno", "para horno");
        let n = self.fills.len();
        format!("{} de {} × {} × {} cm en {}, {n} módulo{}: {l}", self.kind.label(), self.w, self.h, self.d, WOODS[self.wood].name, if n == 1 { "" } else { "s" })
    }

    /// The parts as a table, in mm.
    pub fn parts_html(&self) -> String {
        let mut s = String::from("<table><thead><tr><th>Pieza</th><th>Cant.</th><th>Medida (mm)</th></tr></thead><tbody>");
        for p in self.pieces() {
            let _ = write!(s, "<tr><td>{}</td><td>{}</td><td>{} × {}</td></tr>", p.name, p.qty, p.a, p.b);
        }
        let n = self.sheets();
        let _ = write!(s, "</tbody></table><p>{} m² de placa de 18 mm, {n} placa{} de 2,60 × 1,83 m. Es una cuenta aproximada, sin fondos ni herrajes; la definitiva sale de la medición.</p>", num(self.area()), if n == 1 { "" } else { "s" });
        s
    }

    /// Front view with its dimension lines. Every module is a button (`data-m`).
    pub fn svg(&self) -> String {
        let (w, h) = (self.w as f64, self.h as f64);
        let wood = &WOODS[self.wood];
        // lines and letters keep their size on screen however large the furniture is
        let k = (w.max(h * 1.15) / 260.0).max(0.25);
        let (l, r, t, b) = (10.0 * k, 34.0 * k, 26.0 * k, 24.0 * k);
        let mut s = String::with_capacity(8192);
        let _ = write!(
            s,
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{:.1} {:.1} {:.1} {:.1}" role="group" aria-label="{}" font-family="Archivo, Arial, sans-serif"><defs><linearGradient id="in" x2="0" y2="1"><stop stop-color="#2a1f18" stop-opacity=".55"/><stop offset="1" stop-color="#2a1f18" stop-opacity=".34"/></linearGradient></defs>"##,
            -l, -t, w + l + r, h + t + b, self.summary()
        );
        let mut p = Pen { s: &mut s, wood, k, seed: 7 };
        let clear = self.clear();
        let mm = |v: u32| v as f64 / 10.0;
        let th = mm(T);
        if self.kind == Kind::Cocina {
            let low = h.min(mm(TOP));
            p.body(0.0, h - low + 4.0, w, low - 4.0, 10.0, &clear, &self.fills, true);
            p.rect(-1.0, h - low, w + 2.0, 4.0, "#efe9dd");
            if self.has_upper() {
                p.body(0.0, 0.0, w, h - mm(TOP + SPLASH), 0.0, &clear, &vec![Fill::Doors; self.fills.len()], false);
            }
        } else {
            p.body(0.0, 0.0, w, h, mm(PLINTH), &clear, &self.fills, true);
        }
        p.line(-l * 0.6, h, w + l * 0.6, h, "#2a1f18", 1.0);
        // dimensions
        p.dim(0.0, -15.0 * k, w, false, &format!("{} cm", self.w));
        p.dim(w + 20.0 * k, 0.0, h, true, &format!("{} cm", self.h));
        let mut x = th;
        for c in &clear {
            let c = mm(*c);
            p.dim(x, h + 13.0 * k, c, false, &num(c));
            x += c + th;
        }
        s.push_str("</svg>");
        s
    }
}

/// (how many, height of each front) in mm
fn drawers(inner: u32) -> (u32, u32) {
    let zone = inner.min(800);
    let m = (zone / 190).max(1);
    (m, zone / m)
}
/// 57.3 → "57,3"
pub fn num(v: f64) -> String {
    let s = format!("{v:.1}");
    s.strip_suffix(".0").map_or_else(|| s.replace('.', ","), str::to_owned)
}

struct Pen<'a> {
    s: &'a mut String,
    wood: &'a Wood,
    k: f64,
    seed: u32,
}
impl Pen<'_> {
    fn rnd(&mut self) -> f64 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(self.seed >> 8) / f64::from(1u32 << 24)
    }
    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, fill: &str) {
        let _ = write!(self.s, r##"<rect x="{x:.2}" y="{y:.2}" width="{:.2}" height="{:.2}" fill="{fill}" stroke="#2a1f18" stroke-width="{:.2}"/>"##, w.max(0.1), h.max(0.1), 0.5 * self.k);
    }
    fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: &str, w: f64) {
        let _ = write!(self.s, r#"<path d="M{x0:.2} {y0:.2}L{x1:.2} {y1:.2}" stroke="{c}" stroke-width="{:.2}"/>"#, w * self.k);
    }
    /// A front of solid wood: grain along its height.
    fn board(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let base = self.wood.base;
        self.rect(x, y, w, h, base);
        if self.wood.flat || w < 6.0 {
            return;
        }
        let mut d = String::new();
        let step = 3.4 * self.k.max(0.7);
        let mut gx = x + step * 0.6;
        while gx < x + w - step * 0.3 {
            let a = (self.rnd() - 0.5) * step * 1.3;
            let b = (self.rnd() - 0.5) * step * 1.3;
            let _ = write!(d, "M{gx:.1} {:.1}c{a:.1} {:.1} {b:.1} {:.1} 0 {:.1}", y + 0.6, h * 0.33, h * 0.66, h - 1.2);
            gx += step * (0.55 + self.rnd() * 0.9);
        }
        let _ = write!(self.s, r#"<path d="{d}" fill="none" stroke="{}" stroke-opacity=".34" stroke-width="{:.2}"/>"#, self.wood.grain, 0.55 * self.k);
    }
    #[allow(clippy::too_many_arguments)]
    fn body(&mut self, x: f64, y: f64, w: f64, h: f64, plinth: f64, clear: &[u32], fills: &[Fill], live: bool) {
        let th = f64::from(T) / 10.0;
        let base = self.wood.base;
        self.rect(x, y, w, h, base);
        let (iy, ih) = (y + th, h - plinth - 2.0 * th);
        let mut mx = x + th;
        for (i, (c, f)) in clear.iter().zip(fills).enumerate() {
            let c = f64::from(*c) / 10.0;
            if live {
                let _ = write!(self.s, r#"<g class="mod" data-m="{i}" role="button" tabindex="0" aria-label="Módulo {}: {}. Cambiar"><title>Clic para cambiar</title>"#, i + 1, f.label());
            }
            self.rect(mx, iy, c, ih, "#cdbb98");
            let _ = write!(self.s, r#"<rect x="{mx:.2}" y="{iy:.2}" width="{c:.2}" height="{ih:.2}" fill="url(#in)"/>"#);
            self.fill(*f, mx, iy, c, ih, th);
            if live {
                let _ = write!(self.s, r#"<rect class="hit" x="{mx:.2}" y="{iy:.2}" width="{c:.2}" height="{ih:.2}" fill="transparent"/></g>"#);
            }
            mx += c + th;
        }
        if plinth > 0.0 {
            self.rect(x + th, y + h - plinth, w - 2.0 * th, plinth, base);
            let _ = write!(self.s, r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{plinth:.2}" fill="#2a1f18" opacity=".28"/>"##, x + th, y + h - plinth, w - 2.0 * th);
        }
    }
    fn shelves(&mut self, x: f64, y: f64, w: f64, h: f64, th: f64, n: u32) {
        let base = self.wood.base;
        for i in 1..=n {
            self.rect(x, y + h * f64::from(i) / f64::from(n + 1) - th / 2.0, w, th, base);
        }
    }
    fn fill(&mut self, f: Fill, x: f64, y: f64, w: f64, h: f64, th: f64) {
        let ink = "#2a1f18";
        let k = Design::shelves((h * 10.0) as u32);
        let base = self.wood.base;
        match f {
            Fill::Open => {}
            Fill::Shelves => self.shelves(x, y, w, h, th, k),
            Fill::Hang => {
                let top = (h * 0.16).clamp(18.0, 36.0).min(h * 0.4);
                self.rect(x, y + top, w, th, base);
                let rail = y + top + th + 5.0;
                self.line(x, rail, x + w, rail, "#8d8578", 2.2);
                // clothes on hangers
                let n = ((w / 7.0) as u32).max(2);
                let len = (h - top - 14.0).min(95.0);
                for i in 0..n {
                    let cx = x + w * (f64::from(i) + 0.5) / f64::from(n);
                    let l = len * (0.66 + self.rnd() * 0.3);
                    let c = ["#2447d6", "#5c4e3d", "#ece2cc", "#94a9ff", "#8a5a3c"][(self.rnd() * 5.0) as usize % 5];
                    let _ = write!(self.s, r#"<path d="M{:.1} {:.1}l2 -5 2 5 .6 {l:.1}h-5.2z" fill="{c}" stroke="{ink}" stroke-width="{:.2}" opacity=".82"/>"#, cx - 2.0, rail + 5.0, 0.35 * self.k);
                }
            }
            Fill::Drawers => {
                let (m, front) = drawers((h * 10.0) as u32);
                let front = f64::from(front) / 10.0;
                let zone = front * f64::from(m);
                if h - zone > 25.0 {
                    let n = Design::shelves(((h - zone) * 10.0) as u32).min(k);
                    self.shelves(x, y, w, h - zone, th, n.saturating_sub(1));
                    self.rect(x, y + h - zone - th, w, th, base);
                }
                for i in 0..m {
                    let fy = y + h - zone + front * f64::from(i);
                    self.board(x + 0.3, fy + 0.2, w - 0.6, front - 0.4);
                    let g = (w * 0.3).min(16.0);
                    self.line(x + (w - g) / 2.0, fy + front * 0.32, x + (w + g) / 2.0, fy + front * 0.32, ink, 1.6);
                }
            }
            Fill::Doors => {
                let n = if w > 50.0 { 2 } else { 1 };
                let lw = w / f64::from(n);
                for i in 0..n {
                    let dx = x + lw * f64::from(i);
                    self.board(dx + 0.2, y + 0.2, lw - 0.4, h - 0.4);
                    let hx = if i == 0 { dx + lw - 4.0 } else { dx + 4.0 };
                    let g = (h * 0.12).clamp(8.0, 18.0);
                    self.line(hx, y + h / 2.0 - g / 2.0, hx, y + h / 2.0 + g / 2.0, ink, 1.6);
                }
            }
            Fill::Oven => {
                let oh = h.min(58.0);
                self.rect(x + 1.0, y + 1.0, w - 2.0, oh - 2.0, "#2f2b29");
                self.rect(x + w * 0.12, y + oh * 0.3, w * 0.76, oh * 0.55, "#15120f");
                self.line(x + w * 0.12, y + oh * 0.2, x + w * 0.88, y + oh * 0.2, "#b9a98b", 1.6);
                if h - oh > 6.0 {
                    self.board(x + 0.3, y + oh, w - 0.6, h - oh - 0.3);
                }
            }
        }
    }
    /// Dimension line with the carpenter's slashes.
    fn dim(&mut self, x: f64, y: f64, len: f64, vertical: bool, text: &str) {
        let c = "#2447d6";
        let a = 2.6 * self.k;
        let size = 8.4 * self.k;
        let (x1, y1) = if vertical { (x, y + len) } else { (x + len, y) };
        self.line(x, y, x1, y1, c, 0.8);
        for (px, py) in [(x, y), (x1, y1)] {
            self.line(px - a, py + a, px + a, py - a, c, 0.8);
        }
        let tw = text.chars().count() as f64 * size * 0.56 + 3.0 * self.k;
        let (cx, cy) = ((x + x1) / 2.0, (y + y1) / 2.0);
        // a label wider than its line goes below it
        let off = if tw > len - 4.0 * self.k && !vertical { size * 0.95 } else { 0.0 };
        let turn = if vertical { format!(r#" transform="rotate(-90 {cx:.2} {cy:.2})""#) } else { String::new() };
        let _ = write!(
            self.s,
            r##"<g{turn}><rect class="paper" x="{:.2}" y="{:.2}" width="{tw:.2}" height="{:.2}" fill="#ece2cc"/><text x="{cx:.2}" y="{:.2}" text-anchor="middle" font-size="{size:.2}" font-weight="600" fill="{c}">{text}</text></g>"##,
            cx - tw / 2.0, cy - size * 0.6 + off, size * 1.2, cy + size * 0.35 + off
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_add_up_to_the_millimetre() {
        for kind in Kind::ALL {
            let mut d = Design::new(kind);
            for w in 60..=600 {
                d.set_size(w, d.h, d.d);
                for n in 1..=d.most() {
                    d.set_modules(n);
                    assert_eq!(d.clear().iter().sum::<u32>() + (d.fills.len() as u32 + 1) * 18, w * 10);
                    assert!(d.clear().iter().all(|c| *c >= 270), "{w} {n}");
                }
            }
        }
    }
    #[test]
    fn links_survive_and_nonsense_is_refused() {
        for kind in Kind::ALL {
            let mut d = Design::new(kind);
            d.cycle(0);
            assert_eq!(Design::parse(&d.code()), Some(d));
        }
        for s in ["", "placard", "placard-1-2-3-9-c", "mesa-100-100-50-0-e", "placard-240-250-60-0-", "placard-240-250-60-0-ccccccccc", "placard-x-250-60-0-c", "cocina-240-250-60-0-c", "placard--1-2-3-0-c"] {
            assert_eq!(Design::parse(s), None, "{s}");
        }
        let d = Design::parse("placard-99999-1-60-0-ce").unwrap();
        assert_eq!((d.w, d.h), (600, 120));
    }
    #[test]
    fn parts_and_boards_are_plausible() {
        let mut d = Design::parse("biblioteca-100-200-30-0-ee").unwrap();
        let p = d.pieces();
        let get = |n: &str| p.iter().find(|x| x.name == n).unwrap().clone();
        assert_eq!(get("Lateral"), Piece { name: "Lateral", qty: 2, a: 2000, b: 300 });
        assert_eq!((get("Divisor").qty, get("Divisor").a), (1, 2000 - 80 - 36));
        assert_eq!((get("Estante").qty, get("Estante").a), (10, (1000 - 54) / 2));
        assert!((d.area() - 3.5).abs() < 0.4 && d.sheets() == 1, "{}", d.area());
        d.set_size(600, 300, 50);
        assert!(d.sheets() >= 4);
        for kind in Kind::ALL {
            let l = kind.limits();
            for (w, h, dp) in [(l[0].0, l[1].0, l[2].0), (l[0].1, l[1].1, l[2].1)] {
                let mut d = Design::new(kind);
                d.set_size(w, h, dp);
                for _ in 0..4 {
                    (0..d.fills.len()).for_each(|i| d.cycle(i));
                    assert!(d.pieces().iter().all(|p| p.a > 0 && p.b > 0 && p.a < 6100 && p.b < 6100), "{d:?} {:?}", d.pieces());
                    let s = d.svg();
                    assert!(!s.contains("NaN") && !s.contains("inf") && !s.contains("=\"-0.1\""));
                    assert_eq!(s.matches("<g").count(), s.matches("</g>").count());
                }
            }
        }
    }
    #[test]
    fn told_in_words() {
        assert_eq!(Design::parse("placard-240-250-60-2-cce").unwrap().summary(), "Placard de 240 × 250 × 60 cm en Guatambú, 3 módulos: 2 para colgar, 1 con estantes");
        assert!(Design::parse("placard-240-250-45-2-cce").unwrap().advice().unwrap().contains("perchas"));
        assert!(Design::parse("biblioteca-240-200-30-2-e").unwrap().advice().unwrap().contains("dividir en 3"));
        assert_eq!(num(57.33), "57,3");
        assert_eq!(num(57.0), "57");
    }
}
