//! Alle Modelle aus einfachen Koerpern. Jedes Netz enthaelt seine Kontur gleich mit (umgestuelpte Huelle),
//! dadurch braucht jede Figur nur einen Zeichenaufruf.
use bevy::{asset::RenderAssetUsages, mesh::{Indices, PrimitiveTopology}, prelude::*};
use regeln::*;
use std::{collections::HashMap, f32::consts::TAU};

pub const HAUT: u32 = 0xF2C29B; pub const WEISS: u32 = 0xF7F3EA; pub const DUNKEL: u32 = 0x2B2540; pub const HOLZ: u32 = 0x9A5B34; pub const ROT: u32 = 0xD93A2B; pub const GOLD: u32 = 0xF5B82E; pub const STAHL: u32 = 0x9AA7B5;

#[derive(Default)]
pub struct Bau { p: Vec<Vec3>, n: Vec<Vec3>, c: Vec<[f32; 4]>, i: Vec<u32>, m: Mat4x, leucht: bool, glied: u8 }
#[derive(Clone, Copy)] struct Mat4x(Mat4);
impl Default for Mat4x { fn default() -> Self { Mat4x(Mat4::IDENTITY) } }
pub fn farbe(h: u32) -> [f32; 4] { let l = Color::srgb_u8((h >> 16) as u8, (h >> 8) as u8, h as u8).to_linear(); [l.red, l.green, l.blue, 1.0] }
pub fn hex(f: (f32, f32, f32)) -> u32 { ((f.0 * 255.0) as u32) << 16 | ((f.1 * 255.0) as u32) << 8 | (f.2 * 255.0) as u32 }

impl Bau {
    pub fn neu() -> Self { Self::default() }
    /// Verschieben und drehen (Grad um x, y, z) fuer die naechsten Koerper
    pub fn setz(mut self, x: f32, y: f32, z: f32, rx: f32, ry: f32, rz: f32) -> Self { self.m = Mat4x(Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, ry.to_radians(), rx.to_radians(), rz.to_radians()), vec3(x, y, z))); self }
    pub fn null(mut self) -> Self { self.m = Mat4x::default(); self }
    pub fn leuchtet(mut self, an: bool) -> Self { self.leucht = an; self }
    /// 0 Koerper, 1 und 2 Beine, 3 und 4 Arme
    pub fn glied(mut self, g: u8) -> Self { self.glied = g; self }
    fn punkt(&mut self, p: Vec3, n: Vec3, c: u32) -> u32 { let mut f = farbe(c); f[3] = if self.leucht { 0.0 } else { 1.0 - 0.06 * self.glied as f32 }; self.p.push(self.m.0.transform_point3(p)); self.n.push(self.m.0.transform_vector3(n).normalize_or_zero()); self.c.push(f); self.p.len() as u32 - 1 }
    pub fn quader(mut self, g: [f32; 3], o: [f32; 3], c: u32) -> Self {
        let (h, o) = (Vec3::from(g) / 2.0, Vec3::from(o));
        for (n, a, b) in [(Vec3::X, Vec3::Y, Vec3::Z), (Vec3::NEG_X, Vec3::Z, Vec3::Y), (Vec3::Y, Vec3::Z, Vec3::X), (Vec3::NEG_Y, Vec3::X, Vec3::Z), (Vec3::Z, Vec3::X, Vec3::Y), (Vec3::NEG_Z, Vec3::Y, Vec3::X)] {
            let q: Vec<u32> = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].iter().map(|(s, t)| self.punkt(o + (n + a * *s + b * *t) * h, n, c)).collect(); self.i.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
        } self
    }
    /// Stehender Kegelstumpf; r0 unten, r1 oben
    pub fn rund(mut self, r0: f32, r1: f32, h: f32, o: [f32; 3], seg: u32, c: u32) -> Self {
        let o = Vec3::from(o); let y = (r0 - r1) / h; let mut a = vec![];
        for k in 0..=seg { let (s, co) = (k as f32 / seg as f32 * TAU).sin_cos(); let n = vec3(co, y, s); a.push((self.punkt(o + vec3(co * r0, 0.0, s * r0), n, c), self.punkt(o + vec3(co * r1, h, s * r1), n, c))) }
        for k in 0..seg as usize { let ((u0, o0), (u1, o1)) = (a[k], a[k + 1]); self.i.extend([u0, o0, o1, u0, o1, u1]) }
        for (r, hh, n) in [(r0, 0.0, Vec3::NEG_Y), (r1, h, Vec3::Y)] { if r > 0.001 { let m = self.punkt(o + Vec3::Y * hh, n, c); let q: Vec<u32> = (0..=seg).map(|k| { let (s, co) = (k as f32 / seg as f32 * TAU).sin_cos(); self.punkt(o + vec3(co * r, hh, s * r), n, c) }).collect(); for k in 0..seg as usize { if n.y > 0.0 { self.i.extend([m, q[k + 1], q[k]]) } else { self.i.extend([m, q[k], q[k + 1]]) } } } }
        self
    }
    pub fn kugel(mut self, r: [f32; 3], o: [f32; 3], seg: u32, c: u32) -> Self {
        let (r, o) = (Vec3::from(r), Vec3::from(o)); let ring = (seg / 2).max(3); let start = self.p.len() as u32;
        for a in 0..=ring { let (st, ct) = (a as f32 / ring as f32 * TAU / 2.0).sin_cos(); for b in 0..=seg { let (s, co) = (b as f32 / seg as f32 * TAU).sin_cos(); let n = vec3(co * st, ct, s * st); self.punkt(o + n * r, n / r, c); } }
        for a in 0..ring { for b in 0..seg { let q = start + a * (seg + 1) + b; let w = q + seg + 1; self.i.extend([q, q + 1, w + 1, q, w + 1, w]) } }
        self
    }
    pub fn netz(mut self, kontur: f32) -> Mesh {
        if kontur > 0.0 {
            let key = |v: Vec3| ((v.x * 500.0).round() as i32, (v.y * 500.0).round() as i32, (v.z * 500.0).round() as i32);
            let mut g: HashMap<_, Vec3> = HashMap::new(); for (p, n) in self.p.iter().zip(&self.n) { *g.entry(key(*p)).or_default() += *n }
            let z = self.p.len() as u32; let dunkel = farbe(0x1B1526);
            for k in 0..z as usize { let n = g[&key(self.p[k])].normalize_or_zero(); self.p.push(self.p[k] + n * kontur); self.n.push(Vec3::ZERO); let a = self.c[k][3]; self.c.push([dunkel[0], dunkel[1], dunkel[2], a]) }
            let alt: Vec<u32> = self.i.clone(); for t in alt.chunks(3) { self.i.extend([t[0] + z, t[2] + z, t[1] + z]) }
        }
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.n).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.c).with_inserted_indices(Indices::U32(self.i))
    }
    fn augen(self, x: f32, y: f32, z: f32, r: f32) -> Self { self.kugel([r * 0.6, r, r], [x, y, z], 8, WEISS).kugel([r * 0.6, r, r], [x, y, -z], 8, WEISS).kugel([r * 0.3, r * 0.5, r * 0.5], [x + r * 0.5, y - r * 0.1, z * 0.85], 6, DUNKEL).kugel([r * 0.3, r * 0.5, r * 0.5], [x + r * 0.5, y - r * 0.1, -z * 0.85], 6, DUNKEL) }
}

