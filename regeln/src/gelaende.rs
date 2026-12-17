//! Gelaende aus Zellen mit Hoehe, dazu der Baumeister, der jede Etappe aus Abschnitten zusammensetzt.
use crate::spiel::*;

pub const ZELLE: f32 = 2.0;
pub const REIHEN: usize = 12; // y von -12 bis 12
pub const X0: f32 = -24.0;
pub const GRUBE: f32 = -50.0;
pub const STUFE: f32 = 1.2;

#[derive(Clone, Debug, Default)]
pub struct Gelaende { pub spalten: usize, pub h: Vec<f32> }
impl Gelaende {
    pub fn neu(laenge: f32) -> Self { let spalten = ((laenge + 44.0 - X0) / ZELLE) as usize; Gelaende { spalten, h: vec![0.0; spalten * REIHEN] } }
    pub fn spalte(x: f32) -> i32 { ((x - X0) / ZELLE).floor() as i32 }
    pub fn reihe(y: f32) -> i32 { (y / ZELLE + REIHEN as f32 / 2.0).floor() as i32 }
    pub fn zelle(&self, s: i32, r: i32) -> f32 { self.h[(s.clamp(0, self.spalten as i32 - 1) as usize) * REIHEN + r.clamp(0, REIHEN as i32 - 1) as usize] }
    pub fn setz(&mut self, s: i32, r: i32, h: f32) { if (0..self.spalten as i32).contains(&s) && (0..REIHEN as i32).contains(&r) { self.h[s as usize * REIHEN + r as usize] = h } }
    pub fn hoehe(&self, p: V2) -> f32 { self.zelle(Self::spalte(p.x), Self::reihe(p.y)) }
    /// Hoechster Boden unter einem Kreis, der nicht hoeher als `bis` liegt
    pub fn boden(&self, p: V2, r: f32, bis: f32) -> f32 { [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)].iter().map(|(x, y)| self.hoehe(p + v(*x, *y))).filter(|h| *h <= bis).fold(GRUBE, f32::max) }
    pub fn frei(&self, p: V2, r: f32, z: f32) -> bool { [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)].iter().all(|(x, y)| self.hoehe(p + v(*x, *y)) <= z + 0.4) }
}
#[derive(Clone, Debug)] pub struct Plattform { pub mitte: V2, pub halb: V2, pub z: f32, pub weg: V2, pub takt: f32, pub phase: f32, pub pos: V2, pub alt: V2 }
impl Plattform { pub fn drauf(&self, p: V2) -> bool { (p.x - self.pos.x).abs() < self.halb.x + 0.3 && (p.y - self.pos.y).abs() < self.halb.y + 0.3 } }

/// Was unterwegs passiert, sobald jemand die Stelle erreicht
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Vorfall { Verkehr, Kugeln, Regen, Hinterhalt, Goldjunge, Raser, Wagen }

impl Spiel {
    /// 0 Stadt, 1 Vorort, 2 Wald, 3 Berg, 4 bis 7 Tempel
    pub fn biom(&self) -> usize { if self.im_tempel() { 4 + ((self.runde - self.d.regeln.etappen - 1) / 5).min(3) as usize } else { [0, 0, 0, 1, 1, 2, 2, 3, 3, 3][((self.runde - 1) as usize).min(9)] } }

