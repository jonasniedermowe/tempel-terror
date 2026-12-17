#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod ablage; mod ansicht; mod anzeige; mod effekt; mod formen; mod ton;
use bevy::{asset::embedded_asset, prelude::*, window::PresentMode};
use regeln::*;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Geraet { Links, Rechts, /// zweiter Wert: PlayStation-Beschriftung
    Pad(Entity, bool) }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Bild { Lobby, Lauf, Pause }
pub struct Platz { pub geraet: Geraet, pub art: usize, pub waffe: usize, pub bereit: bool }
/// Waehlbare Startpunkte: Etappen des Weges, dann Etagen im Tempel
pub const STARTS: [u32; 10] = [1, 2, 3, 5, 7, 9, 11, 16, 21, 26];
#[derive(Resource)] pub struct Welt {
    pub bild: Bild, pub plaetze: Vec<Platz>, pub bots: usize, pub stufe: u32, pub spiel: Option<Spiel>, pub offen: Vec<Eingabe>, pub neu: Vec<Ereignis>,
    pub d: Arc<Daten>, pub s: Arc<Sprueche>, rest: f32, pub stand: ablage::Stand, pub meldung: (String, f32), fertig: bool, pub hinweis: Option<String>, pub uhr: f32, pub fps: (f32, u32, f32), pub start: usize, halt: f32, lupe: f32,
}
impl Welt {
    /// Wie weit zwischen zwei Rechenschritten, 0 bis 1
    pub fn anteil(&self) -> f32 { (self.rest / DT).clamp(0.0, 1.0) }
    /// Zeitfluss: Einfrieren bei Treffern, Zeitlupe beim Bossende, Gedehntes bei zu vielen Pillen
    pub fn tempo(&self) -> f32 { if self.bild == Bild::Pause { return 0.0 } if self.halt > 0.0 { return 0.06 } let m = self.spiel.as_ref().map_or(0.0, |g| { let m: Vec<f32> = g.spieler.iter().filter(|p| !p.bot || self.plaetze.is_empty()).map(|p| p.muede).collect(); m.iter().sum::<f32>() / m.len().max(1) as f32 }); (if self.lupe > 0.0 { 0.35 } else { 1.0 }) * (1.0 - 0.16 * (m - 0.6).clamp(0.0, 3.0)) }
    pub fn team(&self) -> Vec<(usize, bool, usize)> { let mut t: Vec<_> = self.plaetze.iter().map(|p| (p.art, false, p.waffe)).collect(); for _ in 0..self.bots { if let Some(a) = (0..4).find(|a| !t.iter().any(|t| t.0 == *a)) { t.push((a, true, 0)) } } t.truncate(4); t }
    pub fn lobby_figur(&self, i: usize) -> Option<(usize, usize)> { self.team().get(i).map(|t| (t.0, t.2)) }
}
/// Selbstlauf fuer Bilder: TT_TEST="runde=1 sek=12 team=4 bild=/pfad.png phase=lauf"
#[derive(Resource, Default)] struct Probe { sek: f32, bild: String, an: bool, stufe: u32, tasten: bool, pad: bool }

