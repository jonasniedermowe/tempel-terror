//! Zeigt den Spielzustand in 3D. Liest nur, entscheidet nichts.
use crate::{Bild, Welt, effekt::Effekt, formen::{self, Bau, hex}};
use bevy::{asset::RenderAssetUsages, camera::visibility::NoFrustumCulling, core_pipeline::tonemapping::Tonemapping, mesh::{Indices, MeshTag, PrimitiveTopology}, platform::collections::HashSet, prelude::*, render::render_resource::{AsBindGroup, ShaderType}, shader::ShaderRef};
use regeln::*;
use std::{collections::HashMap, f32::consts::{PI, TAU}};

#[derive(ShaderType, Clone, Debug, Default)]
pub struct Param { licht: Vec4, lampen: [Vec4; 4], farben: [Vec4; 4], weg: Vec4, weg2: Vec4, rand: Vec4, misc: Vec4, blitz: Vec4 }
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)] pub struct Toon { #[uniform(0)] p: Param }
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)] pub struct Schatten { #[uniform(0)] p: Param }
impl Material for Toon { fn vertex_shader() -> ShaderRef { "embedded://tempelterror/toon.wesl".into() } fn fragment_shader() -> ShaderRef { "embedded://tempelterror/toon.wesl".into() } fn enable_prepass() -> bool { false } fn enable_shadows() -> bool { false } }
impl Material for Schatten { fn vertex_shader() -> ShaderRef { "embedded://tempelterror/schatten.wesl".into() } fn fragment_shader() -> ShaderRef { "embedded://tempelterror/schatten.wesl".into() } fn enable_prepass() -> bool { false } fn enable_shadows() -> bool { false } }
#[derive(Resource)] pub struct Lager {
    gegner: HashMap<GegnerId, Handle<Mesh>>, essen: HashMap<EssenModell, Handle<Mesh>>, trank: HashMap<Trank, Handle<Mesh>>, schuss: HashMap<usize, Handle<Mesh>>, deko: HashMap<(DekoArt, bool, u32), Handle<Mesh>>, brocken: Vec<Handle<Mesh>>, koerper: Vec<[Handle<Mesh>; 6]>, arme: Vec<[[Handle<Mesh>; 2]; 2]>, dosen: Vec<Handle<Mesh>>, naepfe: Vec<Handle<Mesh>>, ring: Handle<Mesh>,
    kisten: HashMap<KistenArt, Handle<Mesh>>, gefahr: HashMap<(GefahrArt, bool), Handle<Mesh>>, trampolin: Handle<Mesh>, sichel: Vec<Handle<Mesh>>, ball: [Handle<Mesh>; 3], rauch: Handle<Mesh>, warn: Handle<Mesh>, streif: Handle<Mesh>,
    toon: Handle<Toon>, weiss: Handle<Toon>, rot: Handle<Toon>, boden: Handle<Toon>, tiefe: Handle<Toon>, schatten: Handle<Schatten>, farben: Param,
    da: HashMap<(u8, u32), Entity>, spieler: Vec<Figur>, pub wackeln: f32, /// Druckwelle im Bild, 0 bis 1
    pub knall: f32, /// Zoom: Faktor und Rest der Zeit
    zoom: (f32, f32), lobby: Vec<Option<(usize, usize)>>, pub trip: f32, pub muede: f32,
}
/// Spielfigur aus Teilen, dazu weiche Werte nur fuers Auge
struct Figur { wurzel: Entity, mitte: Entity, teile: [Entity; 4], arme: [Entity; 2], beine: [Entity; 2], ring: Entity, waffe: usize, takt: f32, blick: f32, stauch: f32, salto: f32, neig: f32, ziel: f32 }
#[derive(Component)] pub struct Szene;
#[derive(Component)] pub struct Schatt { fest: bool }
#[derive(Component)] pub struct Teilchen { v: Vec3, rest: f32, ganz: f32, art: u8, gr: f32 }
#[derive(Component)] pub struct Auge { ziel: Vec3, pub weit: f32 }
fn lin(h: u32) -> Vec4 { Vec4::from(formen::farbe(h)) }
pub fn ort(p: V2, y: f32) -> Vec3 { vec3(p.x, y, p.y) }
/// Ort zwischen zwei Rechenschritten: dadurch laeuft alles gleichmaessig, egal wie schnell der Bildschirm ist
pub fn zwischen(alt: (V2, f32), p: V2, z: f32, a: f32) -> Vec3 { let w = alt.0.dist(p); if w > 3.0 { return ort(p, z) } ort(alt.0 + (p - alt.0) * a, alt.1 + (z - alt.1) * a) }
const BROCKEN: [u32; 8] = [0x9C6B3F, 0xE9DDC4, 0x2B2438, 0x6C7388, 0xD8DEE8, 0xD93A2B, 0xFFFFFF, 0xF5B82E];
const PLAETZE: [f32; 4] = [-7.27, -2.42, 2.42, 7.27];