    pub(crate) fn baue(&mut self) {
        let t = self.im_tempel(); let b = self.breite; let l = self.laenge; let biom = self.biom(); let mut g = Gelaende::neu(l); let r0 = Gelaende::reihe(-b); let r1 = Gelaende::reihe(b - 0.1);
        let mut x = 14.0f32; let mut letzter = 99; let mut nr = 0;
        while x < l - if self.runde == self.d.runden() { 52.0 } else { 26.0 } {
            let s = Gelaende::spalte(x); let schwer = self.runde;
            let moeglich: &[usize] = match schwer { 1 => &[0, 2, 1, 6, 8], 2 | 3 => &[0, 1, 2, 3, 6, 7, 8], _ => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 5, 3] };
            let mut k = moeglich[self.rng.n(moeglich.len())]; if k == letzter { k = moeglich[self.rng.n(moeglich.len())] } if k == letzter { k = 0 } letzter = k; nr += 1; let _ = nr;
            let alle = |g: &mut Gelaende, von: i32, bis: i32, h: f32| for c in von..bis { for r in 0..REIHEN as i32 { g.setz(c, r, h) } };
            let lang = match k {
                // offene Flaeche
                0 => { self.hindernisse(x + 2.0, 12.0); 14.0 }
                // Treppe hoch, Plateau, runter
                1 => { let n = 2 + (self.rng.f() < 0.5 && schwer > 2) as i32; for i in 0..n { alle(&mut g, s + i * 2, s + i * 2 + 2, STUFE * (i + 1) as f32) } let o = s + n * 2; alle(&mut g, o, o + 4, STUFE * n as f32); self.reihe_essen(x + n as f32 * 4.0, 3, 0.0); let runter = self.rng.f() < 0.5; if runter { for i in 0..n - 1 { alle(&mut g, o + 4 + i * 2, o + 6 + i * 2, STUFE * (n - 1 - i) as f32) } } n as f32 * 4.0 + 8.0 + if runter { (n - 1) as f32 * 4.0 } else { 0.0 } + 4.0 }
                // Grube zum Drueberspringen
                2 => { let w = if schwer > 5 && self.rng.f() < 0.4 { 3 } else { 2 }; alle(&mut g, s + 1, s + 1 + w, GRUBE); let y = self.rng.r(-b + 2.0, b - 2.0); for i in 0..3 { let art = Beute::Essen(self.essen_wahl()); let q = v(x + 2.0 + i as f32 * 1.4 * w as f32 / 2.0, y); self.fund_hoch(q, 1.6 + if i == 1 { 0.6 } else { 0.0 }, art) } w as f32 * 2.0 + 8.0 }
                // Trittsteine ueber breiter Grube
                3 => { let n = 2 + (schwer > 6) as i32; alle(&mut g, s, s + n * 2 + 1 + (n - 1), GRUBE); for i in 0..n { let c = s + 1 + i * 3; for versuch in 0..2 { let r = r0 + self.rng.n((r1 - r0 - 1) as usize) as i32; let h = if self.rng.f() < 0.35 { STUFE } else { 0.0 }; for dc in 0..2 { for dr in 0..2 { g.setz(c + dc, r + dr, h) } } if versuch == 0 { let art = Beute::Essen(self.essen_wahl()); self.fund_hoch(v(X0 + (c as f32 + 1.0) * ZELLE, (r as f32 + 1.0) * ZELLE - 12.0), h + 0.2, art) } } } (n * 2 + 1 + n - 1) as f32 * 2.0 + 5.0 }
                // Bruecke
                4 => { alle(&mut g, s, s + 7, GRUBE); let r = r0 + 1 + self.rng.n((r1 - r0 - 2) as usize) as i32; for c in s..s + 7 { for dr in 0..2 { g.setz(c, r + dr, 0.0) } } if self.rng.f() < 0.6 { for dr in 0..2 { g.setz(s + 3, r + dr, GRUBE) } } let y = (r as f32 + 1.0) * ZELLE - 12.0; for i in 0..3 { let art = Beute::Essen(self.essen_wahl()); self.fund_hoch(v(x + 2.0 + i as f32 * 4.0, y), 0.2, art) } 19.0 }
                // bewegte Plattformen
                5 => { alle(&mut g, s, s + 6, GRUBE); for (i, dx) in [2.6f32, 8.6].into_iter().enumerate() { let y = self.rng.r(-3.0, 3.0); let ph = self.rng.r(0.0, 6.28); self.plattformen.push(Plattform { mitte: v(X0 + s as f32 * ZELLE + dx + 0.4, y), halb: v(2.0, 2.4), z: 0.0, weg: if i == 0 { v(0.0, 3.5) } else { v(0.0, -3.5) }, takt: 1.1, phase: ph, pos: v(0.0, 0.0), alt: v(0.0, 0.0) }) } let art = Beute::Trank(self.trank_wahl()); self.fund_hoch(v(x + 5.6, 0.0), 1.2, art); 17.0 }
                // hohe Seite mit Beute, untere Seite mit Gedraenge
                6 => { let oben = self.rng.f() < 0.5; let (ra, rb) = if oben { (0, r0 + 3) } else { (r1 - 2, REIHEN as i32) }; for c in s + 1..s + 7 { for r in ra..rb { g.setz(c, r, STUFE * 2.0) } } for r in ra..rb { g.setz(s, r, STUFE) } let y = if oben { -b + 2.4 } else { b - 2.4 };
                    for i in 0..3 { let w = match i { 0 => Beute::Essen(self.essen_wahl()), 1 => { let k = self.rng.n(self.d.supplemente.len()); Beute::Supplement(k) } _ => Beute::Essen(self.essen_wahl()) }; self.fund_hoch(v(x + 4.0 + i as f32 * 3.2, y), STUFE * 2.0 + 0.2, w) } self.kiste(v(x + 9.0, -y * 0.6), KistenArt::Fass); 18.0 }
                // Loecher im Boden
                7 => { for c in 0..3 { for _ in 0..2 { let r = r0 + self.rng.n((r1 - r0) as usize) as i32; for dr in 0..2 { g.setz(s + c * 2, r + dr, GRUBE) } } } self.reihe_essen(x + 1.0, 3, 0.0); 14.0 }
                // Trampolin vor hoher Kante
                _ => { let h = STUFE * 2.5; alle(&mut g, s + 3, s + 8, h); for y in [-b * 0.6, 0.0, b * 0.6] { self.trampoline.push(v(x + 4.2, y)) } self.reihe_essen(x + 8.0, 3, 0.0); 18.0 }
            };
            x += lang;
        }
        // Torbereich bleibt eben. Biom-Zugaben: Faesser, Kisten
        let flach = if self.runde == self.d.runden() { 40.0 } else { 14.0 }; for c in Gelaende::spalte(l - flach)..g.spalten as i32 { for r in 0..REIHEN as i32 { g.setz(c, r, 0.0) } }
        self.gelaende = g;
        for _ in 0..3 + self.rng.n(3) + (biom >= 4) as usize { if let Some(p) = self.platz(18.0, l - 16.0) { let a = if self.rng.f() < 0.55 { KistenArt::Fass } else { KistenArt::Kiste }; self.kiste(p, a); if a == KistenArt::Fass && self.rng.f() < 0.5 { self.kiste(p + v(1.3, 0.5), a) } } }
        // Unterwegs passiert etwas
        let wahl: &[Vorfall] = match biom { 0 => &[Vorfall::Verkehr, Vorfall::Verkehr, Vorfall::Raser, Vorfall::Goldjunge, Vorfall::Wagen, Vorfall::Hinterhalt], 1 => &[Vorfall::Verkehr, Vorfall::Raser, Vorfall::Wagen, Vorfall::Hinterhalt, Vorfall::Goldjunge], 2 => &[Vorfall::Kugeln, Vorfall::Hinterhalt, Vorfall::Goldjunge, Vorfall::Regen], 3 => &[Vorfall::Kugeln, Vorfall::Kugeln, Vorfall::Regen, Vorfall::Hinterhalt], _ => &[Vorfall::Regen, Vorfall::Regen, Vorfall::Wagen, Vorfall::Kugeln, Vorfall::Hinterhalt, Vorfall::Goldjunge] };
        let n = 3 + (self.runde > 8) as usize; let mut vorher = None; for i in 0..n { let mut a = wahl[self.rng.n(wahl.len())]; if Some(a) == vorher { a = wahl[self.rng.n(wahl.len())] } vorher = Some(a); let x = 22.0 + (l - 50.0) * (i as f32 + self.rng.f() * 0.7) / n as f32; self.vorfaelle.push((x, a)) }
        self.landschaft(biom, t);
    }
    /// Fester, ebener Platz auf dem Weg
    pub(crate) fn platz(&mut self, von: f32, bis: f32) -> Option<V2> {
        for _ in 0..12 { let p = v(self.rng.r(von, bis), self.rng.r(-self.breite + 1.5, self.breite - 1.5)); let h = self.gelaende.hoehe(p); if h > -1.0 && self.gelaende.boden(p, 1.2, 99.0) == h && self.gelaende.frei(p, 1.2, h) && [v(1.2, 0.0), v(-1.2, 0.0), v(0.0, 1.2), v(0.0, -1.2)].iter().all(|o| self.gelaende.hoehe(p + *o) == h) && !self.deko.iter().any(|d| d.radius > 0.0 && d.pos.dist(p) < d.radius + 1.6) { return Some(p) } }
        None
    }
    fn reihe_essen(&mut self, x: f32, n: usize, z: f32) { let y = self.rng.r(-self.breite + 2.0, self.breite - 2.0); for i in 0..n { let w = Beute::Essen(self.essen_wahl()); self.fund_hoch(v(x + i as f32 * 2.0, y), z, w) } }
    fn hindernisse(&mut self, x: f32, l: f32) {
        let biom = self.biom(); let b = self.breite;
        for i in 0..2 { let p = v(x + l * (0.25 + 0.5 * i as f32), self.rng.r(-b + 2.0, b - 2.0)); let (art, radius) = match biom { 0 => if self.rng.f() < 0.4 { (DekoArt::Auto, 1.7) } else { (DekoArt::Tonne, 0.8) }, 1 => (DekoArt::Zaun, 1.1), 2 | 3 => (DekoArt::Stein, 1.15), _ => (DekoArt::Tisch, 1.5) };
            let dr = if matches!(art, DekoArt::Auto) { if self.rng.f() < 0.5 { 0.0 } else { 0.3 } } else if biom >= 4 { 0.0 } else { self.rng.r(0.0, 6.28) }; self.deko.push(Deko { art, pos: p, radius, dreh: dr, gross: 1.0, z: 0.0 });
            for k in [-1.0, 1.0] { let w = Beute::Essen(self.essen_wahl()); self.fund_hoch(p + v(k * (radius + 1.4), 0.0), 0.0, w) } }
    }
    fn landschaft(&mut self, biom: usize, t: bool) {
        let l = self.laenge; let b = self.breite;
        if t { let mut x = -14.0; while x < l + 26.0 { self.deko.push(Deko { art: if (x / 6.0) as i32 % 3 == 0 { DekoArt::Laterne } else { DekoArt::Saeule }, pos: v(x, -b - 2.4), radius: 0.0, dreh: 0.0, gross: 1.1, z: 0.0 }); x += 6.0 } }
        else if biom == 0 { let mut x = -18.0; while x < l + 30.0 { let (w, i) = (self.rng.r(0.9, 1.15), self.rng.n(3)); self.deko.push(Deko { art: [DekoArt::Haus, DekoArt::Haus2, DekoArt::Imbiss][i], pos: v(x, -b - 6.6), radius: 0.0, dreh: 0.0, gross: w, z: 0.0 }); if self.rng.f() < 0.6 { self.deko.push(Deko { art: DekoArt::Strassenlampe, pos: v(x + 4.2, -b - 1.4), radius: 0.0, dreh: 0.0, gross: 1.0, z: 0.0 }) } x += 8.6 * w } }
        else { let mut x = -18.0; while x < l + 30.0 { for tief in 0..2 { let m = match biom { 1 => [DekoArt::Haus2, DekoArt::Busch, DekoArt::Baum, DekoArt::Baum], 2 => [DekoArt::Tanne, DekoArt::Bambus, DekoArt::Tanne, DekoArt::Busch], _ => [DekoArt::Stein, DekoArt::Laterne, DekoArt::Statue, DekoArt::Tanne] }; let mut art = m[self.rng.n(4)]; if art == DekoArt::Haus2 && tief == 0 { art = DekoArt::Busch }
                let (dr, gr) = (self.rng.r(0.0, 6.28), self.rng.r(0.9, 1.5)); self.deko.push(Deko { art, pos: v(x + self.rng.r(-1.0, 1.0), -b - 2.0 - tief as f32 * 3.6 - self.rng.f()), radius: 0.0, dreh: if art == DekoArt::Haus2 { 0.0 } else { dr }, gross: if art == DekoArt::Haus2 { 0.8 } else { gr }, z: 0.0 }) } x += 3.4 } }
        for d in &mut self.deko { if d.radius == 0.0 { let h = self.gelaende.hoehe(d.pos); d.z = if h < -1.0 { GRUBE } else { h } } else { d.z = self.gelaende.hoehe(d.pos) } }
        self.deko.retain(|d| d.z > -1.0); self.deko.push(Deko { art: DekoArt::Tor, pos: v(l, 0.0), radius: 0.0, dreh: 0.0, gross: 1.0, z: 0.0 });
    }
}