fn main() {
    ablage::start();
    let neben = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.join("spiel.ron"))).and_then(|p| std::fs::read_to_string(p).ok());
    let (d, fehler) = Daten::laden(neben.as_deref()); if let Some(f) = &fehler { ablage::log(f) }
    let (d, s) = (Arc::new(d), Arc::new(Sprueche::laden()));
    let mut w = Welt { bild: Bild::Lobby, plaetze: vec![], bots: 0, stufe: 0, spiel: None, offen: vec![], neu: vec![], d: d.clone(), s: s.clone(), rest: 0.0, stand: ablage::laden(), meldung: (String::new(), 0.0), fertig: false, hinweis: fehler, uhr: 0.0, fps: (0.0, 0, 0.0), start: 0, halt: 0.0, lupe: 0.0 };
    let mut probe = Probe::default();
    if let Ok(t) = std::env::var("TT_TEST") {
        let f = |k: &str| t.split_whitespace().find_map(|x| x.strip_prefix(k)).map(str::to_string); let z = |k: &str, o: f32| f(k).and_then(|x| x.parse().ok()).unwrap_or(o);
        probe = Probe { sek: z("sek=", 8.0), bild: f("bild=").unwrap_or_default(), an: true, stufe: 0, tasten: f("tasten=").is_some(), pad: f("tasten=").as_deref() == Some("pad") };
        if probe.tasten {} else if f("lobby=").is_some() { w.plaetze = vec![Platz { geraet: Geraet::Links, art: 0, waffe: 1, bereit: true }, Platz { geraet: Geraet::Rechts, art: 1, waffe: 0, bereit: false }]; w.bots = 1 } else {
            let team: Vec<_> = (0..z("team=", 4.0) as usize).map(|i| (i % 4, true)).collect(); let mut g = Spiel::neu(d, s, &team, 0, z("saat=", 42.0) as u64, z("runde=", 1.0) as u32);
            for p in &mut g.spieler { p.geld = 60; if f("form=").is_some() { p.naehr = [[100.0, 0.0, 0.0], [0.0, 0.0, 100.0], [30.0, 30.0, 30.0], [0.0, 100.0, 0.0]][p.art]; p.mangel = if p.art == 1 { Some(Mangel::Krampf) } else { None }; p.supps = if p.art == 0 { vec![(0, 3)] } else { vec![] } } }
            match f("phase=").as_deref() { Some("markt") => g.probe_rast(Ort::Supermarkt), Some("wette") => g.probe_rast(Ort::Wette), Some("boss") => g.probe_boss(), Some("karten") => g.probe_karten(), _ => {} }
            for p in &mut g.spieler { p.trip = z("trip=", 0.0); p.muede = z("muede=", 0.0); if f("waffe=").is_some() { p.waffe = 1 } }
            if f("mensch=").is_some() { for (i, g2) in [Geraet::Links, Geraet::Rechts].into_iter().enumerate() { if i < g.spieler.len() { g.spieler[i].bot = false; w.plaetze.push(Platz { geraet: g2, art: i, waffe: 0, bereit: true }) } } }
            w.spiel = Some(g); w.bild = Bild::Lauf;
        }
    }
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(Window { title: "Tempel Terror".into(), resolution: (1600, 900).into(), present_mode: PresentMode::AutoVsync, ..default() }), ..default() }));
    embedded_asset!(app, "toon.wesl"); embedded_asset!(app, "schatten.wesl"); embedded_asset!(app, "rausch.wesl");
    app.add_plugins((MaterialPlugin::<ansicht::Toon>::default(), MaterialPlugin::<ansicht::Schatten>::default(), effekt::EffektPlugin))
        .insert_resource(w).insert_resource(probe)
        .add_systems(Startup, (ansicht::aufbau, anzeige::aufbau, ton::aufbau).chain())
        .add_systems(Update, (probe_tasten, eingaben, simulation, ton::spielen, ton::sprechen, ton::musik, ansicht::abgleich, ansicht::figuren, ansicht::teilchen, ansicht::kamera, anzeige::tafel, anzeige::werte, anzeige::schilder, probe_lauf, aufraeumen).chain())
        .add_systems(PostUpdate, ansicht::schatten.after(bevy::transform::TransformSystems::Propagate))
        .run();
}
fn aufraeumen(mut w: ResMut<Welt>) { w.neu.clear() }