// Blickrichtung aller Figuren: +x. Glieder tragen ihre Nummer in der Deckkraft der Punktfarbe,
// der Shader schwenkt sie um Huefte und Schulter. So laufen hundert Leute mit je einem Zeichenaufruf.
const HUEFTE: f32 = 0.64;
struct Look { haut: u32, hemd: u32, aermel: u32, hose: u32, schuh: u32, breit: f32, bauch: f32 }
const NORMAL: Look = Look { haut: HAUT, hemd: 0x5A7A4A, aermel: 0x5A7A4A, hose: 0x3C4256, schuh: 0x2B2233, breit: 1.0, bauch: 0.0 };
fn mensch(l: &Look) -> Bau {
    let mut b = Bau::neu(); let w = l.breit;
    for (g, z) in [(1u8, 0.17 * w), (2, -0.17 * w)] { b = b.glied(g).rund(0.13, 0.17, HUEFTE - 0.1, [0.0, 0.1, z], 9, l.hose).kugel([0.22, 0.11, 0.14], [0.07, 0.1, z], 8, l.schuh) }
    b = b.glied(0).rund(0.33 * w, 0.31 * w, 0.68, [0.0, 0.58, 0.0], 12, l.hemd).kugel([0.31 * w, 0.2, 0.36 * w], [0.0, 1.22, 0.0], 10, l.hemd);
    if l.bauch > 0.0 { b = b.kugel([0.3 + l.bauch, 0.34, 0.32 + l.bauch], [0.1, 0.86, 0.0], 12, l.hemd) }
    b = b.kugel([0.31, 0.33, 0.3], [0.03, 1.66, 0.0], 12, l.haut).augen(0.28, 1.7, 0.12, 0.085).kugel([0.08, 0.06, 0.06], [0.35, 1.62, 0.0], 7, l.haut);
    for (g, z) in [(3u8, 0.42 * w), (4, -0.42 * w)] { b = b.glied(g).rund(0.09, 0.12, 0.5, [0.0, 0.72, z], 8, l.aermel).kugel([0.12, 0.12, 0.12], [0.0, 0.68, z], 8, l.haut) }
    b.glied(0)
}
pub fn gegner(id: GegnerId) -> Bau {
    use GegnerId::*; const G: u32 = 0xA9A39A;
    match id {
        Schnorrer => mensch(&Look { hemd: 0x7A7048, aermel: 0x7A7048, hose: 0x4A4658, ..NORMAL }).kugel([0.33, 0.22, 0.32], [0.0, 1.84, 0.0], 10, 0x8E3B46).kugel([0.08, 0.08, 0.08], [0.0, 2.08, 0.0], 6, WEISS).kugel([0.2, 0.22, 0.24], [0.14, 1.48, 0.0], 9, G).quader([0.05, 0.2, 0.2], [0.33, 0.9, 0.12], 0xC9A45A).glied(3).rund(0.1, 0.13, 0.2, [0.14, 0.66, 0.42], 9, 0xF5EBDD),
        Flyer => mensch(&Look { hemd: 0xF2D32B, aermel: 0x2E86C9, hose: 0x2F3A66, schuh: WEISS, ..NORMAL }).kugel([0.33, 0.2, 0.32], [0.0, 1.86, 0.0], 10, 0x2E86C9).rund(0.22, 0.22, 0.04, [0.3, 1.82, 0.0], 10, 0x2E86C9).quader([0.06, 0.3, 0.34], [0.34, 0.95, 0.0], WEISS).glied(4).quader([0.3, 0.1, 0.24], [0.2, 0.68, -0.42], WEISS).quader([0.28, 0.03, 0.22], [0.2, 0.75, -0.42], ROT),
        Coach => mensch(&Look { hemd: 0xE23C35, aermel: 0xE23C35, hose: 0x22263C, schuh: WEISS, breit: 1.2, ..NORMAL }).rund(0.325, 0.325, 0.09, [0.03, 1.76, 0.0], 12, WEISS).kugel([0.28, 0.16, 0.28], [-0.02, 1.92, 0.0], 9, 0x3A2418).quader([0.03, 0.5, 0.06], [0.39, 0.98, 0.2], WEISS).quader([0.03, 0.5, 0.06], [0.39, 0.98, -0.2], WEISS).kugel([0.08, 0.07, 0.07], [0.42, 1.12, 0.0], 7, GOLD).glied(3).rund(0.13, 0.13, 0.05, [0.14, 0.64, 0.5], 10, STAHL).glied(4).rund(0.08, 0.2, 0.36, [0.16, 0.66, -0.5], 10, GOLD),
        Grill => mensch(&Look { hemd: 0x37323F, aermel: 0xEFE6D6, hose: 0x5B5F73, breit: 1.15, bauch: 0.16, ..NORMAL }).quader([0.06, 0.66, 0.5], [0.5, 0.82, 0.0], ROT).quader([0.05, 0.1, 0.34], [0.35, 1.52, 0.0], 0x4A2A1C).kugel([0.3, 0.1, 0.3], [0.0, 1.92, 0.0], 9, 0x4A2A1C).glied(4).quader([0.7, 0.05, 0.05], [0.4, 0.7, -0.44], STAHL).quader([0.7, 0.05, 0.05], [0.4, 0.7, -0.54], STAHL).kugel([0.3, 0.09, 0.16], [0.85, 0.7, -0.49], 8, 0x2A1E1C).kugel([0.12, 0.06, 0.08], [0.95, 0.76, -0.49], 6, 0xF2784B),
        Roller => mensch(&Look { hemd: 0x35C08A, aermel: 0x35C08A, hose: 0x2B2F45, ..NORMAL }).glied(0).kugel([0.36, 0.28, 0.35], [-0.02, 1.84, 0.0], 12, WEISS).quader([0.1, 0.08, 0.5], [0.28, 1.8, 0.0], DUNKEL).quader([1.5, 0.1, 0.3], [0.1, 0.06, 0.0], 0x2FBF5B).rund(0.06, 0.06, 1.15, [0.8, 0.1, 0.0], 8, STAHL).quader([0.08, 0.08, 0.8], [0.78, 1.24, 0.0], DUNKEL).setz(0.85, 0.0, 0.05, 90.0, 0.0, 0.0).rund(0.16, 0.16, 0.1, [0.0, -0.05, 0.0], 10, DUNKEL).setz(-0.65, 0.0, 0.05, 90.0, 0.0, 0.0).rund(0.16, 0.16, 0.1, [0.0, -0.05, 0.0], 10, DUNKEL).null(),
        Tuersteher => mensch(&Look { hemd: 0x1F2233, aermel: 0x1F2233, hose: 0x1F2233, breit: 1.55, bauch: 0.08, ..NORMAL }).quader([0.08, 0.12, 0.5], [0.3, 1.71, 0.0], 0x0E0C16).quader([0.06, 0.5, 0.14], [0.48, 1.0, 0.0], WEISS).quader([0.04, 0.4, 0.07], [0.52, 1.0, 0.0], ROT).kugel([0.06, 0.06, 0.04], [0.02, 1.66, 0.3], 6, WEISS),
        Influencer => mensch(&Look { hemd: 0xF267B0, aermel: 0xF267B0, hose: 0xF5F0FF, schuh: 0xF2D32B, breit: 0.9, ..NORMAL }).kugel([0.36, 0.3, 0.36], [-0.06, 1.84, 0.0], 10, 0xF7D15E).kugel([0.2, 0.42, 0.28], [-0.24, 1.5, 0.0], 9, 0xF7D15E).glied(4).quader([1.1, 0.05, 0.05], [0.55, 0.74, -0.38], DUNKEL).quader([0.06, 0.4, 0.24], [1.1, 0.86, -0.38], DUNKEL).leuchtet(true).quader([0.02, 0.32, 0.18], [1.06, 0.86, -0.38], 0xBFF3FF).leuchtet(false),
        Goldjunge => mensch(&Look { haut: 0xFFD86B, hemd: GOLD, aermel: GOLD, hose: 0xD9921E, schuh: 0xD9921E, ..NORMAL }).kugel([0.33, 0.22, 0.32], [0.0, 1.84, 0.0], 10, 0xFFE9A0).kugel([0.42, 0.46, 0.42], [-0.5, 1.0, 0.0], 10, 0xC98A1E),
        Trainer => mensch(&Look { hemd: 0xE23C35, aermel: HAUT, hose: 0x22263C, schuh: WEISS, breit: 1.5, bauch: 0.05, ..NORMAL }).rund(0.33, 0.33, 0.1, [0.03, 1.76, 0.0], 12, GOLD).quader([0.08, 0.12, 0.46], [0.3, 1.7, 0.0], 0x0E0C16).quader([0.08, 0.1, 0.3], [0.3, 1.5, 0.0], WEISS).glied(3).kugel([0.34, 0.32, 0.34], [0.1, 0.42, 0.66], 12, 0x3A4252).quader([0.1, 0.3, 0.36], [0.06, 0.72, 0.66], 0x596375).glied(4).kugel([0.34, 0.32, 0.34], [0.1, 0.42, -0.66], 12, 0x3A4252).quader([0.1, 0.3, 0.36], [0.06, 0.72, -0.66], 0x596375),
        Grillkoenig => mensch(&Look { hemd: 0x2F2A38, aermel: 0xEFE6D6, hose: 0x5B2230, breit: 1.4, bauch: 0.26, ..NORMAL }).quader([0.06, 0.8, 0.7], [0.58, 0.86, 0.0], GOLD).rund(0.3, 0.34, 0.2, [0.0, 1.92, 0.0], 8, GOLD).kugel([0.08, 0.1, 0.08], [0.32, 2.16, 0.0], 6, ROT).quader([0.06, 0.14, 0.44], [0.34, 1.5, 0.0], 0x4A2A1C).glied(4).quader([1.3, 0.07, 0.07], [0.7, 0.7, -0.52], STAHL).quader([1.3, 0.07, 0.07], [0.7, 0.7, -0.68], STAHL).kugel([0.5, 0.14, 0.26], [1.5, 0.7, -0.6], 9, 0x2A1E1C),
        Chefkoch => mensch(&Look { hemd: WEISS, aermel: WEISS, hose: 0x3C4256, breit: 1.4, bauch: 0.24, ..NORMAL }).rund(0.5, 0.5, 0.1, [0.05, 0.72, 0.0], 14, ROT).rund(0.3, 0.28, 0.34, [0.0, 1.9, 0.0], 12, WEISS).kugel([0.44, 0.28, 0.44], [0.0, 2.36, 0.0], 12, WEISS).quader([0.06, 0.1, 0.5], [0.33, 1.54, 0.0], 0x2B1B14).glied(4).quader([0.5, 0.08, 0.08], [0.22, 0.68, -0.58], HOLZ).quader([0.75, 0.5, 0.05], [0.8, 0.78, -0.58], STAHL),
    }
}
/// Rumpf der Spielfiguren; Bauch und Muskeln sind eigene Teile
pub fn koerper(art: usize, f: u32) -> Bau {
    let b = Bau::neu();
    match art {
        0 => b.rund(0.42, 0.4, 0.66, [0.0, 0.58, 0.0], 14, HAUT).rund(0.46, 0.46, 0.16, [0.0, 0.58, 0.0], 14, f).quader([0.1, 0.34, 0.3], [0.44, 0.46, 0.0], f).quader([0.3, 0.3, 0.4], [-0.42, 0.72, 0.0], f).kugel([0.38, 0.22, 0.48], [0.0, 1.2, 0.0], 12, HAUT),
        1 => b.rund(0.5, 0.3, 0.78, [0.0, 0.42, 0.0], 14, f).quader([0.06, 0.56, 0.5], [0.4, 0.74, 0.0], WEISS).kugel([0.31, 0.2, 0.38], [0.0, 1.18, 0.0], 12, f).rund(0.2, 0.24, 0.08, [0.0, 1.3, 0.0], 10, WEISS),
        2 => b.rund(0.36, 0.33, 0.68, [0.0, 0.56, 0.0], 12, f).kugel([0.35, 0.22, 0.42], [0.0, 1.2, 0.0], 12, f).quader([0.05, 0.26, 0.4], [0.35, 0.78, 0.0], 0x0F7A52).kugel([0.22, 0.22, 0.34], [-0.26, 1.3, 0.0], 10, f),
        _ => b.rund(0.44, 0.35, 0.8, [0.0, 0.46, 0.0], 12, 0x24406E).kugel([0.36, 0.22, 0.44], [0.0, 1.2, 0.0], 12, 0x24406E).quader([0.05, 0.62, 0.08], [0.4, 0.86, 0.0], GOLD).rund(0.46, 0.46, 0.1, [0.0, 0.62, 0.0], 12, 0x5A3524).kugel([0.08, 0.08, 0.04], [0.05, 1.32, 0.46], 6, GOLD).kugel([0.08, 0.08, 0.04], [0.05, 1.32, -0.46], 6, GOLD),
    }
}
pub fn bauch(art: usize, f: u32) -> Bau { let c = [HAUT, f, f, 0x24406E][art]; let b = Bau::neu().kugel([0.5, 0.44, 0.52], [0.0, 0.0, 0.0], 14, c); if art == 0 { b.kugel([0.05, 0.05, 0.05], [0.5, 0.0, 0.0], 6, 0xC98A62) } else { b } }
pub fn muskeln(art: usize, f: u32) -> Bau { let c = [HAUT, f, f, 0x24406E][art]; let mut b = Bau::neu(); for z in [1.0f32, -1.0] { b = b.kugel([0.25, 0.23, 0.22], [0.0, 0.08, 0.48 * z], 10, c).kugel([0.2, 0.17, 0.24], [0.26, -0.04, 0.2 * z], 10, c) } b }
pub fn kopf(art: usize, f: u32) -> Bau {
    let b = Bau::neu().kugel([0.44, 0.45, 0.44], [0.04, 1.74, 0.0], 16, HAUT).augen(0.39, 1.8, 0.17, 0.12).kugel([0.11, 0.08, 0.08], [0.49, 1.67, 0.0], 8, 0xE5A67E);
    match art {
        0 => b.kugel([0.46, 0.34, 0.46], [-0.04, 1.96, 0.0], 14, 0x1E1826).kugel([0.2, 0.16, 0.16], [-0.12, 2.32, 0.0], 10, 0x1E1826).rund(0.12, 0.12, 0.06, [-0.08, 2.22, 0.0], 10, f).quader([0.08, 0.05, 0.2], [0.42, 1.95, 0.2], 0x1E1826).quader([0.08, 0.05, 0.2], [0.42, 1.95, -0.2], 0x1E1826).quader([0.05, 0.04, 0.2], [0.46, 1.54, 0.0], 0x7A3A30),
        1 => b.kugel([0.47, 0.36, 0.47], [-0.06, 1.95, 0.0], 14, 0xE4E1EC).kugel([0.24, 0.24, 0.24], [-0.3, 2.28, 0.0], 10, 0xE4E1EC).quader([0.06, 0.05, 0.74], [0.45, 1.82, 0.0], DUNKEL).rund(0.1, 0.02, 0.1, [0.43, 1.5, 0.0], 8, 0xD8566A),
        2 => b.kugel([0.48, 0.3, 0.48], [-0.04, 1.98, 0.0], 14, 0xF2C04A).kugel([0.22, 0.2, 0.22], [0.2, 2.22, 0.12], 9, 0xF7D77A).kugel([0.24, 0.22, 0.24], [-0.1, 2.28, -0.12], 9, 0xF2C04A).kugel([0.2, 0.2, 0.2], [-0.3, 2.14, 0.2], 9, 0xF7D77A).quader([0.1, 0.16, 0.64], [0.41, 1.82, 0.0], 0x17131F).rund(0.5, 0.5, 0.07, [-0.02, 1.9, 0.0], 14, f).kugel([0.16, 0.2, 0.1], [0.0, 1.74, 0.46], 10, 0x17131F).kugel([0.16, 0.2, 0.1], [0.0, 1.74, -0.46], 10, 0x17131F),
        _ => b.kugel([0.34, 0.34, 0.4], [0.16, 1.5, 0.0], 12, 0xF3EEE4).kugel([0.1, 0.08, 0.26], [0.46, 1.6, 0.0], 8, 0xF3EEE4).rund(0.47, 0.54, 0.2, [-0.02, 2.0, 0.0], 14, WEISS).rund(0.48, 0.48, 0.1, [0.0, 1.94, 0.0], 14, 0x24406E).quader([0.3, 0.05, 0.6], [0.44, 1.95, 0.0], 0x17131F).kugel([0.08, 0.1, 0.1], [0.5, 2.1, 0.0], 7, f),
    }
}
pub fn bein(art: usize) -> Bau { let (h, s) = [(HAUT, HAUT), (0xE9D8E8, 0x7A3A5A), (0x2B2F45, WEISS), (0xE8E2D6, 0x3A2418)][art]; Bau::neu().rund(0.15, 0.19, 0.46, [0.0, -0.46, 0.0], 10, h).kugel([0.25, 0.13, 0.17], [0.08, -0.48, 0.0], 9, s) }
/// Arm zeigt nach +x, Drehpunkt Schulter. Jede Waffe hat ihr Stueck fuer die rechte und die linke Hand.
pub fn arm(art: usize, f: u32, m: WaffenModell, links: bool) -> Bau {
    use WaffenModell::*; let c = [HAUT, f, f, 0x24406E][art];
    let b = Bau::neu().setz(0.0, 0.0, 0.0, 0.0, 0.0, -90.0).rund(0.13, 0.11, 0.46, [0.0, 0.0, 0.0], 9, c).null().kugel([0.14, 0.14, 0.14], [0.52, 0.0, 0.0], 9, HAUT);
    match (m, links) {
        (Pistolen, _) => b.quader([0.14, 0.26, 0.11], [0.56, 0.02, 0.0], HOLZ).quader([0.62, 0.17, 0.14], [0.84, 0.16, 0.0], 0x5E6B7E).quader([0.2, 0.08, 0.15], [1.08, 0.17, 0.0], GOLD),
        (Katanas, _) => b.quader([0.34, 0.08, 0.08], [0.56, 0.0, 0.0], 0x1E1826).quader([0.06, 0.26, 0.2], [0.74, 0.0, 0.0], GOLD).quader([1.25, 0.11, 0.04], [1.4, 0.03, 0.0], 0xE8F0F8).quader([0.2, 0.06, 0.04], [2.05, 0.08, 0.0], 0xE8F0F8),
        (Gyoza, true) => b.rund(0.34, 0.4, 0.16, [0.72, 0.02, 0.0], 12, 0xC9A06A).kugel([0.15, 0.1, 0.1], [0.66, 0.22, 0.08], 8, 0xFBF1DF).kugel([0.15, 0.1, 0.1], [0.82, 0.22, -0.08], 8, 0xFBF1DF),
        (Gyoza, false) => b.kugel([0.22, 0.14, 0.13], [0.66, 0.08, 0.0], 9, 0xFBF1DF),
        (Nudelholz, false) => b.setz(0.6, 0.0, 0.0, 0.0, 0.0, -90.0).rund(0.05, 0.05, 0.3, [0.0, 0.0, 0.0], 8, ROT).rund(0.16, 0.16, 0.95, [0.0, 0.3, 0.0], 12, 0xD9A066).rund(0.05, 0.05, 0.2, [0.0, 1.25, 0.0], 8, ROT).null(),
        (Platten, l) => b.setz(0.7, 0.05, 0.0, if l { 0.0 } else { 60.0 }, 0.0, 0.0).rund(0.38, 0.38, 0.05, [0.0, 0.0, 0.0], 18, 0x17131F).rund(0.14, 0.14, 0.07, [0.0, 0.0, 0.0], 12, f).null(),
        (Peitsche, false) => b.quader([0.4, 0.09, 0.09], [0.66, 0.0, 0.0], HOLZ).kugel([0.5, 0.06, 0.06], [1.2, -0.05, 0.0], 8, 0xF7D77A).kugel([0.5, 0.06, 0.06], [1.9, -0.18, 0.12], 8, 0xF7D77A).kugel([0.5, 0.06, 0.06], [1.2, -0.02, 0.12], 8, 0xF2C04A).kugel([0.5, 0.06, 0.06], [1.9, -0.2, -0.08], 8, 0xF2C04A),
        (Harpune, false) => b.quader([1.2, 0.14, 0.14], [0.9, 0.08, 0.0], HOLZ).quader([0.2, 0.26, 0.1], [0.56, -0.02, 0.0], 0x5A3524).quader([0.8, 0.06, 0.06], [1.7, 0.1, 0.0], STAHL).setz(2.1, 0.1, 0.0, 0.0, 0.0, -90.0).rund(0.14, 0.0, 0.34, [0.0, 0.0, 0.0], 6, 0xE8F0F8).null(),
        (Anker, false) => b.setz(0.6, 0.0, 0.0, 0.0, 0.0, -90.0).rund(0.07, 0.07, 1.3, [0.0, 0.0, 0.0], 8, 0x596375).quader([0.1, 0.1, 0.7], [0.0, 0.2, 0.0], 0x596375).quader([0.14, 0.16, 1.1], [0.0, 1.3, 0.0], 0x596375).quader([0.14, 0.34, 0.16], [0.0, 1.14, 0.5], 0x596375).quader([0.14, 0.34, 0.16], [0.0, 1.14, -0.5], 0x596375).null(),
        _ => b,
    }
}
pub fn essen(m: EssenModell) -> Bau {
    use EssenModell::*; let b = Bau::neu();
    match m {
        Reisball => b.rund(0.42, 0.12, 0.62, [0.0, 0.0, 0.0], 3, WEISS).quader([0.28, 0.24, 0.3], [0.0, 0.12, 0.0], 0x274D38),
        Rolle => b.setz(0.0, 0.2, 0.0, 90.0, 20.0, 0.0).rund(0.2, 0.2, 0.75, [0.0, -0.37, 0.0], 10, 0xD98C35).null().setz(0.1, 0.52, 0.0, 90.0, -30.0, 0.0).rund(0.2, 0.2, 0.7, [0.0, -0.35, 0.0], 10, 0xE7A049),
        Bao => b.kugel([0.42, 0.34, 0.42], [0.0, 0.32, 0.0], 12, 0xFBF1DF).rund(0.12, 0.04, 0.14, [0.0, 0.6, 0.0], 8, 0xE9D3B0),
        Schale => b.rund(0.26, 0.48, 0.36, [0.0, 0.0, 0.0], 12, ROT).rund(0.43, 0.43, 0.06, [0.0, 0.33, 0.0], 12, 0xF2C04A).quader([0.8, 0.05, 0.05], [0.2, 0.44, 0.1], HOLZ).quader([0.8, 0.05, 0.05], [0.2, 0.44, -0.04], HOLZ),
        Sushi => b.rund(0.3, 0.3, 0.32, [0.0, 0.0, 0.2], 10, 0x20352B).rund(0.24, 0.24, 0.35, [0.0, 0.0, 0.2], 10, WEISS).rund(0.1, 0.1, 0.38, [0.0, 0.0, 0.2], 8, 0xF2784B).quader([0.62, 0.22, 0.32], [0.0, 0.12, -0.32], WEISS).quader([0.68, 0.12, 0.36], [0.0, 0.28, -0.32], 0xF58A5B),
        Ente => b.rund(0.6, 0.66, 0.08, [0.0, 0.0, 0.0], 14, WEISS).kugel([0.46, 0.3, 0.32], [0.0, 0.34, 0.0], 12, 0xB4521E).setz(0.4, 0.4, 0.2, 0.0, 0.0, -60.0).rund(0.08, 0.14, 0.4, [0.0, 0.0, 0.0], 8, 0x9C4318).null().kugel([0.16, 0.12, 0.2], [-0.2, 0.4, 0.3], 8, 0xC9682B),
        Schoko => b.rund(0.05, 0.05, 0.5, [0.0, 0.0, 0.0], 6, HOLZ).kugel([0.32, 0.34, 0.32], [0.0, 0.55, 0.0], 10, 0x5A2C18).kugel([0.2, 0.14, 0.2], [0.0, 0.84, 0.0], 8, 0x4FB04A),
        Ei => b.kugel([0.34, 0.2, 0.44], [0.0, 0.2, 0.0], 12, WEISS).kugel([0.2, 0.16, 0.22], [0.0, 0.3, 0.03], 10, 0xF7A928),
        Spiess => b.setz(0.0, 0.3, 0.0, 0.0, 35.0, 0.0).quader([1.5, 0.06, 0.06], [0.0, 0.0, 0.0], 0xE9CF9A).kugel([0.2, 0.17, 0.2], [-0.32, 0.0, 0.0], 8, 0xC9772E).kugel([0.22, 0.18, 0.21], [0.02, 0.0, 0.0], 8, 0xB7601F).kugel([0.2, 0.17, 0.2], [0.36, 0.0, 0.0], 8, 0xC9772E),
        Steak => b.rund(0.62, 0.66, 0.08, [0.0, 0.0, 0.0], 14, DUNKEL).kugel([0.5, 0.17, 0.36], [0.0, 0.2, 0.0], 12, 0x9C3B2A).kugel([0.16, 0.1, 0.14], [0.26, 0.31, 0.08], 8, 0xF7E6CF).quader([0.5, 0.04, 0.05], [-0.05, 0.36, -0.1], 0x5A1F16).quader([0.5, 0.04, 0.05], [-0.05, 0.36, 0.08], 0x5A1F16),
        Tempura => b.setz(0.0, 0.26, 0.0, 0.0, -25.0, 10.0).kugel([0.5, 0.2, 0.22], [0.0, 0.0, 0.0], 9, 0xEDB24A).kugel([0.2, 0.16, 0.2], [-0.3, 0.1, 0.05], 8, 0xF6C767).quader([0.3, 0.06, 0.3], [0.58, 0.02, 0.0], 0xF2603C),
    }
}
pub fn trank(f: u32) -> Bau { Bau::neu().rund(0.24, 0.24, 0.62, [0.0, 0.0, 0.0], 12, f).rund(0.25, 0.25, 0.16, [0.0, 0.22, 0.0], 12, WEISS).rund(0.2, 0.17, 0.08, [0.0, 0.62, 0.0], 12, STAHL) }
pub fn dose(f: u32) -> Bau { Bau::neu().rund(0.27, 0.27, 0.5, [0.0, 0.0, 0.0], 12, WEISS).rund(0.28, 0.28, 0.2, [0.0, 0.14, 0.0], 12, f).rund(0.22, 0.22, 0.16, [0.0, 0.5, 0.0], 12, f) }
pub const NAEHR: [u32; 3] = [0xE8403A, 0xF5B82E, 0x3F9BE8];
pub fn napf(f: u32) -> Bau { Bau::neu().leuchtet(true).rund(0.66, 0.66, 0.02, [0.0, 0.0, 0.0], 20, f) }
/// 0 bis 7 wie `WaffenModell`, 10 verbrannter Lachs, 11 Flyer, 12 Kurzhantel
pub fn geschoss(art: usize) -> Bau {
    let b = Bau::neu();
    match art {
        0 => b.leuchtet(true).quader([1.1, 0.1, 0.1], [0.0, 0.0, 0.0], 0xFFF0B8).quader([0.4, 0.16, 0.16], [0.4, 0.0, 0.0], 0xFFC83A), 2 => b.kugel([0.34, 0.2, 0.2], [0.0, 0.0, 0.0], 9, 0xFBF1DF).quader([0.5, 0.06, 0.08], [0.0, 0.18, 0.0], 0xE9D3B0),
        4 => b.rund(0.44, 0.44, 0.06, [0.0, 0.0, 0.0], 18, 0x17131F).rund(0.17, 0.17, 0.08, [0.0, 0.0, 0.0], 12, 0x2FBF8A), 6 => b.quader([1.5, 0.07, 0.07], [0.0, 0.0, 0.0], STAHL).quader([0.36, 0.24, 0.08], [0.7, 0.0, 0.0], 0xE8F0F8),
        10 => b.kugel([0.4, 0.13, 0.22], [0.0, 0.0, 0.0], 9, 0x2A1E1C).quader([0.2, 0.06, 0.4], [-0.4, 0.0, 0.0], 0x2A1E1C).leuchtet(true).kugel([0.14, 0.08, 0.1], [0.14, 0.1, 0.0], 6, 0xFF7A2E), 11 => b.quader([0.4, 0.04, 0.3], [0.0, 0.0, 0.0], WEISS).quader([0.3, 0.05, 0.08], [0.0, 0.01, 0.06], ROT),
        12 => b.quader([0.6, 0.1, 0.1], [0.0, 0.0, 0.0], STAHL).kugel([0.2, 0.24, 0.24], [0.32, 0.0, 0.0], 9, 0x3A4252).kugel([0.2, 0.24, 0.24], [-0.32, 0.0, 0.0], 9, 0x3A4252), _ => b.kugel([0.3, 0.3, 0.3], [0.0, 0.0, 0.0], 10, 0xB6F23A),
    }
}
pub fn kiste(a: KistenArt) -> Bau {
    let b = Bau::neu();
    match a {
        KistenArt::Fass => b.rund(0.5, 0.58, 0.55, [0.0, 0.0, 0.0], 12, ROT).rund(0.58, 0.5, 0.55, [0.0, 0.55, 0.0], 12, ROT).rund(0.6, 0.6, 0.1, [0.0, 0.24, 0.0], 12, STAHL).rund(0.6, 0.6, 0.1, [0.0, 0.78, 0.0], 12, STAHL).kugel([0.14, 0.24, 0.1], [0.0, 0.56, 0.55], 7, GOLD).kugel([0.1, 0.16, 0.06], [0.0, 0.52, 0.62], 7, WEISS),
        KistenArt::Kiste => b.quader([1.0, 1.0, 1.0], [0.0, 0.5, 0.0], 0xC98A4B).quader([1.08, 0.16, 1.08], [0.0, 0.1, 0.0], HOLZ).quader([1.08, 0.16, 1.08], [0.0, 0.92, 0.0], HOLZ).quader([0.16, 0.9, 1.08], [0.46, 0.5, 0.0], HOLZ).quader([0.16, 0.9, 1.08], [-0.46, 0.5, 0.0], HOLZ),
        KistenArt::Wagen => b.quader([2.4, 0.9, 1.3], [0.0, 0.85, 0.0], ROT).quader([2.5, 0.12, 1.4], [0.0, 1.34, 0.0], GOLD).kugel([0.5, 0.36, 0.4], [-0.6, 1.5, 0.0], 12, STAHL).kugel([0.46, 0.3, 0.34], [0.5, 1.55, 0.0], 10, 0xB4521E).rund(0.06, 0.06, 1.6, [-1.1, 1.3, -0.5], 6, GOLD).rund(0.06, 0.06, 1.6, [1.1, 1.3, -0.5], 6, GOLD).quader([2.6, 0.1, 1.5], [0.0, 2.9, 0.0], WEISS).quader([2.62, 0.2, 0.08], [0.0, 2.82, 0.74], ROT).setz(-0.8, 0.28, 0.6, 90.0, 0.0, 0.0).rund(0.28, 0.28, 0.14, [0.0, 0.0, 0.0], 12, DUNKEL).setz(0.8, 0.28, 0.6, 90.0, 0.0, 0.0).rund(0.28, 0.28, 0.14, [0.0, 0.0, 0.0], 12, DUNKEL).null(),
    }
}
pub fn auto(f: u32) -> Bau { let mut b = Bau::neu().quader([3.4, 0.8, 1.7], [0.0, 0.72, 0.0], f).quader([1.8, 0.7, 1.5], [-0.2, 1.4, 0.0], f).quader([1.84, 0.46, 1.3], [-0.2, 1.4, 0.0], 0xBFE6F5).quader([1.5, 0.46, 1.54], [-0.2, 1.4, 0.0], 0xBFE6F5).quader([0.1, 0.2, 1.8], [1.7, 0.5, 0.0], 0xD8DEE8).leuchtet(true).kugel([0.08, 0.14, 0.18], [1.7, 0.82, 0.55], 8, 0xFFF3B0).kugel([0.08, 0.14, 0.18], [1.7, 0.82, -0.55], 8, 0xFFF3B0).leuchtet(false); for (x, z) in [(1.05, 0.8), (-1.05, 0.8), (1.05, -0.8), (-1.05, -0.8)] { b = b.setz(x, 0.36, z, 90.0, 0.0, 0.0).rund(0.36, 0.36, 0.24, [0.0, -0.12, 0.0], 12, DUNKEL).rund(0.18, 0.18, 0.28, [0.0, -0.14, 0.0], 10, STAHL).null() } b }
pub fn gefahr(a: GefahrArt, tempel: bool) -> Bau { match a { GefahrArt::Auto => auto(0xF2C23A), GefahrArt::Kugel => if tempel { Bau::neu().setz(0.0, 0.0, 0.0, 90.0, 0.0, 0.0).rund(1.5, 1.5, 1.7, [0.0, -0.85, 0.0], 18, 0x20352B).rund(1.3, 1.3, 1.76, [0.0, -0.88, 0.0], 18, WEISS).rund(0.6, 0.6, 1.82, [0.0, -0.91, 0.0], 14, 0xF2784B).quader([0.6, 1.86, 0.3], [0.75, 0.0, 0.2], 0x8CCB5E) } else { Bau::neu().kugel([1.5, 1.45, 1.5], [0.0, 0.0, 0.0], 9, 0x8D93A6).kugel([0.5, 0.5, 0.5], [0.9, 0.8, 0.5], 6, 0xA4AABB).kugel([0.5, 0.5, 0.5], [-0.8, -0.7, 0.8], 6, 0x7A8096) }, GefahrArt::Nudel => Bau::neu().kugel([1.1, 0.85, 1.1], [0.0, 0.7, 0.0], 14, 0xFBF1DF).rund(0.36, 0.1, 0.36, [0.0, 1.4, 0.0], 9, 0xE9D3B0) } }
pub fn plattform(hx: f32, hz: f32) -> Bau { Bau::neu().quader([hx * 2.0, 0.3, hz * 2.0], [0.0, -0.15, 0.0], 0xD9A066).quader([hx * 2.0 + 0.2, 0.36, 0.24], [0.0, -0.15, hz], ROT).quader([hx * 2.0 + 0.2, 0.36, 0.24], [0.0, -0.15, -hz], ROT).quader([0.24, 0.36, hz * 2.0], [hx, -0.15, 0.0], ROT).quader([0.24, 0.36, hz * 2.0], [-hx, -0.15, 0.0], ROT).kugel([0.7, 0.5, 0.7], [0.0, -0.8, 0.0], 12, GOLD) }
pub fn trampolin() -> Bau { Bau::neu().rund(1.25, 1.1, 0.4, [0.0, 0.0, 0.0], 18, 0x2E86C9).rund(0.98, 0.98, 0.06, [0.0, 0.4, 0.0], 18, WEISS).rund(0.6, 0.6, 0.08, [0.0, 0.41, 0.0], 16, ROT) }
pub fn sichel(f: u32) -> Bau { let mut b = Bau::neu().leuchtet(true); for k in 0..14 { let a = (k as f32 - 6.5) / 6.5; let w = 0.34 * (1.0 - a * a) + 0.02; let q = a * 1.25; b = b.setz(q.cos(), 0.0, -q.sin(), 0.0, q.to_degrees(), 0.0).quader([w, 0.03, 0.2], [0.0, 0.0, 0.0], f) } b.null() }
pub fn ball(f: u32) -> Bau { Bau::neu().leuchtet(true).kugel([1.0, 1.0, 1.0], [0.0, 0.0, 0.0], 12, f) }
pub fn rauch(f: u32) -> Bau { Bau::neu().kugel([1.0, 0.9, 1.0], [0.0, 0.0, 0.0], 9, f) }
pub fn deko(a: DekoArt, tempel: bool, l: f32) -> Bau {
    use DekoArt::*; let b = Bau::neu();
    match a {
        Baum => b.rund(0.26, 0.18, 1.5, [0.0, 0.0, 0.0], 8, 0x7A4B30).kugel([1.15, 0.9, 1.15], [0.0, 2.2, 0.0], 10, 0xF58FB4).kugel([0.8, 0.7, 0.8], [0.6, 2.8, 0.3], 9, 0xFFB0CB).kugel([0.7, 0.6, 0.7], [-0.6, 2.6, -0.4], 9, 0xF7A0C0),
        Busch => b.kugel([0.8, 0.6, 0.8], [0.0, 0.45, 0.0], 9, 0x4E9C4B).kugel([0.5, 0.45, 0.5], [0.6, 0.4, 0.3], 8, 0x5FB25A),
        Bambus => { let mut b = b; for (x, z, h) in [(0.0, 0.0, 4.2), (0.5, 0.4, 3.5), (-0.4, 0.5, 3.8), (0.3, -0.5, 3.1)] { b = b.rund(0.12, 0.1, h, [x, 0.0, z], 7, 0x74B84A).rund(0.14, 0.14, 0.08, [x, h * 0.35, z], 7, 0x4F8F35).rund(0.14, 0.14, 0.08, [x, h * 0.68, z], 7, 0x4F8F35).kugel([0.5, 0.2, 0.28], [x + 0.2, h, z], 7, 0x55A544) } b }
        Stein => b.kugel([0.95, 0.7, 0.85], [0.0, 0.35, 0.0], 7, 0x8D93A6).kugel([0.5, 0.4, 0.5], [0.6, 0.25, 0.5], 6, 0xA4AABB),
        Laterne => b.quader([0.5, 0.3, 0.5], [0.0, 0.15, 0.0], 0x8D93A6).rund(0.14, 0.14, 1.0, [0.0, 0.3, 0.0], 8, 0xA4AABB).leuchtet(true).quader([0.5, 0.45, 0.5], [0.0, 1.5, 0.0], 0xFFD45E).leuchtet(false).rund(0.62, 0.08, 0.4, [0.0, 1.72, 0.0], 4, 0x6C7388),
        Zaun => b.quader([0.2, 1.2, 0.2], [-0.9, 0.6, 0.0], HOLZ).quader([0.2, 1.2, 0.2], [0.9, 0.6, 0.0], HOLZ).quader([2.2, 0.2, 0.14], [0.0, 0.9, 0.0], 0xB97645).quader([2.2, 0.2, 0.14], [0.0, 0.45, 0.0], 0xB97645),
        Saeule => b.quader([1.0, 0.3, 1.0], [0.0, 0.15, 0.0], GOLD).rund(0.38, 0.38, 4.4, [0.0, 0.3, 0.0], 12, ROT).rund(0.42, 0.42, 0.2, [0.0, 1.2, 0.0], 12, GOLD).quader([1.1, 0.3, 1.1], [0.0, 4.8, 0.0], GOLD),
        Tisch => b.rund(0.4, 0.3, 0.8, [0.0, 0.0, 0.0], 10, HOLZ).rund(1.45, 1.45, 0.14, [0.0, 0.8, 0.0], 18, ROT).rund(0.7, 0.7, 0.12, [0.0, 0.94, 0.0], 16, GOLD).kugel([0.3, 0.2, 0.3], [0.1, 1.14, 0.0], 8, 0xB4521E).rund(0.16, 0.26, 0.18, [0.95, 0.94, 0.4], 10, WEISS).rund(0.16, 0.26, 0.18, [-0.9, 0.94, -0.5], 10, WEISS),
        Regal | Kuehlregal => { let k = a == Kuehlregal; let mut b = b.quader([3.0, 2.0, 1.0], [0.0, 1.0, 0.0], if k { 0x4A90C8 } else { 0xC7CEDA }).quader([2.8, 0.6, 1.06], [0.0, 1.5, 0.02], DUNKEL).quader([2.8, 0.6, 1.06], [0.0, 0.7, 0.02], DUNKEL);
            for i in 0..7 { for (j, y) in [0.62, 1.42].into_iter().enumerate() { let c = [ROT, GOLD, 0x4FB04A, 0x57A9DB, 0xE07BC0, 0xF2784B][(i * 3 + j * 2) % 6]; b = if k { b.rund(0.13, 0.11, 0.42, [-1.15 + i as f32 * 0.38, y - 0.1, 0.48], 8, c) } else { b.quader([0.28, 0.4, 0.3], [-1.15 + i as f32 * 0.38, y + 0.08, 0.46], c) } } } b }
        Kasse => b.quader([3.4, 0.95, 1.1], [0.0, 0.48, 0.0], 0xC8443A).quader([3.5, 0.1, 1.2], [0.0, 0.98, 0.0], 0x4A5264).quader([0.6, 0.5, 0.5], [0.9, 1.28, 0.0], DUNKEL).rund(0.36, 0.3, 0.8, [0.6, 0.4, -1.1], 10, 0x3F7FBF).kugel([0.38, 0.38, 0.38], [0.6, 1.6, -1.1], 12, HAUT).kugel([0.42, 0.28, 0.42], [0.6, 1.84, -1.16], 10, 0x6B4A34).quader([0.08, 0.1, 0.08], [0.48, 1.64, -0.74], DUNKEL).quader([0.08, 0.1, 0.08], [0.74, 1.64, -0.74], DUNKEL),
        Toilette => b.quader([1.9, 2.7, 1.5], [0.0, 1.35, 0.0], 0x3C9AD1).quader([1.1, 2.1, 0.1], [0.0, 1.1, 0.76], WEISS).quader([2.1, 0.2, 1.7], [0.0, 2.78, 0.0], WEISS).quader([2.1, 0.2, 1.7], [0.0, 2.78, 0.0], WEISS),
        Tor => { let h = if tempel { GOLD } else { ROT }; b.rund(0.5, 0.42, 5.2, [0.0, 0.0, -l - 0.6], 12, ROT).rund(0.5, 0.42, 5.2, [0.0, 0.0, l + 0.6], 12, ROT).quader([0.9, 0.5, 2.0 * l + 4.5], [0.0, 5.3, 0.0], h).quader([0.6, 0.3, 2.0 * l + 1.0], [0.0, 4.3, 0.0], ROT).quader([1.2, 0.2, 2.0 * l + 5.4], [0.0, 5.65, 0.0], DUNKEL) }
        Statue => b.quader([1.3, 0.5, 1.3], [0.0, 0.25, 0.0], 0x8D93A6).kugel([0.7, 0.62, 0.7], [0.0, 1.0, 0.0], 10, GOLD).kugel([0.4, 0.4, 0.4], [0.1, 1.85, 0.0], 10, GOLD).kugel([0.2, 0.12, 0.2], [0.05, 2.25, 0.0], 8, 0xC98A1E),
        Auto => auto([0x2E86C9, 0xE23C35, 0x35A06A][(l as usize) % 3]),
        Tonne => b.rund(0.44, 0.5, 1.1, [0.0, 0.0, 0.0], 12, 0x4C7A56).rund(0.56, 0.5, 0.16, [0.0, 1.1, 0.0], 12, 0x3A5F43).kugel([0.5, 0.42, 0.5], [0.75, 0.36, 0.2], 9, 0x2B2F45).kugel([0.14, 0.16, 0.14], [0.75, 0.82, 0.2], 6, 0x2B2F45),
        Haus | Haus2 => { let (w, h, f, dach) = if a == Haus { (7.6, 8.5, 0xF0B67F, 0xB5533C) } else { (7.2, 6.2, 0x9CC6D8, 0x4A5A82) }; let mut b = b.quader([w, h, 5.0], [0.0, h / 2.0, 0.0], f).quader([w + 0.5, 0.5, 5.5], [0.0, h + 0.1, 0.0], dach).quader([w, 0.5, 5.1], [0.0, 0.25, 0.0], 0x7A7486);
            for e in 0..((h / 2.4) as i32) { for x in -1..=1 { let y = 1.9 + e as f32 * 2.3; if e == 0 && x == 0 { b = b.quader([1.3, 2.4, 0.2], [0.0, 1.2, 2.5], 0x6B3A2A).kugel([0.08, 0.08, 0.08], [0.4, 1.2, 2.64], 6, GOLD); continue } b = b.quader([1.35, 1.4, 0.16], [x as f32 * 2.2, y, 2.5], WEISS).quader([1.1, 1.14, 0.2], [x as f32 * 2.2, y, 2.52], if (e + x) % 3 == 0 { 0xFFE08A } else { 0x5B7FA6 }) } }
            if a == Haus2 { b.setz(0.0, 3.0, 3.0, 24.0, 0.0, 0.0).quader([w - 0.6, 0.12, 1.5], [0.0, 0.0, 0.0], ROT).null() } else { b } }
        Imbiss => b.quader([6.4, 3.6, 4.4], [0.0, 1.8, 0.0], 0xE9D3B0).quader([5.0, 1.5, 0.2], [0.0, 2.0, 2.2], DUNKEL).quader([5.4, 0.2, 0.9], [0.0, 1.2, 2.5], HOLZ).quader([6.0, 0.14, 1.8], [0.0, 3.1, 2.9], ROT).quader([1.0, 0.16, 1.82], [-2.0, 3.1, 2.9], WEISS).quader([1.0, 0.16, 1.82], [0.0, 3.1, 2.9], WEISS).quader([1.0, 0.16, 1.82], [2.0, 3.1, 2.9], WEISS).quader([6.8, 0.4, 4.8], [0.0, 3.8, 0.0], 0x8E2A2A).leuchtet(true).quader([4.4, 1.0, 0.2], [0.0, 4.6, 1.6], GOLD).leuchtet(false).setz(0.0, 5.6, 0.4, 0.0, 0.0, 90.0).rund(0.5, 0.5, 2.0, [0.0, -1.0, 0.0], 12, 0xB4521E).null(),
        Strassenlampe => b.rund(0.12, 0.08, 4.6, [0.0, 0.0, 0.0], 8, 0x3A4252).quader([0.14, 0.12, 1.2], [0.0, 4.6, 0.5], 0x3A4252).leuchtet(true).kugel([0.28, 0.18, 0.28], [0.0, 4.45, 1.0], 9, 0xFFF0B8),
        Tanne => b.rund(0.2, 0.16, 0.9, [0.0, 0.0, 0.0], 8, 0x7A4B30).rund(1.25, 0.5, 1.2, [0.0, 0.7, 0.0], 9, 0x2F8A58).rund(1.0, 0.35, 1.1, [0.0, 1.6, 0.0], 9, 0x38A066).rund(0.7, 0.0, 1.2, [0.0, 2.5, 0.0], 9, 0x45B474),
        Brunnen => b.rund(2.2, 2.3, 0.7, [0.0, 0.0, 0.0], 18, GOLD).rund(2.0, 2.0, 0.1, [0.0, 0.66, 0.0], 18, 0x5A2C18).rund(0.4, 0.3, 1.2, [0.0, 0.7, 0.0], 10, 0x6B351D).rund(0.4, 1.3, 0.3, [0.0, 1.8, 0.0], 16, 0x5A2C18).rund(0.25, 0.2, 0.9, [0.0, 2.0, 0.0], 10, 0x6B351D).rund(0.3, 0.8, 0.25, [0.0, 2.8, 0.0], 14, 0x5A2C18),
        Wand => b.quader([l, 3.2, 0.5], [0.0, 1.6, 0.0], if tempel { 0x8E2A2A } else { 0xF0DDB8 }).quader([l, 0.35, 0.6], [0.0, 3.3, 0.0], if tempel { GOLD } else { 0xC8443A }),
    }
}
pub fn brocken(f: u32) -> Bau { Bau::neu().quader([0.22, 0.22, 0.22], [0.0, 0.0, 0.0], f) }
pub fn ring() -> Bau { Bau::neu().leuchtet(true).rund(1.0, 1.0, 0.04, [0.0, 0.0, 0.0], 24, 0xFFFFFF) }