pub fn aufbau(mut c: Commands, mut m: ResMut<Assets<Mesh>>, mut t: ResMut<Assets<Toon>>, mut sch: ResMut<Assets<Schatten>>, w: Res<Welt>) {
    let k = 0.045; let ch = &w.d.charaktere;
    let l = Lager {
        gegner: w.d.gegner.iter().map(|g| (g.id, m.add(formen::gegner(g.id).netz(0.04)))).collect(),
        essen: { use EssenModell::*; [Reisball, Rolle, Bao, Schale, Sushi, Ente, Schoko, Ei, Spiess, Steak, Tempura].into_iter().map(|e| (e, m.add(formen::essen(e).netz(k)))).collect() },
        trank: w.d.getraenke.iter().map(|g| (g.id, m.add(formen::trank(hex(g.farbe)).netz(k)))).collect(), schuss: (0..13).map(|i| (i, m.add(formen::geschoss(i).netz(if i == 0 { 0.0 } else { 0.035 })))).collect(), deko: HashMap::new(),
        brocken: BROCKEN.iter().map(|f| m.add(formen::brocken(*f).netz(0.03))).collect(),
        koerper: ch.iter().enumerate().map(|(i, ch)| { let f = hex(ch.farbe); [formen::koerper(i, f).netz(k), formen::kopf(i, f).netz(k), formen::bauch(i, f).netz(k), formen::muskeln(i, f).netz(k), formen::bein(i).netz(k), Bau::neu().leuchtet(true).rund(0.7, 0.7, 0.03, [0.0, 0.0, 0.0], 24, f).netz(0.0)].map(|x| m.add(x)) }).collect(),
        arme: ch.iter().enumerate().map(|(i, ch)| [0, 1].map(|q| [false, true].map(|li| m.add(formen::arm(i, hex(ch.farbe), ch.waffen[q].modell, li).netz(0.035))))).collect(),
        dosen: w.d.supplemente.iter().map(|s| m.add(formen::dose(hex(s.farbe)).netz(k))).collect(), naepfe: formen::NAEHR.iter().map(|f| m.add(formen::napf(*f).netz(0.0))).collect(), ring: m.add(formen::ring().netz(0.0)),
        kisten: [KistenArt::Fass, KistenArt::Kiste, KistenArt::Wagen].into_iter().map(|a| (a, m.add(formen::kiste(a).netz(k)))).collect(), gefahr: [GefahrArt::Auto, GefahrArt::Kugel, GefahrArt::Nudel].into_iter().flat_map(|a| [(a, false), (a, true)]).map(|x| (x, m.add(formen::gefahr(x.0, x.1).netz(0.06)))).collect(),
        trampolin: m.add(formen::trampolin().netz(k)), sichel: ch.iter().map(|c| { let f = c.farbe; m.add(formen::sichel(hex((0.5 + f.0 * 0.5, 0.5 + f.1 * 0.5, 0.5 + f.2 * 0.5))).netz(0.0)) }).collect(), ball: [0xFFF6D6, 0xFFC23A, 0xF2602A].map(|f| m.add(formen::ball(f).netz(0.0))), rauch: m.add(formen::rauch(0x6A6078).netz(0.0)),
        warn: m.add(Bau::neu().leuchtet(true).rund(1.0, 1.0, 0.03, [0.0, 0.0, 0.0], 28, 0xE23C35).rund(0.82, 0.82, 0.04, [0.0, 0.0, 0.0], 28, 0xFF8A5C).netz(0.0)), streif: m.add(Bau::neu().leuchtet(true).quader([3.2, 0.03, 1.0], [0.0, 0.0, 0.0], 0xE23C35).netz(0.0)),
        toon: t.add(Toon::default()), weiss: t.add(Toon::default()), rot: t.add(Toon::default()), boden: t.add(Toon::default()), tiefe: t.add(Toon::default()), schatten: sch.add(Schatten::default()), farben: Param::default(), da: HashMap::new(), spieler: vec![], wackeln: 0.0, knall: 0.0, zoom: (1.0, 0.0), lobby: vec![None; 4], trip: 0.0, muede: 0.0,
    };
    c.spawn((Mesh3d(m.add(Bau::neu().quader([900.0, 0.1, 260.0], [60.0, -4.4, 0.0], 0xFFFFFF).netz(0.0))), MeshMaterial3d(l.tiefe.clone()), NoFrustumCulling));
    c.spawn((Camera3d::default(), Tonemapping::None, Msaa::Sample4, Projection::Perspective(PerspectiveProjection { fov: 0.62, near: 1.0, far: 220.0, ..default() }), Transform::from_xyz(0.0, 24.0, 18.0), Auge { ziel: Vec3::ZERO, weit: 30.0 }, Effekt::default()));
    c.insert_resource(l);
}
/// Boden als Netz: Deckflaechen, Waende nach vorn und zur Seite, dunkle Kanten. Punktfarbe rot = Abstand zur Oberkante.
fn gelaende_netz(g: &Gelaende) -> Mesh {
    let (mut p, mut n, mut c, mut idx): (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 4]>, Vec<u32>) = Default::default();
    let mut flaeche = |q: [[f32; 3]; 4], no: [f32; 3], t: [f32; 4], a: f32| { let z = p.len() as u32; for i in 0..4 { p.push(q[i]); n.push(no); c.push([t[i], 0.0, 0.0, a]) } idx.extend([z, z + 1, z + 2, z, z + 2, z + 3]) };
    let o = [0.0; 4]; let tief = -9.0; let s1 = g.spalten as i32; let rr = REIHEN as i32;
    for s in 0..s1 { for r in 0..rr {
        let h = g.zelle(s, r); if h < -1.0 { continue } let mut x0 = X0 + s as f32 * ZELLE; let mut x1 = x0 + ZELLE; if s == 0 { x0 -= 60.0 } if s == s1 - 1 { x1 += 80.0 } let mut z0 = r as f32 * ZELLE - 12.0; let mut z1 = z0 + ZELLE; if r == 0 { z0 = -70.0 } if r == rr - 1 { z1 = 40.0 }
        flaeche([[x0, h, z1], [x1, h, z1], [x1, h, z0], [x0, h, z0]], [0.0, 1.0, 0.0], o, 1.0); let e = h + 0.012; let k = 0.09;
        let nb = |ds: i32, dr: i32| if r + dr < 0 || r + dr >= rr || s + ds < 0 || s + ds >= s1 { h } else { g.zelle(s + ds, r + dr) };
        let v = nb(0, 1); if v < h { let u = v.max(tief); let t = h - u; flaeche([[x0, u, z1], [x1, u, z1], [x1, h, z1], [x0, h, z1]], [0.0, 0.0, 1.0], [t, t, 0.0, 0.0], 1.0); flaeche([[x0, e, z1], [x1, e, z1], [x1, e, z1 - k], [x0, e, z1 - k]], [0.0, 1.0, 0.0], o, 0.0) }
        let v = nb(0, -1); if v < h { flaeche([[x0, e, z0 + k], [x1, e, z0 + k], [x1, e, z0], [x0, e, z0]], [0.0, 1.0, 0.0], o, 0.0) }
        let v = nb(1, 0); if v < h { let u = v.max(tief); let t = h - u; flaeche([[x1, u, z1], [x1, u, z0], [x1, h, z0], [x1, h, z1]], [1.0, 0.0, 0.0], [t, t, 0.0, 0.0], 1.0); flaeche([[x1 - k, e, z1], [x1, e, z1], [x1, e, z0], [x1 - k, e, z0]], [0.0, 1.0, 0.0], o, 0.0) }
        let v = nb(-1, 0); if v < h { let u = v.max(tief); let t = h - u; flaeche([[x0, u, z0], [x0, u, z1], [x0, h, z1], [x0, h, z0]], [-1.0, 0.0, 0.0], [t, t, 0.0, 0.0], 1.0); flaeche([[x0, e, z1], [x0 + k, e, z1], [x0 + k, e, z0], [x0, e, z0]], [0.0, 1.0, 0.0], o, 0.0) }
    } }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, c).with_inserted_indices(Indices::U32(idx))
}
fn stimmung(w: &Welt) -> (Param, u32) {
    let mut p = Param::default(); let g = w.spiel.as_ref(); let tag = Vec4::new(1.0, 1.0, 1.0, 0.0);
    let (a, b, r, stil, licht, tiefe) = match g.map(|g| &g.phase) {
        None => (0xD6503C, 0xC24232, 0x7C1F28, 1.0, tag, 0x4A2418), Some(Phase::Rast(Ort::Supermarkt)) => (0xF4EBDA, 0xDCE6EE, 0x39405C, 1.0, tag, 0x39405C), Some(Phase::Wettkampf) => (0x9A90C4, 0x877DB2, 0x4A4378, 0.0, Vec4::new(0.52, 0.46, 0.74, 0.9), 0x2A2050), Some(Phase::Rast(Ort::Wette)) => (0xE6C795, 0xD9B57E, 0x8C76A8, 0.0, Vec4::new(0.9, 0.78, 0.92, 0.3), 0x5C6FA8),
        _ => match g.map_or(0, |g| g.biom()) {
            0 => (0x6E7287, 0x666A7F, 0xD9CDB8, 2.0, tag, 0x2F9BB8), 1 => (0xEFD7A0, 0xE2C588, 0x86CB5A, 0.0, tag, 0x3FA9D0), 2 => (0xD6B98A, 0xC7A774, 0x4FA463, 0.0, Vec4::new(0.97, 1.0, 0.95, 0.0), 0x3C97B8), 3 => (0xE8C39A, 0xDBB184, 0xA58FC0, 0.0, Vec4::new(1.0, 0.86, 0.86, 0.2), 0xF2DDE8),
            4 => (0xF0CE88, 0xE3B86C, 0x8A2B34, 1.0, Vec4::new(1.0, 0.97, 0.92, 0.0), 0x5A2C18), 5 => (0xE58B5E, 0xD6774B, 0x6A2236, 1.0, Vec4::new(0.94, 0.86, 0.88, 0.3), 0x7A1F1A), 6 => (0x7FC2C9, 0x6BB0B8, 0x24476A, 1.0, Vec4::new(0.8, 0.84, 0.95, 0.4), 0x1F7F9A), _ => (0xB889C8, 0xA676BA, 0x4A2160, 1.0, Vec4::new(0.62, 0.54, 0.78, 0.8), 0x3A1030) } };
    p.weg = lin(a); p.weg2 = lin(b); p.rand = lin(r); p.licht = licht; p.misc.z = g.map_or(30.0, |g| g.breite); p.misc.w = stil;
    if let Some(g) = g { for (i, s) in g.spieler.iter().enumerate().take(4) { p.lampen[i] = ort(s.pos, 1.0).extend(if s.am_boden { 0.3 } else { 1.0 }); let f = w.d.charaktere[s.art].farbe; p.farben[i] = Vec4::new(0.45 + f.0 * 0.5, 0.45 + f.1 * 0.5, 0.45 + f.2 * 0.5, 1.0) } }
    (p, tiefe)
}
fn spawn_ding(c: &mut Commands, l: &Lager, m: Handle<Mesh>, t: Transform, schatten: bool, fest: bool) -> Entity {
    let e = c.spawn((Mesh3d(m.clone()), MeshMaterial3d(l.toon.clone()), t, MeshTag::default(), Szene)).id(); if schatten { c.spawn((Mesh3d(m), MeshMaterial3d(l.schatten.clone()), Transform::default(), MeshTag::default(), Schatt { fest }, ChildOf(e))); } e
}
fn spawn_figur(c: &mut Commands, l: &Lager, art: usize, waffe: usize) -> Figur {
    let [ko, kp, ba, mu, be, ri] = l.koerper[art].clone(); let wurzel = c.spawn((Transform::default(), Visibility::default(), Szene)).id(); let mitte = c.spawn((Transform::default(), Visibility::default(), ChildOf(wurzel))).id();
    let teil = |c: &mut Commands, m: Handle<Mesh>| { let e = c.spawn((Mesh3d(m.clone()), MeshMaterial3d(l.toon.clone()), Transform::default(), MeshTag::default(), ChildOf(mitte))).id(); c.spawn((Mesh3d(m), MeshMaterial3d(l.schatten.clone()), Transform::default(), MeshTag::default(), Schatt { fest: false }, ChildOf(e))); e };
    let teile = [ko, kp, ba, mu].map(|m| teil(c, m)); let arme = [0, 1].map(|k| teil(c, l.arme[art][waffe][k].clone())); let beine = [teil(c, be.clone()), teil(c, be)];
    let ring = c.spawn((Mesh3d(ri), MeshMaterial3d(l.toon.clone()), Transform::from_xyz(0.0, -60.0, 0.0), Szene)).id();
    Figur { wurzel, mitte, teile, arme, beine, ring, waffe, takt: 0.0, blick: 0.0, stauch: 0.0, salto: 0.0, neig: 0.0, ziel: 0.0 }
}
#[allow(clippy::too_many_arguments)]
pub fn abgleich(mut c: Commands, w: Res<Welt>, mut l: ResMut<Lager>, mut m: ResMut<Assets<Mesh>>, mut t: ResMut<Assets<Toon>>, mut sch: ResMut<Assets<Schatten>>, alle: Query<Entity, With<Szene>>, mut q: Query<(&mut Transform, &mut MeshMaterial3d<Toon>, &mut MeshTag), With<Szene>>, zeit: Res<Time>) {
    let l = &mut *l; let dt = zeit.delta_secs(); let al = w.anteil();
    if w.neu.iter().any(|e| matches!(e, Ereignis::Neu)) {
        for e in &alle { c.entity(e).despawn() } l.da.clear(); l.spieler.clear(); l.lobby = vec![None; 4]; l.zoom = (1.0, 0.0);
        let bm = l.boden.clone(); let boden = |c: &mut Commands, m: &mut Assets<Mesh>, g: &Gelaende| { c.spawn((Mesh3d(m.add(gelaende_netz(g))), MeshMaterial3d(bm.clone()), NoFrustumCulling, Szene)); };
        if w.spiel.is_none() {
            boden(&mut c, &mut m, &Gelaende::neu(60.0));
            let mut ding = |c: &mut Commands, a: DekoArt, x: f32, y: f32, gr: f32| { let n = l.deko.entry((a, false, 0)).or_insert_with(|| m.add(formen::deko(a, false, 0.0).netz(0.06))).clone(); spawn_ding(c, l, n, Transform::from_xyz(x, 0.0, y).with_scale(Vec3::splat(gr)), true, true); };
            for s in [-1.0, 1.0] { for i in 0..4 { ding(&mut c, DekoArt::Saeule, (4.85 * i as f32 + if i == 0 { 0.001 } else { 0.0 }) * s, -5.0, 1.3) } ding(&mut c, DekoArt::Statue, 12.6 * s, -2.5, 1.5) }
            let n = m.add(formen::deko(DekoArt::Wand, true, 90.0).netz(0.06)); spawn_ding(&mut c, l, n, Transform::from_xyz(0.0, 0.0, -7.0).with_scale(vec3(1.0, 2.4, 1.0)), false, true);
            let po = m.add(Bau::neu().rund(1.5, 1.35, 0.3, [0.0, 0.0, 0.0], 28, 0xF5B82E).rund(1.2, 1.2, 0.06, [0.0, 0.3, 0.0], 28, 0x8E2A2A).netz(0.05)); for x in PLAETZE { spawn_ding(&mut c, l, po.clone(), Transform::from_xyz(x, 0.0, 0.0), true, true); }
        }
        if let Some(g) = &w.spiel {
            boden(&mut c, &mut m, &g.gelaende);
            for s in &g.spieler { let f = spawn_figur(&mut c, l, s.art, s.waffe); l.spieler.push(f) }
            let tempel = g.im_tempel(); let b = (g.breite * 10.0) as u32;
            for (i, d) in g.deko.iter().enumerate() { let breit = d.art == DekoArt::Tor; let k = if breit { b } else if d.art == DekoArt::Auto { i as u32 % 3 } else { 0 }; let n = l.deko.entry((d.art, tempel && breit, k)).or_insert_with(|| m.add(formen::deko(d.art, tempel, if breit { g.breite } else { k as f32 }).netz(0.05))).clone(); spawn_ding(&mut c, l, n, Transform::from_translation(ort(d.pos, d.z)).with_rotation(Quat::from_rotation_y(d.dreh)).with_scale(Vec3::splat(d.gross)), !matches!(d.art, DekoArt::Haus | DekoArt::Haus2 | DekoArt::Imbiss), true); }
            if matches!(g.phase, Phase::Rast(Ort::Supermarkt)) || tempel && g.phase == Phase::Lauf { let lang = g.laenge + 60.0; let n = m.add(formen::deko(DekoArt::Wand, tempel, lang).netz(0.06)); spawn_ding(&mut c, l, n, Transform::from_xyz(g.laenge / 2.0, 0.0, -g.breite - if tempel { 3.4 } else { 0.9 }).with_scale(vec3(1.0, if tempel { 2.4 } else { 1.0 }, 1.0)), false, true); }
            if g.phase == Phase::Rast(Ort::Wette) { let n = l.ring.clone(); spawn_ding(&mut c, l, n, Transform::from_translation(ort(WETTE, 0.04)).with_scale(vec3(3.2, 1.0, 3.2)), false, true); }
            for t in &g.trampoline { let h = g.gelaende.hoehe(*t); spawn_ding(&mut c, l, l.trampolin.clone(), Transform::from_translation(ort(*t, h)), true, true); }
        }
    }
    let (mut p, tiefe) = stimmung(&w); p.misc.x = w.uhr;
    let (tr, mu) = w.spiel.as_ref().map_or((0.0, 0.0), |g| { let m: Vec<_> = g.spieler.iter().filter(|s| !s.bot || w.plaetze.is_empty()).collect(); (m.iter().map(|s| s.trip).fold(0.0, f32::max), m.iter().map(|s| s.muede).fold(0.0, f32::max)) });
    l.trip += (tr / 5.0 - l.trip) * (dt * 2.5).min(1.0); l.muede += ((mu / 3.2).min(1.0) - l.muede) * (dt * 1.5).min(1.0); p.misc.y = if l.trip > 0.01 { l.trip } else { 0.0 }; l.farben = p.clone(); l.knall = (l.knall - dt * 2.6).max(0.0);
    for (h, b) in [(&l.toon, Vec4::ZERO), (&l.weiss, Vec4::new(1.0, 1.0, 1.0, 0.8)), (&l.rot, Vec4::new(1.0, 0.12, 0.05, 0.35 + 0.3 * (w.uhr * 24.0).sin())), (&l.boden, Vec4::new(0.0, 0.0, 0.0, 2.0)), (&l.tiefe, lin(tiefe).truncate().extend(3.0))] { if let Some(mut x) = t.get_mut(h) { x.p = Param { blitz: b, ..p.clone() } } }
    if let Some(mut x) = sch.get_mut(&l.schatten) { x.p = p }
    // Vorhalle: je Platz die gewaehlte Figur auf ihrem Podest
    if w.spiel.is_none() {
        if l.spieler.len() < 4 { for _ in l.spieler.len()..4 { let f = spawn_figur(&mut c, l, 0, 0); l.spieler.push(f) } l.lobby = vec![Some((0, 0)); 4] }
        for i in 0..4 { let soll = w.lobby_figur(i); if let Some(s) = soll { if l.lobby[i] != Some(s) { let alt = &l.spieler[i]; c.entity(alt.wurzel).despawn(); c.entity(alt.ring).despawn(); l.spieler[i] = spawn_figur(&mut c, l, s.0, s.1); l.spieler[i].stauch = 0.5; l.lobby[i] = Some(s) } } }
        return
    }
    let Some(g) = &w.spiel else { return }; let mut lebt: HashSet<(u8, u32)> = default();
    let marke = |takt: f32, aus: f32, heb: f32| -> u32 { ((takt.rem_euclid(1.0) * 63.9) as u32) | (((aus.clamp(0.0, 1.0)) * 31.0) as u32) << 6 | (((heb.clamp(0.0, 1.0)) * 31.0) as u32) << 11 };
    for x in &g.gegner {
        let key = (0, x.id); lebt.insert(key); let boss = x.art.boss(); let gr = if boss { x.radius * 1.45 } else { (x.radius / 0.5).powf(0.75) * 1.02 };
        let heb = match x.lage { 1 | 3 => 1.0, _ => if !x.steht { 0.8 } else { 0.0 } }; let aus = if x.art == GegnerId::Roller { 0.0 } else { (x.laeuft / 6.0).min(1.0) }; let mk = marke(w.uhr * (1.2 + x.laeuft * 0.16) / gr.sqrt() + x.id as f32 * 0.37, aus, heb);
        let mut tr = Transform::from_translation(zwischen(x.alt, x.pos, x.z, al)).with_rotation(Quat::from_rotation_y(-x.blick) * Quat::from_rotation_z(-0.012 * x.laeuft)).with_scale(if x.lage == 1 { vec3(1.1, 0.88, 1.1) * gr } else { Vec3::splat(gr) });
        if x.art == GegnerId::Tuersteher { tr.translation.y += 0.0 }
        if let Some(e) = l.da.get(&key) { if let Ok((mut a, mut mat, mut tag)) = q.get_mut(*e) { tr.rotation = a.rotation.slerp(tr.rotation, 1.0 - (-14.0 * dt).exp()); *a = tr; tag.value = mk; let soll = if x.blitz > 0.0 && (!boss || (w.uhr * 9.0).fract() < 0.22) { &l.weiss } else if x.lage == 1 || x.lage == 3 { &l.rot } else { &l.toon }; if mat.0 != *soll { mat.0 = soll.clone() } } } else { let e = spawn_ding(&mut c, l, l.gegner[&x.art].clone(), tr, true, false); l.da.insert(key, e); }
    }
    for x in &g.geschosse {
        let key = (1, x.id); lebt.insert(key); let flach = Quat::from_rotation_y(-x.tempo.y.atan2(x.tempo.x)); let dreh = match x.modell { 0 | 6 => flach * Quat::from_rotation_z((x.vz / x.tempo.len().max(1.0)).atan()), 4 => Quat::from_rotation_x(0.25) * Quat::from_rotation_y(w.uhr * 24.0), 12 => flach * Quat::from_rotation_z(-w.uhr * 14.0), _ => flach * Quat::from_rotation_y((w.uhr * 9.0 + x.id as f32).sin()) }; let rueck = (1.0 - al) * DT; let tr = Transform::from_translation(ort(x.pos - x.tempo * rueck, x.z - x.vz * rueck)).with_rotation(dreh);
        if let Some(e) = l.da.get(&key) { if let Ok((mut a, ..)) = q.get_mut(*e) { *a = tr } } else { let n = l.schuss.get(&x.modell).or(l.schuss.get(&0)).unwrap().clone(); let e = spawn_ding(&mut c, l, n, tr, true, false); l.da.insert(key, e); }
    }
    for x in &g.funde {
        let key = (2, x.id); lebt.insert(key); let gr = (x.alter * 5.0).min(1.0) * 1.2; let tr = Transform::from_translation(ort(x.pos, x.z + 0.3 + (w.uhr * 2.4 + x.id as f32).sin() * 0.07)).with_rotation(Quat::from_rotation_y(w.uhr * 1.2 + x.id as f32)).with_scale(Vec3::splat(gr));
        if let Some(e) = l.da.get(&key) { if let Ok((mut a, ..)) = q.get_mut(*e) { *a = tr } } else { let n = match x.was { Beute::Essen(i) => l.essen[&w.d.essen[i].modell].clone(), Beute::Trank(t) => l.trank[&t].clone(), Beute::Supplement(i) => l.dosen[i].clone() }; let e = spawn_ding(&mut c, l, n, tr, true, false); if let Beute::Essen(i) = x.was { c.spawn((Mesh3d(l.naepfe[w.d.essen[i].art as usize].clone()), MeshMaterial3d(l.toon.clone()), Transform::from_xyz(0.0, -0.1, 0.0), ChildOf(e))); } l.da.insert(key, e); }
    }
    for x in &g.kisten {
        let key = (3, x.id); lebt.insert(key); let tr = Transform::from_translation(ort(x.pos, x.z)).with_rotation(Quat::from_rotation_y(x.id as f32 * 1.3 * (x.art != KistenArt::Wagen) as u8 as f32)).with_scale(Vec3::splat(if x.blitz > 0.0 { 1.08 } else { 1.0 }));
        if let Some(e) = l.da.get(&key) { if let Ok((mut a, mut mat, _)) = q.get_mut(*e) { *a = tr; let soll = if x.blitz > 0.0 { &l.weiss } else { &l.toon }; if mat.0 != *soll { mat.0 = soll.clone() } } } else { let e = spawn_ding(&mut c, l, l.kisten[&x.art].clone(), tr, true, false); l.da.insert(key, e); }
    }
    for x in &g.gefahren {
        // Vorwarnung am Boden: roter Kreis oder Streifen
        let hb = g.gelaende.hoehe(x.pos).max(0.0); if x.art == GefahrArt::Nudel || x.art == GefahrArt::Auto && x.warte > 0.0 { let key = (5, x.id); lebt.insert(key); let an = 0.85 + 0.15 * (w.uhr * 16.0).sin(); let tr = if x.art == GefahrArt::Nudel { Transform::from_translation(ort(x.pos, hb + 0.05)).with_scale(vec3(x.radius * an, 1.0, x.radius * an)) } else { Transform::from_translation(ort(v(x.pos.x, 0.0), 0.05)).with_scale(vec3(an, 1.0, g.breite * 2.0 * (1.0 - x.warte * 0.4).max(0.1))) };
            if let Some(e) = l.da.get(&key) { if let Ok((mut a, ..)) = q.get_mut(*e) { *a = tr } } else { let n = if x.art == GefahrArt::Nudel { l.warn.clone() } else { l.streif.clone() }; let e = spawn_ding(&mut c, l, n, tr, false, true); l.da.insert(key, e); } }
        if x.warte > 0.0 { continue } let key = (4, x.id); lebt.insert(key); let o = zwischen(x.alt, x.pos, x.z, al);
        let tr = match x.art { GefahrArt::Auto => Transform::from_translation(o).with_rotation(Quat::from_rotation_y(-x.tempo.y.atan2(x.tempo.x))), GefahrArt::Kugel => Transform::from_translation(o + Vec3::Y * 1.5).with_rotation(Quat::from_rotation_z(-x.pos.x / 1.5)), GefahrArt::Nudel => Transform::from_translation(o).with_scale(Vec3::splat(1.2)) };
        if let Some(e) = l.da.get(&key) { if let Ok((mut a, ..)) = q.get_mut(*e) { *a = tr } } else { let e = spawn_ding(&mut c, l, l.gefahr[&(x.art, g.im_tempel())].clone(), tr, true, false); l.da.insert(key, e); }
    }
    for (i, x) in g.plattformen.iter().enumerate() { let key = (6, i as u32); lebt.insert(key); let tr = Transform::from_translation(zwischen((x.alt, x.z), x.pos, x.z, al)); if let Some(e) = l.da.get(&key) { if let Ok((mut a, ..)) = q.get_mut(*e) { *a = tr } } else { let n = m.add(formen::plattform(x.halb.x, x.halb.y).netz(0.05)); let e = spawn_ding(&mut c, l, n, tr, false, true); l.da.insert(key, e); } }
    l.da.retain(|key, e| { let da = lebt.contains(key); if !da { c.entity(*e).despawn() } da });
    // Effekte
    let eins = |c: &mut Commands, m: Handle<Mesh>, t: Transform, v: Vec3, rest: f32, art: u8, gr: f32| { c.spawn((Mesh3d(m), MeshMaterial3d(l.toon.clone()), t.with_scale(Vec3::splat(0.01)), Teilchen { v, rest, ganz: rest, art, gr }, Szene)); };
    let streu = |c: &mut Commands, p: Vec3, n: usize, f: usize, kraft: f32| for i in 0..n { let a = i as f32 * 2.4 + p.x; let h = ((i * 7 + 3) % 5) as f32 * 0.25; eins(c, l.brocken[f].clone(), Transform::from_translation(p).with_rotation(Quat::from_rotation_x(a)), vec3(a.cos() * kraft * (0.6 + h * 0.5), 4.0 + h * 4.0 + kraft * 0.4, a.sin() * kraft * (0.6 + h * 0.5)), 0.55 + h * 0.3, 0, 0.7 + h) };
    let puff = |c: &mut Commands, p: Vec3, n: usize, gr: f32, weit: f32| for i in 0..n { let a = i as f32 * 2.4 + p.z; eins(c, l.rauch.clone(), Transform::from_translation(p + vec3(a.cos(), 0.0, a.sin()) * weit * 0.3), vec3(a.cos() * weit, 1.2, a.sin() * weit), 0.35 + (i % 3) as f32 * 0.1, 3, gr) };
    if (w.uhr * 11.0).fract() < dt * 11.0 && w.bild == Bild::Lauf { for s in &g.spieler { if s.steht && s.tempo.len() > if s.sprintet { 1.0 } else { 9.5 } { puff(&mut c, ort(s.pos - s.tempo.norm() * 0.5, s.z + 0.12), 1, if s.sprintet { 0.3 } else { 0.18 }, 0.5) } } }
    let mut kraft = 0.0f32; let mut druck = 0.0f32; let mut zoom = None; let nah = |p: V2| { let m = g.spieler.iter().map(|s| s.pos.dist(p)).fold(f32::MAX, f32::min); (1.0 - m / 26.0).clamp(0.0, 1.0) };
    for e in &w.neu { match e {
        Ereignis::Treffer { pos, z, krit, .. } => { streu(&mut c, ort(*pos, z + 1.0), if *krit { 4 } else { 1 }, if *krit { 7 } else { 6 }, 3.5) }
        Ereignis::Tod { pos, z, art } => { let f = match art { GegnerId::Flyer => 6, GegnerId::Goldjunge => 7, GegnerId::Tuersteher | GegnerId::Grill => 2, GegnerId::Coach | GegnerId::Trainer => 5, _ => 0 }; puff(&mut c, ort(*pos, z + 0.7), if art.boss() { 14 } else { 4 }, if art.boss() { 1.6 } else { 0.55 }, 2.2); streu(&mut c, ort(*pos, z + 0.8), if art.boss() || *art == GegnerId::Goldjunge { 40 } else { 5 }, f, 5.0); if art.boss() { kraft = 1.0; druck = 1.0; zoom = Some((0.72, 1.3)) } }
        Ereignis::Verletzt { wer } => if !g.spieler[*wer].bot { kraft = kraft.max(0.35) },
        Ereignis::Knall { pos, z, radius, gross } => {
            let p = ort(*pos, z + 0.6); let r = *radius; let nah = nah(*pos);
            if *gross || r < 7.5 && r > 1.5 { for i in 0..9usize { let a = i as f32 * 2.4; let d = if i == 0 { Vec3::ZERO } else { vec3(a.cos(), 0.3 + (i % 3) as f32 * 0.35, a.sin()) * r * 0.4 }; eins(&mut c, l.ball[if i == 0 { 0 } else { 1 + i % 2 }].clone(), Transform::from_translation(p + d), d * 1.4, 0.26 + (i % 4) as f32 * 0.07, 2, r * if i == 0 { 0.5 } else { 0.3 }) } puff(&mut c, p + Vec3::Y * 0.8, 8, r * 0.24, r * 0.5); streu(&mut c, p, 14, 2, r * 2.2); streu(&mut c, p, 8, 7, r * 2.0) } else { puff(&mut c, p, 4, 0.5, 2.0) }
            eins(&mut c, l.ring.clone(), Transform::from_translation(ort(*pos, z + 0.1)), Vec3::splat(r * 1.15), 0.32, 1, 1.0); kraft = kraft.max(nah * if *gross { 0.85 } else { 0.35 }); if *gross { druck = druck.max(nah * 0.8); if nah > 0.35 && zoom.is_none() { zoom = Some((0.86, 0.35)) } }
        }
        Ereignis::Schlag { wer } => { let s = &g.spieler[*wer]; let weit = s.waffe(&w.d).reichweite * s.fak(Wert::Reichweite); let r = v(s.blick.cos(), s.blick.sin()); eins(&mut c, l.sichel[s.art].clone(), Transform::from_translation(ort(s.pos + r * 0.2, s.z + 1.0)).with_rotation(Quat::from_rotation_y(-s.blick) * Quat::from_rotation_x(if s.linke_hand() { 0.35 } else { -0.35 })), Vec3::ZERO, 0.14, 4, weit) }
        Ereignis::Schuss { wer } => { let s = &g.spieler[*wer]; if s.waffe(&w.d).modell == WaffenModell::Pistolen { let r = v(s.blick.cos(), s.blick.sin()); eins(&mut c, l.ball[1].clone(), Transform::from_translation(ort(s.pos + r * 1.3 + v(-r.y, r.x) * if s.linke_hand() { 0.42 } else { -0.42 }, s.z + 1.25)), Vec3::ZERO, 0.07, 2, 0.28) } }
        Ereignis::Sprung { wer, doppelt } => { let s = &g.spieler[*wer]; if *doppelt { eins(&mut c, l.ring.clone(), Transform::from_translation(ort(s.pos, s.z + 0.2)), Vec3::splat(1.1), 0.2, 1, 1.0) } else { puff(&mut c, ort(s.pos, s.z + 0.1), 3, 0.26, 1.6) } }
        Ereignis::Landung { wer } => { let s = &g.spieler[*wer]; puff(&mut c, ort(s.pos, s.z + 0.1), 5, 0.28, 2.4) }
        Ereignis::Stampfer { wer } | Ereignis::Trampolin { wer } => { let s = &g.spieler[*wer]; eins(&mut c, l.ring.clone(), Transform::from_translation(ort(s.pos, s.z + 0.1)), Vec3::splat(1.6), 0.24, 1, 1.0); kraft = kraft.max(0.2) }
        Ereignis::Sturz { pos, .. } => { streu(&mut c, ort(*pos, -3.6), 12, 4, 3.0); eins(&mut c, l.ring.clone(), Transform::from_translation(ort(*pos, -4.2)), Vec3::splat(2.4), 0.5, 1, 1.0) }
        Ereignis::Gegessen { wer, .. } => { let s = &g.spieler[*wer]; streu(&mut c, ort(s.pos, s.z + 1.7), 3, 7, 1.8) }
        Ereignis::Ruf { art, .. } if art.boss() => zoom = Some((0.7, 1.4)),
        Ereignis::Meldung(t) if t.ends_with('!') && !t.contains("Wette") => zoom = zoom.or(Some((1.14, 0.9))), _ => {}
    } }
    l.wackeln = l.wackeln.max(kraft); l.knall = l.knall.max(druck); if let Some(z) = zoom { if l.zoom.1 <= 0.0 || z.0 < l.zoom.0 { l.zoom = z } }
}
/// Bodenhoehe unter jedem Schatten, dazu Takt und Ausschlag der Figur
pub fn schatten(w: Res<Welt>, mut q: Query<(&GlobalTransform, &mut MeshTag, &ChildOf, &mut Schatt), Without<Szene>>, eltern: Query<&MeshTag, With<Szene>>) {
    let leer = Gelaende::default(); let g = w.spiel.as_ref(); let ge = g.map_or(&leer, |g| &g.gelaende);
    for (t, mut tag, e, s) in &mut q {
        if s.fest && tag.value != 0 && w.uhr > 1.0 { continue } let o = t.translation(); let p = v(o.x, o.z);
        let mut h = if ge.spalten == 0 { 0.0 } else { let h = ge.hoehe(p); if h > o.y + 1.0 { ge.boden(p, 0.5, o.y + 0.6) } else { h } }; if let Some(g) = g { for q in &g.plattformen { if q.drauf(p) && o.y > q.z - 0.3 { h = h.max(q.z + 0.02) } } }
        let neu = ((h.max(-19.0) + 20.0) * 100.0).round() as u32; let neu = neu << 16 | eltern.get(e.parent()).map_or(0, |t| t.value & 0xFFFF); if tag.value != neu { tag.value = neu }
    }
}
#[allow(clippy::type_complexity)]
pub fn figuren(w: Res<Welt>, mut l: ResMut<Lager>, mut q: Query<(&mut Transform, Option<&mut MeshMaterial3d<Toon>>, Option<&mut Mesh3d>, Option<&mut Visibility>)>, zeit: Res<Time>) {
    let l = &mut *l; let dt = zeit.delta_secs().min(0.05); let al = w.anteil(); let (toon, weiss, arme) = (l.toon.clone(), l.weiss.clone(), l.arme.clone());
    for (i, f) in l.spieler.iter_mut().enumerate() {
        let puppe; let mut weg = false; let s = if let Some(g) = &w.spiel { let Some(s) = g.spieler.get(i) else { continue }; s } else { let a = w.lobby_figur(i); weg = a.is_none(); let a = a.unwrap_or((0, 0)); puppe = Spieler::puppe(a.0, a.1, &w.d); &puppe };
        let lobby = w.spiel.is_none(); let v0 = s.tempo.len(); let lauf = (v0 / 9.0).min(1.25); let glatt = |k: f32| 1.0 - (-k * dt).exp();
        for e in &w.neu { match e { Ereignis::Landung { wer } if *wer == i => f.stauch = 0.32, Ereignis::Stampfer { wer } | Ereignis::Trampolin { wer } if *wer == i => f.stauch = -0.3, Ereignis::Sprung { wer, doppelt } if *wer == i => { f.stauch = -0.26; if *doppelt { f.salto = 1.0 } } _ => {} } }
        f.stauch *= (-9.0 * dt).exp(); f.salto = (f.salto - dt * 2.6).max(0.0); f.takt = (f.takt + dt * v0 * 0.165 / [1.1, 0.85, 1.0, 1.0][s.art]).rem_euclid(1.0); let t = f.takt * TAU; f.ziel += ((s.zieht > 0.0) as u8 as f32 - f.ziel) * glatt(22.0);
        let mut d = (s.blick - f.blick).rem_euclid(TAU); if d > PI { d -= TAU } let alt = f.blick; f.blick += d * glatt(if s.zieht > 0.0 { 30.0 } else { 16.0 }); let kurve = ((f.blick - alt) / dt.max(0.001)).clamp(-6.0, 6.0); f.neig += (kurve * 0.03 * lauf - f.neig) * glatt(10.0);
        let satt = s.satt(&w.d); let [pr, fe, kh] = s.naehr.map(|x| x / 100.0); let dick = 1.0 + 0.1 * satt + 0.34 * fe + 0.24 * pr - 0.1 * kh; let tief = 1.0 + 0.08 * satt + 0.28 * fe + 0.1 * pr - 0.08 * kh; let gross = [1.16, 0.86, 1.0, 1.04][s.art] * if w.spiel.is_none() { 1.25 } else { 1.0 } * (1.0 + 0.14 * pr + 0.07 * fe);
        let pos = if lobby { vec3(PLAETZE[i], 0.36, 0.0) } else { zwischen(s.alt, s.pos, s.z, al) }; let mut boden = pos;
        if let Ok((mut a, _, _, sicht)) = q.get_mut(f.wurzel) {
            let mut r = Quat::from_rotation_y(if lobby { -PI / 2.0 + 0.25 * (w.uhr * 0.7 + i as f32).sin() } else if s.wirbel > 0.0 { w.uhr * 24.0 } else { -f.blick }); let mut o = pos; if s.am_boden { r *= Quat::from_rotation_z(1.5); o.y += 0.45 }
            *a = Transform::from_translation(o).with_rotation(r).with_scale(vec3(gross * (1.0 + f.stauch * 0.6), (gross + 0.06 * kh) * (1.0 - f.stauch), gross * (1.0 + f.stauch * 0.6))); if let Some(mut x) = sicht { let soll = if weg { Visibility::Hidden } else { Visibility::Inherited }; if *x != soll { *x = soll } }
        }
        // Salto beim zweiten Sprung, Bauchrutscher nach vorn, sonst leichte Vorlage beim Laufen
        let rutscht = s.rolle > 0.0; let dreh = if rutscht { Quat::from_rotation_z(-1.45) } else if f.salto > 0.0 { let x = 1.0 - f.salto; Quat::from_rotation_z(-TAU * (x * x * (3.0 - 2.0 * x))) } else { Quat::from_rotation_z(-0.10 * lauf - if s.sprintet { 0.14 } else { 0.0 }) * Quat::from_rotation_x(f.neig) };
        if let Ok((mut a, ..)) = q.get_mut(f.mitte) { let m = vec3(0.0, 1.0, 0.0); *a = Transform::from_translation(m - dreh * m + if rutscht { vec3(0.0, -0.55, 0.0) } else { Vec3::ZERO }).with_rotation(dreh) }
        let luft = !s.steht && !lobby; let huepf = if luft { 0.0 } else { (t * 2.0).cos().abs() * 0.07 * lauf }; let atem = (w.uhr * 2.4 + i as f32).sin() * 0.012 * (1.0 - lauf.min(1.0));
        let blitz = s.schutz > 0.0 && !s.am_boden && s.wirbel <= 0.0 && !rutscht && (w.uhr * 14.0).fract() < 0.5; let soll = if blitz { &weiss } else { &toon }; let bgr = 0.5 + 0.95 * fe + 0.42 * satt + if s.art == 0 { 0.3 } else { 0.0 }; let mgr = 0.5 + 0.9 * pr;
        let mut setz = |e: Entity, t: Transform| if let Ok((mut a, m, ..)) = q.get_mut(e) { *a = t; if let Some(mut m) = m { if m.0 != *soll { m.0 = soll.clone() } } };
        setz(f.teile[0], Transform::from_xyz(0.0, huepf + atem, 0.0).with_scale(vec3(tief, 1.0, dick)).with_rotation(Quat::from_rotation_y(-t.sin() * 0.12 * lauf)));
        setz(f.teile[1], Transform::from_xyz(0.03 * pr, huepf * 0.8 + atem * 1.6 + 0.05 * pr, 0.0).with_rotation(Quat::from_rotation_z(if luft { (s.faellt() * 0.016).clamp(-0.25, 0.2) } else { 0.08 * lauf })));
        setz(f.teile[2], Transform::from_xyz(0.12 + 0.14 * fe, 0.9 + huepf * 1.2, 0.0).with_scale(vec3(bgr, 0.75 + 0.42 * fe + 0.14 * satt, bgr.max(0.7)))); setz(f.teile[3], Transform::from_xyz(0.0, 1.18 + huepf, 0.0).with_scale(vec3(mgr, mgr, mgr.max(0.6) * (1.0 + 0.2 * fe))));
        for (j, e) in f.beine.iter().enumerate() { let k = if j == 0 { 1.0 } else { -1.0 }; let w = if luft { if j == 0 { 0.75 } else { -0.5 } } else { t.sin() * k * 0.95 * lauf.min(1.1) }; let heb = if luft { 0.14 } else { ((t + if j == 0 { PI / 2.0 } else { -PI / 2.0 }).sin().max(0.0)) * 0.16 * lauf }; setz(*e, Transform::from_xyz(0.0, 0.62 + heb, 0.2 * k * dick.sqrt()).with_rotation(Quat::from_rotation_z(w))) }
        // Arme: schwingen beim Laufen, zeigen beim Angriff nach vorn
        let wa = s.waffe(&w.d); let schlag = (s.schlag / 0.2).clamp(0.0, 1.0); let doppelt = matches!(wa.modell, WaffenModell::Pistolen | WaffenModell::Katanas | WaffenModell::Platten);
        for (j, e) in f.arme.iter().enumerate() {
            let links = j == 1; let k = if links { 1.0 } else { -1.0 }; let aktiv = doppelt && s.linke_hand() == links || !doppelt && !links; let ruhe = -0.95 + t.sin() * k * 0.7 * lauf.min(1.1) + if luft { 1.2 } else { 0.0 }; let vorn = f.ziel * if doppelt || !links { 1.0 } else { 0.25 };
            let r = if wa.art == WaffenArt::Schlag { let hieb = if aktiv { schlag } else { 0.0 }; Quat::from_rotation_y(vorn * (k * hieb * 1.5 - k * 0.4)) * Quat::from_rotation_z(ruhe * (1.0 - vorn) + vorn * (0.15 + if hieb > 0.0 { 1.2 * hieb - 0.5 } else { 0.5 })) } else { Quat::from_rotation_y(-k * 0.12 * vorn) * Quat::from_rotation_z(ruhe * (1.0 - vorn) + vorn * if aktiv { schlag * 0.55 } else { 0.0 }) };
            let waffe_neu = f.waffe != s.waffe; if let Ok((mut a, m, n, _)) = q.get_mut(*e) { *a = Transform::from_xyz(0.05 - if aktiv && wa.art == WaffenArt::Wurf { schlag * 0.12 } else { 0.0 }, 1.18 + huepf, (0.4 * dick + 0.1 * pr) * k).with_rotation(r).with_scale(Vec3::splat(1.0 + 0.18 * pr)); if let Some(mut m) = m { if m.0 != *soll { m.0 = soll.clone() } } if waffe_neu { if let Some(mut n) = n { n.0 = arme[s.art][s.waffe][j].clone() } } }
        }
        f.waffe = s.waffe;
        if let Some(g) = &w.spiel { boden.y = g.gelaende.boden(s.pos, 0.3, s.z + 0.5); for q in &g.plattformen { if q.drauf(s.pos) && s.z > q.z - 0.4 { boden.y = boden.y.max(q.z) } } } if let Ok((mut a, ..)) = q.get_mut(f.ring) { let r = if s.am_boden { 0.8 + s.rettung * 2.4 } else { 0.85 }; a.translation = vec3(boden.x, if boden.y < -1.0 || lobby { -60.0 } else { boden.y + 0.045 }, boden.z); a.scale = vec3(r, 1.0, r) }
    }
}
pub fn teilchen(mut c: Commands, mut q: Query<(Entity, &mut Transform, &mut Teilchen)>, zeit: Res<Time>, w: Res<Welt>) {
    let dt = zeit.delta_secs().min(0.05) * w.tempo(); for (e, mut t, mut p) in &mut q { p.rest -= dt; if p.rest <= 0.0 { c.entity(e).try_despawn(); continue } let x = 1.0 - p.rest / p.ganz;
        match p.art {
            1 => { let r = p.v.x * (1.0 - (1.0 - x).powi(2)); t.scale = vec3(r, 1.0, r) }
            2 => { t.translation += p.v * dt; t.scale = Vec3::splat(p.gr * if x < 0.35 { (x / 0.35).sqrt() } else { 1.0 - ((x - 0.35) / 0.65).powi(2) }.max(0.02)) }
            3 => { let v = p.v * dt * (1.0 - x * 0.7); t.translation += v; t.scale = Vec3::splat(p.gr * (0.5 + x).min(1.0) * (1.0 - x * x).max(0.02)) }
            4 => { t.scale = vec3(p.gr, 1.0, p.gr) * (0.85 + 0.15 * x); t.scale.y = 1.0 - x }
            _ => { p.v.y -= 20.0 * dt; t.translation += p.v * dt; t.rotate_x(dt * 9.0); t.scale = Vec3::splat(p.gr * (1.0 - x * x * x)) }
        } }
}
pub fn kamera(mut q: Single<(&mut Transform, &mut Auge, &mut Projection, &mut Effekt)>, w: Res<Welt>, mut l: ResMut<Lager>, zeit: Res<Time>, fenster: Single<&Window>) {
    let dt = zeit.delta_secs(); let al = w.anteil(); let (t, a, pr, ef) = &mut *q; l.wackeln = (l.wackeln - dt * 1.7).max(0.0); l.zoom.1 -= dt;
    // Sichtfeld: Der 16:9-Ausschnitt zeigt immer dasselbe, breitere oder hoehere Bildschirme sehen mehr Welt
    let asp = (fenster.width() / fenster.height().max(1.0)).max(0.5); if let Projection::Perspective(p) = &mut **pr { let f = if asp < 16.0 / 9.0 { 2.0 * ((0.31f32).tan() * (16.0 / 9.0) / asp).atan() } else { 0.62 }; if (p.fov - f).abs() > 0.001 { p.fov = f } }
    if w.spiel.is_none() { **t = Transform::from_xyz(0.0, 3.2, 17.0).looking_at(vec3(0.0, 1.15, 0.0), Vec3::Y); a.ziel = Vec3::ZERO; ef.a = Vec4::ZERO; return }
    let g = w.spiel.as_ref().unwrap(); let mensch = g.spieler.iter().any(|p| !p.bot);
    let ps: Vec<Vec3> = g.spieler.iter().filter(|p| !p.am_boden && (!mensch || !p.bot)).map(|p| zwischen(p.alt, p.pos, if p.steht { p.z } else { p.z.min(g.gelaende.boden(p.pos, 0.5, p.z + 0.5)).max(0.0) * 0.6 + p.z.max(0.0) * 0.4 }, al)).collect(); let ps = if ps.is_empty() { g.spieler.iter().map(|p| ort(p.pos, p.z)).collect() } else { ps };
    let boss: Vec<Vec3> = g.gegner.iter().filter(|x| x.art.boss()).map(|x| zwischen(x.alt, x.pos, x.z, al)).collect(); let gezoomt = l.zoom.1 > 0.0; let alle: Vec<Vec3> = if gezoomt && l.zoom.0 < 0.8 && !boss.is_empty() { boss.clone() } else { ps.iter().chain(boss.iter().filter(|b| ps[0].distance(**b) < 24.0)).copied().collect() };
    let (x0, x1) = alle.iter().fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p.x), m.1.max(p.x))); let n = alle.len() as f32; let (y, z) = (alle.iter().map(|p| p.y).sum::<f32>() / n, alle.iter().map(|p| p.z).sum::<f32>() / n); let vor = ps.iter().map(|_| 0.0).sum::<f32>() + g.spieler.iter().filter(|p| !mensch || !p.bot).map(|p| p.tempo.x).sum::<f32>() / ps.len().max(1) as f32;
    let mitte = if matches!(g.phase, Phase::Rast(_)) { ((x0 + x1) / 2.0).clamp(11.5, (g.laenge - 11.0).max(11.5)) } else { (x0 + x1) / 2.0 }; let ziel = vec3(mitte + if g.phase == Phase::Lauf { 3.0 + (vor * 0.14).clamp(-1.0, 1.6) } else { 0.0 }, 0.6 + y * 0.8, z * 0.4 - 0.2); let weit = (25.0 + (x1 - x0 - 9.0).max(0.0) * 0.85) * if matches!(g.phase, Phase::Rast(_)) { 1.12 } else { 1.0 };
    let k = if a.ziel.distance(ziel) > 40.0 { 1.0 } else { 1.0 - (-(if gezoomt { 8.0 } else { 6.0 }) * dt).exp() }; a.ziel = a.ziel.lerp(ziel, k); let zo = if gezoomt { l.zoom.0 } else { 1.0 }; a.weit += (weit * zo - a.weit) * (1.0 - (-(if gezoomt { 11.0 } else { 2.8 }) * dt).exp());
    let w2 = l.wackeln * l.wackeln; let wa = vec3((w.uhr * 71.0).sin(), (w.uhr * 93.0).sin(), (w.uhr * 57.0).cos()) * w2 * 0.7; let trip = l.trip; let weit = a.weit * (1.0 + (trip * 0.12 + l.muede * 0.06) * (w.uhr * 1.1).sin());
    **t = Transform::from_translation(a.ziel + vec3(0.0, 0.6, 0.8).normalize() * weit + wa).looking_at(a.ziel + wa * 0.6, Vec3::Y); t.rotate_local_z(trip * 0.08 * (w.uhr * 0.9).sin() + l.muede * 0.05 * (w.uhr * 0.5).sin() + w2 * 0.03 * (w.uhr * 64.0).sin());
    ef.a = Vec4::new(w.uhr, l.trip, l.muede, l.knall);
}