fn eingaben(mut w: ResMut<Welt>, t: Res<ButtonInput<KeyCode>>, pads: Query<(Entity, &Gamepad)>, mut aus: MessageWriter<AppExit>, mut fenster: Single<&mut Window>, mut ab: RemovedComponents<Gamepad>, mut stick: Local<std::collections::HashMap<Entity, (i32, i32)>>) {
    use KeyCode::*; let dr = |k: KeyCode| t.just_pressed(k);
    if dr(F11) { fenster.mode = if matches!(fenster.mode, bevy::window::WindowMode::Windowed) { bevy::window::WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { bevy::window::WindowMode::Windowed } }
    // Stick wie Pfeiltasten: zaehlt einmal je Ausschlag, damit Menues auch mit dem Stick gehen
    let mut kipp = std::collections::HashMap::new();
    for (e, p) in &pads { let s = p.left_stick(); let alt = stick.get(&e).copied().unwrap_or_default(); let q = |x: f32, a: i32| if x.abs() > 0.6 { x.signum() as i32 } else if x.abs() < 0.35 { 0 } else { a }; let neu = (q(s.x, alt.0), q(s.y, alt.1)); kipp.insert(e, (if neu.0 != alt.0 { neu.0 } else { 0 }, if neu.1 != alt.1 { neu.1 } else { 0 })); stick.insert(e, neu); }
    let lies = |g: Geraet, beide: bool| -> (Eingabe, i32) {
        let mut e = Eingabe::default(); let mut hoch = 0;
        // Reihenfolge: springen, trinken, sprinten, Waffe, Kraft
        let mut tasten = |l, r, h, u, b: [&[KeyCode]; 5]| {
            let p = |k: KeyCode| t.pressed(k) as i32 as f32; let an = |i: usize| b[i].iter().any(|k| dr(*k)); let gedr = |i: usize| b[i].iter().any(|k| t.pressed(*k));
            e.richtung = e.richtung + v(p(r) - p(l), p(u) - p(h)); e.links |= dr(l); e.rechts |= dr(r); e.ok |= an(0); e.halten |= gedr(0); e.trinken |= an(1); e.sprint |= gedr(2); e.waffe |= an(3); e.kraft |= an(4); hoch += dr(h) as i32 - dr(u) as i32;
        };
        const R: [&[KeyCode]; 5] = [&[Enter, NumpadEnter], &[Period], &[ControlRight, Comma], &[Slash, Minus], &[ShiftRight]];
        match g {
            Geraet::Links => { tasten(KeyA, KeyD, KeyW, KeyS, [&[Space], &[KeyE], &[ShiftLeft], &[KeyQ], &[KeyF]]); if beide { tasten(ArrowLeft, ArrowRight, ArrowUp, ArrowDown, R) } }
            Geraet::Rechts => tasten(ArrowLeft, ArrowRight, ArrowUp, ArrowDown, R),
            Geraet::Pad(x, _) => if let Ok((_, p)) = pads.get(x) { let s = p.left_stick(); if s.length() > 0.2 { e.richtung = v(s.x, -s.y) } let k = p.dpad(); e.richtung = e.richtung + v(k.x, -k.y);
                use GamepadButton::*; let (kx, ky) = kipp.get(&x).copied().unwrap_or_default(); e.links = p.just_pressed(DPadLeft) || kx < 0; e.rechts = p.just_pressed(DPadRight) || kx > 0; e.sprint = p.pressed(RightTrigger2) || p.pressed(LeftTrigger2) || p.pressed(LeftThumb); e.ok = p.just_pressed(South); e.halten = p.pressed(South); e.trinken = p.just_pressed(West); e.waffe = p.just_pressed(North); e.kraft = p.just_pressed(East) || p.just_pressed(RightTrigger); hoch = p.just_pressed(DPadUp) as i32 - p.just_pressed(DPadDown) as i32 + ky }
        }
        (e, hoch)
    };
    let pause = dr(Escape) || pads.iter().any(|(_, p)| p.just_pressed(GamepadButton::Start));
    match w.bild {
        Bild::Lobby => {
            if dr(Escape) { if let Some(p) = w.plaetze.pop() { let _ = p; } else { aus.write(AppExit::Success); } }
            let mut neu = vec![]; for g in [Geraet::Links, Geraet::Rechts].into_iter().chain(pads.iter().map(|p| Geraet::Pad(p.0, p.1.vendor_id() == Some(0x054c)))) { if !w.plaetze.iter().any(|p| p.geraet == g) && lies(g, false).0.ok { neu.push(g) } }
            for i in 0..w.plaetze.len() {
                let (e, hoch) = lies(w.plaetze[i].geraet, false); let belegt: Vec<usize> = w.plaetze.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, p)| p.art).collect();
                let p = &mut w.plaetze[i]; if !p.bereit { for (an, um) in [(e.links, 3), (e.rechts, 1)] { if an { for _ in 0..4 { p.art = (p.art + um) % 4; if !belegt.contains(&p.art) { break } } } } } if e.waffe && !p.bereit { p.waffe = 1 - p.waffe } if e.ok { p.bereit = !p.bereit }
                if hoch != 0 { w.start = (w.start as i32 + hoch).clamp(0, STARTS.len() as i32 - 1) as usize }
            }
            for g in neu { if w.plaetze.len() < 4 { let art = (0..4).find(|a| !w.plaetze.iter().any(|p| p.art == *a)).unwrap_or(0); w.plaetze.push(Platz { geraet: g, art, waffe: 0, bereit: false }) } }
            if let Some(i) = w.plaetze.iter().position(|p| matches!(p.geraet, Geraet::Pad(e, _) if pads.get(e).map_or(true, |p| p.1.just_pressed(GamepadButton::East)))) { w.plaetze.remove(i); }
            let frei = 4 - w.plaetze.len(); if dr(KeyB) || pads.iter().any(|(_, p)| p.just_pressed(GamepadButton::LeftTrigger)) { w.bots = (w.bots + 1) % (frei + 1) } if dr(KeyT) || pads.iter().any(|(_, p)| p.just_pressed(GamepadButton::Select)) { w.stufe = (w.stufe + 1) % (w.stand.stufe.max(2) + 1) } w.bots = w.bots.min(frei);
            if !w.plaetze.is_empty() && w.plaetze.iter().all(|p| p.bereit) { starte(&mut w) }
        }
        Bild::Pause => { if pause { w.bild = Bild::Lauf } if dr(KeyX) || pads.iter().any(|(_, p)| p.just_pressed(GamepadButton::Select)) { zur_lobby(&mut w) } }
        Bild::Lauf => {
            let weg = ab.read().any(|e| w.plaetze.iter().any(|p| matches!(p.geraet, Geraet::Pad(x, _) if x == e))); if weg { w.meldung = ("Controller getrennt".into(), 3.0) }
            if pause || weg { w.bild = Bild::Pause; return } let allein = !w.plaetze.iter().any(|p| p.geraet == Geraet::Rechts);
            let n = w.spiel.as_ref().map_or(0, |g| g.spieler.len()); w.offen.resize(n, Eingabe::default());
            let ende = w.spiel.as_ref().is_some_and(|g| matches!(g.phase, Phase::Ende { .. }));
            let blatt = w.spiel.as_ref().is_some_and(|g| g.phase == Phase::Karten || g.spieler.iter().any(|p| p.gespraech.is_some()));
            for i in 0..w.plaetze.len() { let (mut e, hoch) = lies(w.plaetze[i].geraet, allein); if blatt { e.links |= hoch > 0; e.rechts |= hoch < 0 } if ende && e.ok && w.uhr > 1.5 { zur_lobby(&mut w); return } let o = &mut w.offen[i]; o.richtung = e.richtung; o.sprint = e.sprint; o.halten = e.halten; o.ok |= e.ok; o.waffe |= e.waffe; o.kraft |= e.kraft; o.trinken |= e.trinken; o.links |= e.links; o.rechts |= e.rechts }
        }
    }
}
fn zur_lobby(w: &mut Welt) { w.spiel = None; w.bild = Bild::Lobby; w.neu.push(Ereignis::Neu); for p in &mut w.plaetze { p.bereit = false } }
fn starte(w: &mut Welt) {
    let alle = w.team(); let team: Vec<(usize, bool)> = alle.iter().map(|t| (t.0, t.1)).collect(); let start = STARTS[w.start];
    let saat = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |t| t.as_nanos() as u64);
    ablage::log(&format!("START Team {team:?} Stufe {} Start {start} Saat {saat}", w.stufe)); let mut g = Spiel::neu(w.d.clone(), w.s.clone(), &team, w.stufe, saat, start); for (p, t) in g.spieler.iter_mut().zip(&alle) { p.waffe = t.2 } w.neu.extend(g.ereignisse.iter().cloned()); w.spiel = Some(g); w.bild = Bild::Lauf; w.fertig = false; w.offen.clear();
}
fn simulation(mut w: ResMut<Welt>, zeit: Res<Time>, mut erst: Local<bool>) {
    let w = &mut *w; let dt = zeit.delta_secs(); w.uhr += dt; w.meldung.1 -= dt; if w.uhr > 3.0 { w.fps.0 += dt; w.fps.1 += 1; w.fps.2 = w.fps.2.max(dt) }
    if !*erst { *erst = true; w.neu.push(Ereignis::Neu) }
    let fluss = w.tempo(); w.halt -= dt; w.lupe -= dt;
    if w.bild == Bild::Lauf { if let Some(g) = &mut w.spiel {
        w.rest = (w.rest + dt * fluss).min(0.1);
        while w.rest >= DT {
            w.rest -= DT; w.offen.resize(g.spieler.len(), Eingabe::default());
            for i in 0..g.spieler.len() { if g.spieler[i].bot { w.offen[i] = bot::denke(g, i) } }
            let vorher = g.phase.clone(); g.schritt(&w.offen); for e in &mut w.offen { *e = Eingabe { richtung: e.richtung, sprint: e.sprint, halten: e.halten, ..default() } } w.neu.append(&mut g.ereignisse);
            if vorher != g.phase { ablage::log(&format!("Runde {} {:?} -> {:?}  {:.0}s kcal {:.0}/{:.0}  FPS {:.0} laengstes Bild {:.0}ms  Leben {:?}", g.runde, vorher, g.phase, g.zeit, g.kcal, g.kcal_ziel, w.fps.1 as f32 / w.fps.0.max(0.01), w.fps.2 * 1000.0, g.spieler.iter().map(|p| p.leben as i32).collect::<Vec<_>>())); w.fps = (0.0, 0, 0.0) }
        }
        if let Phase::Ende { gewonnen } = g.phase { if !w.fertig { w.fertig = true; w.uhr = 0.0; w.stand.laeufe += 1; w.stand.km = w.stand.km.max(g.km() as u32); w.stand.runde = w.stand.runde.max(g.runde); if gewonnen { w.stand.stufe = w.stand.stufe.max(g.stufe + 1) } ablage::sichern(w.stand); ablage::log(&format!("ENDE gewonnen={gewonnen} km={:.1} besiegt={}", g.km(), g.bewertung)) } }
    } }
    for e in &w.neu { match e { Ereignis::Meldung(t) => w.meldung = (t.clone(), 2.4), Ereignis::Tod { art, .. } if art.boss() => { w.halt = 0.12; w.lupe = 1.3 } Ereignis::Knall { pos, gross: true, .. } if w.halt < -0.4 && w.spiel.as_ref().is_some_and(|g| g.spieler.iter().any(|p| p.pos.dist(*pos) < 11.0)) => w.halt = 0.05, _ => {} } }
}
fn probe_lauf(mut p: ResMut<Probe>, w: Res<Welt>, mut c: Commands, mut aus: MessageWriter<AppExit>) {
    if !p.an { return }
    if p.stufe == 0 && w.uhr > p.sek { p.stufe = 1; ablage::log(&format!("PROBE FPS {:.0} laengstes Bild {:.0}ms Gegner {}", w.fps.1 as f32 / w.fps.0.max(0.01), w.fps.2 * 1000.0, w.spiel.as_ref().map_or(0, |g| g.gegner.len()))); if !p.bild.is_empty() { c.spawn(bevy::render::view::screenshot::Screenshot::primary_window()).observe(bevy::render::view::screenshot::save_to_disk(p.bild.clone())); } }
    if p.stufe == 1 && w.uhr > p.sek + 1.5 { aus.write(AppExit::Success); }
}
/// Drueckt im Probelauf dieselben Tasten wie ein Mensch: beitreten, bereit, laufen, Faehigkeit, Karte nehmen
fn probe_tasten(p: Res<Probe>, w: Res<Welt>, mut t: ResMut<ButtonInput<KeyCode>>, mut n: Local<u32>, mut c: Commands, mut pads: Query<&mut Gamepad>) {
    if !p.tasten { return } *n += 1; let n = *n;
    // Nachgestellter Controller neben der Tastatur: gemischtes Team
    if p.pad { if n == 30 { c.spawn(Gamepad::default()); } for mut g in &mut pads {
        use GamepadButton::*; let lauf = w.spiel.is_some() && w.uhr > 6.0; g.digital_mut().clear(); g.digital_mut().release(South);
        if w.spiel.is_none() && (n == 60 || n == 170) || lauf && n % 80 == 0 { g.digital_mut().press(South) }
        let x = if w.spiel.is_none() { if (100..110).contains(&n) { 1.0 } else { 0.0 } } else if lauf { 1.0 } else { 0.0 }; g.analog_mut().set(GamepadAxis::LeftStickX, x); if lauf { g.digital_mut().press(RightTrigger2) }
    } } t.clear_just_pressed(KeyCode::Space); t.release(KeyCode::Space);
    if (w.spiel.is_none() && (n == 120 || n == 200)) || (w.spiel.is_some() && n % 90 == 0) { t.press(KeyCode::Space) }
    if w.spiel.is_some() && w.uhr > 6.0 { t.press(KeyCode::KeyD); if n % 200 < 60 { t.press(KeyCode::KeyW) } else { t.release(KeyCode::KeyW) } }
}
