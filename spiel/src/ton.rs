//! Geraeusche, Musik aus dem Ordner `musik` neben dem Programm und die gesprochenen Sprueche.
use crate::{Bild, Welt, ablage}; use bevy::{audio::{AudioSinkPlayback, Volume}, prelude::*}; use regeln::*; use std::{collections::HashMap, path::PathBuf};
#[derive(Resource)] pub struct Toene { t: HashMap<&'static str, Handle<AudioSource>>, zuletzt: HashMap<&'static str, f32>, n: usize, musik: HashMap<String, Vec<PathBuf>>, zuletzt_titel: Vec<PathBuf>, stimme: HashMap<u64, (usize, usize)>, /// Restzeit, in der jemand spricht: Musik leiser
    spricht: f32 }
static STIMME: &[u8] = include_bytes!("../assets/stimme.bin");
macro_rules! toene { ($a:ident, $($n:literal),*) => { HashMap::from([$(($n, $a.add(AudioSource { bytes: include_bytes!(concat!("../assets/ton/", $n, ".wav")).as_slice().into() }))),*]) } }
pub fn aufbau(mut c: Commands, mut a: ResMut<Assets<AudioSource>>) {
    let t = toene!(a, "schlag", "schuss", "treffer", "tod", "au", "karte", "trinken", "gong", "jubel", "kraft", "nein", "eat1", "eat2", "eat3", "burp1", "burp2", "bonk", "crash", "belly1", "land", "jump", "doublejump", "fire_pistol", "katana_attack", "belly_dash", "groundpound_impact", "dodge", "shotgun");
    let mut musik: HashMap<String, Vec<PathBuf>> = HashMap::new(); let neben = std::env::current_exe().ok(); let orte = neben.iter().flat_map(|p| p.ancestors().skip(1).take(5)).flat_map(|p| [p.join("musik"), p.join("Resources/musik"), p.join("spiel/musik")]);
    for o in orte { if let Ok(l) = std::fs::read_dir(&o) { for g in l.flatten() { let mut t: Vec<_> = std::fs::read_dir(g.path()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "ogg") && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))).collect(); t.sort(); if !t.is_empty() { musik.insert(g.file_name().to_string_lossy().into(), t); } } if !musik.is_empty() { break } } }
    ablage::log(&format!("Musik: {} Titel", musik.values().map(Vec::len).sum::<usize>()));
    let u = |o: usize| u32::from_le_bytes(STIMME[o..o + 4].try_into().unwrap()) as usize; let stimme = if STIMME.len() < 4 { HashMap::new() } else { (0..u(0)).map(|i| { let o = 4 + i * 16; (u64::from_le_bytes(STIMME[o..o + 8].try_into().unwrap()), (u(o + 8), u(o + 12))) }).collect() };
    c.insert_resource(Toene { t, zuletzt: HashMap::new(), n: 0, musik, zuletzt_titel: vec![], stimme, spricht: 0.0 })
}
pub fn spielen(mut c: Commands, w: Res<Welt>, mut t: ResMut<Toene>, zeit: Res<Time>) {
    let fluss = (w.tempo().max(0.4) + 1.0) / 2.0;
    for e in &w.neu {
        t.n += 1; let n = t.n; let waffe = |i: usize| w.spiel.as_ref().map_or(WaffenArt::Wurf, |g| g.spieler[i].waffe(&w.d).art); let modell = |i: usize| w.spiel.as_ref().map(|g| g.spieler[i].waffe(&w.d).modell); let _ = &waffe;
        let (name, laut, pause) = match e {
            Ereignis::Treffer { .. } => ("treffer", 0.16, 0.06), Ereignis::Tod { art, .. } if art.boss() => ("groundpound_impact", 1.0, 0.1), Ereignis::Tod { .. } => ("tod", 0.28, 0.07), Ereignis::Verletzt { .. } => ("au", 0.45, 0.1), Ereignis::Schlag { wer } => if modell(*wer) == Some(WaffenModell::Katanas) { ("katana_attack", 0.4, 0.1) } else { ("schlag", 0.35, 0.08) }, Ereignis::Schuss { wer } => if modell(*wer) == Some(WaffenModell::Pistolen) { ("fire_pistol", 0.16, 0.07) } else { ("schuss", 0.16, 0.07) },
            Ereignis::Gegessen { .. } => (["eat1", "eat2", "eat3"][n % 3], 0.4, 0.14), Ereignis::Aufgehoben { .. } | Ereignis::Gekauft { .. } | Ereignis::Waffe { .. } => ("karte", 0.45, 0.05), Ereignis::Getrunken { .. } | Ereignis::Supplement { .. } => ("trinken", 0.55, 0.1), Ereignis::Faehigkeit { wer } => if w.spiel.as_ref().is_some_and(|g| g.spieler[*wer].art == 0) { ("belly_dash", 0.7, 0.1) } else { ("kraft", 0.5, 0.05) },
            Ereignis::Knall { gross: true, .. } => ("groundpound_impact", 0.85, 0.09), Ereignis::Knall { .. } => ("crash", 0.4, 0.1), Ereignis::Sprung { doppelt, .. } => if *doppelt { ("doublejump", 0.4, 0.05) } else { ("jump", 0.35, 0.05) }, Ereignis::Landung { .. } => ("land", 0.35, 0.08), Ereignis::Trampolin { .. } => ("dodge", 0.6, 0.05), Ereignis::Stampfer { .. } => ("bonk", 0.5, 0.05), Ereignis::Sturz { .. } => ("burp2", 0.6, 0.2),
            Ereignis::Umgefallen { .. } => ("bonk", 0.7, 0.1), Ereignis::Aufgestanden { .. } => ("burp1", 0.6, 0.1), Ereignis::Geschafft => ("jubel", 0.6, 0.1), Ereignis::Neu => ("gong", 0.4, 0.5), Ereignis::Nein { .. } => ("nein", 0.35, 0.1), _ => continue,
        };
        let jetzt = zeit.elapsed_secs(); if t.zuletzt.get(name).is_some_and(|z| jetzt - z < pause) { continue } t.zuletzt.insert(name, jetzt);
        c.spawn((AudioPlayer::new(t.t[name].clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(laut)).with_speed((0.92 + (n * 37 % 17) as f32 * 0.01) * fluss)));
    }
}
#[derive(Component)] pub struct Redet { wichtig: bool }
/// Stimme K liest jede Sprechblase vor. Wer spielt, geht vor: Rufe der Gegner warten, bis niemand redet.
pub fn sprechen(mut c: Commands, w: Res<Welt>, mut t: ResMut<Toene>, mut a: ResMut<Assets<AudioSource>>, laufend: Query<(Entity, &Redet)>, zeit: Res<Time>) {
    t.spricht -= zeit.delta_secs(); if !laufend.is_empty() { t.spricht = 0.25 }
    for e in &w.neu {
        let (wer, text, wichtig) = match e { Ereignis::Spruch { wer, text } => (w.spiel.as_ref().map_or(0, |g| g.spieler[*wer].art).to_string(), text, true), Ereignis::Ruf { art, text, .. } => (format!("{art:?}"), text, false), Ereignis::Kasse { text, .. } => ("Kasse".into(), text, true), _ => continue };
        if !wichtig && !laufend.is_empty() { continue } let h = format!("{wer}|{text}").bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
        let Some(&(o, l)) = t.stimme.get(&h) else { continue }; for (e, r) in &laufend { if !r.wichtig || laufend.iter().count() > 1 { c.entity(e).try_despawn(); } }
        let tempo = w.tempo().max(0.55); c.spawn((AudioPlayer::new(a.add(AudioSource { bytes: STIMME[o..o + l].into() })), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(if wichtig { 1.0 } else { 0.6 })).with_speed(tempo), Redet { wichtig }));
    }
}
#[derive(Component)] pub struct Musik { gruppe: String, weg: bool, laut: f32 }
pub fn musik(mut c: Commands, w: Res<Welt>, mut t: ResMut<Toene>, mut a: ResMut<Assets<AudioSource>>, mut q: Query<(Entity, &mut Musik, Option<&mut AudioSink>)>, zeit: Res<Time>, mut saat: Local<u64>) {
    if t.musik.is_empty() || w.uhr < 0.3 && w.spiel.is_none() { return } let dt = zeit.delta_secs();
    let soll = match &w.spiel { None => "menue", Some(g) => match g.phase { Phase::Rast(Ort::Supermarkt) => "supermarkt", Phase::Wettkampf => "kampf", _ if g.gegner.iter().any(|x| x.art.boss()) => "kampf", _ => if g.im_tempel() { "tempel" } else { "weg" } } };
    let (trip, muede) = w.spiel.as_ref().map_or((0.0, 0.0), |g| g.spieler.iter().filter(|p| !p.bot || w.plaetze.is_empty()).fold((0.0f32, 0.0f32), |m, p| (m.0.max(p.trip), m.1.max(p.muede))));
    let voll = if t.spricht > 0.0 { 0.16 } else if w.bild == Bild::Pause { 0.12 } else { 0.3 }; let mut da = false;
    for (e, mut m, sink) in &mut q {
        // Karten und Wetten unterbrechen kein laufendes Stueck des Weges
        if m.gruppe != soll { m.weg = true } let ziel = if m.weg { 0.0 } else { voll }; m.laut += (ziel - m.laut) * (dt * if m.weg { 2.2 } else { 3.0 }).min(1.0);
        if let Some(mut s) = sink { s.set_volume(Volume::Linear(m.laut)); s.set_speed((1.0 + trip * 0.018 * (w.uhr * 1.3).sin() + trip * 0.008 * (w.uhr * 5.1).sin()) * (1.0 - 0.09 * (muede - 0.6).clamp(0.0, 3.0)) * if w.tempo() < 0.4 && w.bild == Bild::Lauf { 0.8 } else { 1.0 }); if s.empty() { c.entity(e).try_despawn(); continue } }
        if m.weg { if m.laut < 0.01 { c.entity(e).try_despawn(); } } else { da = true }
    }
    if da { return } if *saat == 0 { *saat = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |t| t.as_nanos() as u64) } *saat = saat.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let l = t.musik.get(soll).or(t.musik.values().next()).unwrap(); let frei: Vec<_> = l.iter().filter(|p| !t.zuletzt_titel.contains(p)).cloned().collect(); let frei = if frei.is_empty() { l.clone() } else { frei }; let p = frei[(*saat >> 33) as usize % frei.len()].clone();
    t.zuletzt_titel.push(p.clone()); if t.zuletzt_titel.len() > 6 { t.zuletzt_titel.remove(0); }
    match std::fs::read(&p) { Ok(b) => { c.spawn((AudioPlayer::new(a.add(AudioSource { bytes: b.into() })), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.0)), Musik { gruppe: soll.into(), weg: false, laut: 0.0 })); } Err(e) => ablage::log(&format!("Musik {p:?}: {e}")) }
}
