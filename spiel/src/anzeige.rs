//! Anzeige. Alles liegt auf einer festen Buehne von 1600 mal 900 (16:9), mittig im Fenster. Jeder Spieler hat
//! seine eigene Spalte: unten die Leisten, darueber Karten, Laden und Gespraech. Nichts anderes ragt hinein.
use crate::{Bild, Geraet, STARTS, Welt, ansicht::{Auge, ort, zwischen}};
use bevy::prelude::*;
use regeln::*;

#[derive(Resource)] pub struct Schrift { fett: Handle<Font>, text: Handle<Font> }
#[derive(Component)] pub struct Tafel;
/// Werte, die sich staendig aendern, ohne dass die Tafel neu gebaut wird
#[derive(Component, Clone, Copy, PartialEq)] pub enum Lebend { Leben(usize), LebenText(usize), Magen(usize), Puste(usize), Geld(usize), Kcal, KcalText, Boss, Weg }
#[derive(Component)] pub struct Schild { ort: Vec3, wer: Wer, rest: f32, steigt: f32 }
#[derive(Clone, Copy, PartialEq)] enum Wer { Ort, Spieler(usize), Gegner(u32) }
const PAPIER: Color = Color::srgb(1.0, 0.96, 0.87); const TINTE: Color = Color::srgb(0.13, 0.10, 0.18); const ROT: Color = Color::srgb(0.89, 0.27, 0.22); const GOLD: Color = Color::srgb(0.97, 0.73, 0.18); const GRUEN: Color = Color::srgb(0.42, 0.78, 0.38); const BLAU: Color = Color::srgb(0.35, 0.72, 0.92);
const LACK: Color = Color::srgba(0.11, 0.08, 0.15, 0.95); const MATT: Color = Color::srgba(1.0, 0.96, 0.87, 0.62); const RILLE: Color = Color::srgba(1.0, 1.0, 1.0, 0.13);
const NAEHR: [Color; 3] = [Color::srgb(0.95, 0.38, 0.35), Color::srgb(0.98, 0.76, 0.25), Color::srgb(0.40, 0.70, 0.98)];
pub const BREIT: f32 = 1600.0; pub const HOCH: f32 = 900.0; const SPALTE: f32 = 376.0; const LEISTE: f32 = 122.0;
fn spalte(i: usize) -> f32 { 20.0 + i as f32 * (SPALTE + 18.6) }

pub fn aufbau(mut c: Commands, mut f: ResMut<Assets<Font>>) { c.insert_resource(Schrift { fett: f.add(Font::from_bytes(include_bytes!("../assets/schrift/Bangers-Regular.ttf").to_vec())), text: f.add(Font::from_bytes(include_bytes!("../assets/schrift/Baloo2.ttf").to_vec())) }) }
type K<'a> = ChildSpawnerCommands<'a>;
impl Schrift {
    fn t<S: Into<String>>(&self, s: S, g: f32, f: Color) -> impl Bundle + use<S> { (Text::new(s), TextFont { font: self.text.clone().into(), font_size: FontSize::Px(g), weight: FontWeight(700), ..default() }, TextColor(f)) }
    fn h<S: Into<String>>(&self, s: S, g: f32, f: Color) -> impl Bundle + use<S> { (Text::new(s), TextFont { font: self.fett.clone().into(), font_size: FontSize::Px(g), ..default() }, TextColor(f)) }
}
fn zeile(l: f32) -> Node { Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(l), ..default() } }
fn reihe(l: f32) -> Node { Node { width: percent(100), justify_content: JustifyContent::SpaceBetween, ..zeile(l) } }
fn cf(f: (f32, f32, f32)) -> Color { Color::srgb(f.0, f.1, f.2) }
fn hell(f: (f32, f32, f32)) -> Color { let m = |x: f32| x * 0.72 + 0.28; Color::srgb(m(f.0), m(f.1), m(f.2)) }
fn kasten(rand: Color, grund: Color) -> (Node, BackgroundColor, BorderColor) { (Node { flex_direction: FlexDirection::Column, width: percent(100), padding: UiRect::axes(px(16), px(10)), border: UiRect::all(px(3)), border_radius: BorderRadius::all(px(12)), row_gap: px(2), ..default() }, BackgroundColor(grund), BorderColor::all(rand)) }
fn balken(k: &mut K, hoch: f32, wert: Lebend, f: Color) { k.spawn((Node { width: percent(100), height: px(hoch), border_radius: BorderRadius::all(px(hoch / 2.0)), overflow: Overflow::clip(), ..default() }, BackgroundColor(RILLE))).with_children(|k| { k.spawn((Node { width: percent(0), height: percent(100), border_radius: BorderRadius::all(px(hoch / 2.0)), ..default() }, BackgroundColor(f), wert)); }); }
/// Springen, trinken, sprinten, Waffe, Kraft
fn tasten(g: Geraet) -> [&'static str; 5] { match g { Geraet::Links => ["Leertaste", "E", "Shift", "Q", "F"], Geraet::Rechts => ["Enter", "Punkt", "Komma", "Minus", "Shift rechts"], Geraet::Pad(_, false) => ["A", "X", "RT", "Y", "B"], Geraet::Pad(_, true) => ["Kreuz", "Viereck", "R2", "Dreieck", "Kreis"] } }
fn geraet(g: Geraet) -> &'static str { match g { Geraet::Links => "Tastatur links", Geraet::Rechts => "Tastatur rechts", Geraet::Pad(..) => "Controller" } }
/// Beschriftung einer Taste, immer gleich gezeichnet
fn taste(k: &mut K, s: &Schrift, t: &str) { k.spawn((Node { padding: UiRect::axes(px(8), px(0)), border_radius: BorderRadius::all(px(6)), ..default() }, BackgroundColor(PAPIER))).with_child(s.t(t, 16.0, TINTE)); }

pub fn tafel(mut c: Commands, w: Res<Welt>, s: Res<Schrift>, alt: Query<Entity, With<Tafel>>, mut letzte: Local<String>, mut skala: ResMut<UiScale>, fenster: Single<&Window>) {
    let sk = (fenster.height() / HOCH).min(fenster.width() / BREIT).max(0.3); if (skala.0 - sk).abs() > 0.001 { skala.0 = sk } let (li, ob) = ((fenster.width() / sk - BREIT) / 2.0, (fenster.height() / sk - HOCH) / 2.0);
    let key = format!("{li:.0}{ob:.0}") + &match &w.spiel {
        None => format!("L{:?}{}{}{}{:?}", w.plaetze.iter().map(|p| (p.geraet, p.art, p.waffe, p.bereit)).collect::<Vec<_>>(), w.bots, w.stufe, w.start, w.hinweis),
        Some(g) => format!("{:?}{:?}{}{}{:?}{}{}{}", w.bild, g.phase, g.runde, g.tor_offen(), g.spieler.iter().map(|p| (p.waffe, p.tasche, p.am_boden, p.wahl, p.fertig, p.mangel, p.supps.clone(), (p.wagen.len(), p.faehig <= 0.0, p.puste, p.gespraech.as_ref().map(|x| x.0), g.stand_bei(p.pos).filter(|_| matches!(g.phase, Phase::Rast(_))), nahe(g, p.pos)))).collect::<Vec<_>>(), if w.meldung.1 > 0.0 { w.meldung.0.as_str() } else { "" }, g.gegner.iter().any(|x| x.art.boss()), hilfe_an(&w, g)),
    };
    if key == *letzte { return } *letzte = key; for e in &alt { c.entity(e).despawn() }
    c.spawn((Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() }, Tafel)).with_children(|k| {
        if w.spiel.as_ref().is_some_and(|g| matches!(g.phase, Phase::Karten | Phase::Ende { .. }) || w.bild == Bild::Pause) { k.spawn((Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() }, BackgroundColor(Color::srgba(0.06, 0.04, 0.10, 0.55)))); }
        k.spawn(Node { position_type: PositionType::Absolute, left: px(li), top: px(ob), width: px(BREIT), height: px(HOCH), ..default() }).with_children(|k| match &w.spiel { None => lobby(k, &w, &s), Some(g) => lauf(k, &w, g, &s) });
    });
}
fn nahe(g: &Spiel, p: V2) -> u8 { if g.phase != Phase::Rast(Ort::Supermarkt) { 0 } else if p.dist(KASSE) < 2.6 { 1 } else if p.dist(WC) < 2.4 { 2 } else { 0 } }
fn hilfe_an(w: &Welt, g: &Spiel) -> bool { g.phase == Phase::Lauf && g.gesamtzeit < 14.0 && !w.plaetze.is_empty() }
fn feld(x: f32, y: f32, b: f32) -> Node { Node { position_type: PositionType::Absolute, left: px(x), top: px(y), width: px(b), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(8), ..default() } }

fn lobby(k: &mut K, w: &Welt, s: &Schrift) {
    k.spawn(feld(0.0, 26.0, BREIT)).with_children(|k| { k.spawn((s.h("TEMPEL TERROR", 118.0, GOLD), TextShadow { offset: Vec2::splat(6.0), color: TINTE })); });
    // Eine Zeile Einstellungen, gilt fuer alle
    let st = STARTS[w.start]; let et = w.d.regeln.etappen; let wo = if st <= et { format!("{} · Kilometer {}", ["Innenstadt", "Innenstadt", "Innenstadt", "Vorort", "Vorort", "Wald", "Wald", "Tempelberg", "Tempelberg", "Tempelberg"][st as usize - 1], (st - 1) * w.d.regeln.km) } else { format!("Tempel · Etage {}", st - et) };
    k.spawn(Node { position_type: PositionType::Absolute, top: px(168), width: px(BREIT), justify_content: JustifyContent::Center, ..zeile(16.0) }).with_children(|k| for (titel, wert, knopf) in [("Start", wo, "Hoch / Runter"), ("Schwierigkeit", format!("{}", w.stufe + 1), "T"), ("Mitläufer", format!("{}", w.bots), "B")] {
        let mut b = kasten(RILLE, LACK); b.0.width = Val::Auto; b.0.padding = UiRect::axes(px(18), px(6)); k.spawn(b).with_children(|k| { k.spawn(zeile(12.0)).with_children(|k| { k.spawn(s.t(titel, 20.0, MATT)); k.spawn(s.h(wert, 28.0, GOLD)); taste(k, s, knopf); }); });
    });
    let team = w.team();
    for i in 0..4 {
        let p = w.plaetze.get(i); let t = team.get(i); let ch = t.map(|t| &w.d.charaktere[t.0]); let rand = ch.map_or(RILLE, |c| cf(c.farbe));
        k.spawn(Node { align_items: AlignItems::Stretch, ..feld(spalte(i), 640.0, SPALTE) }).with_children(|k| {
            let mut b = kasten(if p.is_some_and(|p| p.bereit) { GRUEN } else { rand }, LACK); b.0.height = px(238); b.0.row_gap = px(4); if ch.is_none() { b.0.justify_content = JustifyContent::Center; b.0.align_items = AlignItems::Center }
            k.spawn(b).with_children(|k| if let (Some(ch), Some(t)) = (ch, t) {
                k.spawn(reihe(8.0)).with_children(|k| { k.spawn(s.h(ch.name.clone(), 38.0, hell(ch.farbe))); k.spawn(s.t(if let Some(p) = p { geraet(p.geraet) } else { "Mitläufer" }, 16.0, MATT)); });
                k.spawn(s.t(ch.titel.clone(), 18.0, MATT));
                for (j, wa) in ch.waffen.iter().enumerate() { let an = j == t.2; k.spawn(zeile(8.0)).with_children(|k| { k.spawn((Node { width: px(12), height: px(12), border_radius: BorderRadius::all(px(6)), ..default() }, BackgroundColor(if an { GOLD } else { RILLE }))); k.spawn(s.t(wa.name.clone(), 21.0, if an { PAPIER } else { MATT })); }); }
                k.spawn(s.t(format!("Kraft: {}", ch.faehigkeit_name), 18.0, MATT));
                if let Some(p) = p { let ta = tasten(p.geraet); if p.bereit { k.spawn(s.h("BEREIT", 34.0, GRUEN)); } else { k.spawn(zeile(8.0)).with_children(|k| { taste(k, s, "Links / Rechts"); k.spawn(s.t("Figur", 17.0, PAPIER)); taste(k, s, ta[3]); k.spawn(s.t("Waffe", 17.0, PAPIER)); }); k.spawn(zeile(8.0)).with_children(|k| { taste(k, s, ta[0]); k.spawn(s.t("Bereit", 17.0, PAPIER)); }); } }
            } else { k.spawn(s.h("Mitmachen", 32.0, PAPIER)); for (a, b) in [("Leertaste", "Tastatur links"), ("Enter", "Tastatur rechts"), ("A oder Kreuz", "Controller")] { k.spawn(zeile(8.0)).with_children(|k| { taste(k, s, a); k.spawn(s.t(b, 17.0, MATT)); }); } });
        });
    }
    if let Some(h) = &w.hinweis { k.spawn(feld(0.0, 610.0, BREIT)).with_child(s.t(h.clone(), 18.0, ROT)); }
}
fn lauf(k: &mut K, w: &Welt, g: &Spiel, s: &Schrift) {
    let r = &g.d.regeln; let spielt = matches!(g.phase, Phase::Lauf | Phase::Wettkampf);
    // Oben links: wo sind wir. Oben Mitte: was fehlt noch. Oben rechts: der ganze Weg.
    if !matches!(g.phase, Phase::Ende { .. }) {
        let wo = if g.im_tempel() { format!("Etage {}", g.runde - r.etappen) } else { ["Innenstadt", "Vorort", "Wald", "Tempelberg"][g.biom().min(3)].into() };
        k.spawn(Node { align_items: AlignItems::FlexStart, row_gap: px(0), ..feld(20.0, 16.0, 360.0) }).with_children(|k| { let mut b = kasten(RILLE, LACK); b.0.width = Val::Auto; b.0.padding = UiRect::axes(px(16), px(1)); k.spawn(b).with_child(s.h(wo, 30.0, PAPIER)); });
        k.spawn(Node { align_items: AlignItems::FlexEnd, row_gap: px(4), ..feld(BREIT - 280.0, 16.0, 260.0) }).with_children(|k| { let mut b = kasten(RILLE, LACK); b.0.padding = UiRect::axes(px(14), px(8)); k.spawn(b).with_children(|k| { k.spawn(zeile(10.0)).with_children(|k| { k.spawn(Node { flex_shrink: 0.0, ..default() }).with_child(s.t(format!("{} von {}", g.runde, g.d.runden()), 18.0, PAPIER)); balken(k, 8.0, Lebend::Weg, GOLD); }); }); });
    }
    if g.phase == Phase::Lauf { k.spawn(feld(BREIT / 2.0 - 260.0, 16.0, 520.0)).with_children(|k| {
        let offen = g.tor_offen(); let mut b = kasten(if offen { GRUEN } else { RILLE }, LACK); b.0.padding = UiRect::axes(px(12), px(8)); k.spawn(b).with_children(|k| { k.spawn(Node { width: percent(100), height: px(22), ..default() }).with_children(|k| { balken(k, 22.0, Lebend::Kcal, if offen { GRUEN } else { GOLD }); k.spawn(Node { position_type: PositionType::Absolute, width: percent(100), justify_content: JustifyContent::Center, top: px(0), height: percent(100), align_items: AlignItems::Center, ..default() }).with_child((s.t("", 18.0, PAPIER), TextShadow { offset: Vec2::splat(2.0), color: TINTE }, Lebend::KcalText)); }); });
    }); }
    if let Some(x) = g.gegner.iter().find(|x| x.art.boss()) { k.spawn(feld(BREIT / 2.0 - 340.0, if g.phase == Phase::Lauf { 72.0 } else { 16.0 }, 680.0)).with_children(|k| { k.spawn((s.h(g.d.gegner(x.art).name.clone(), 32.0, PAPIER), TextShadow { offset: Vec2::splat(3.0), color: TINTE })); balken(k, 18.0, Lebend::Boss, ROT); }); }
    if w.meldung.1 > 0.0 && w.bild == Bild::Lauf && !matches!(g.phase, Phase::Karten | Phase::Ende { .. }) { k.spawn(feld(0.0, if g.gegner.iter().any(|x| x.art.boss()) { 128.0 } else { 72.0 }, BREIT)).with_children(|k| { k.spawn((s.h(w.meldung.0.clone(), 54.0, PAPIER), TextShadow { offset: Vec2::splat(4.0), color: TINTE })); }); }
    for i in 0..g.spieler.len().min(4) { leisten(k, w, g, s, i, spielt) }
    if w.bild == Bild::Pause { return pause(k, w, s) }
    match &g.phase {
        Phase::Karten => { k.spawn(feld(0.0, 120.0, BREIT)).with_children(|k| { k.spawn((s.h("Geschafft! Nimm dir etwas mit", 60.0, GOLD), TextShadow { offset: Vec2::splat(4.0), color: TINTE })); }); for i in 0..g.spieler.len() { karten(k, w, g, s, i) } }
        Phase::Rast(Ort::Supermarkt) => for i in 0..g.spieler.len() { if !g.spieler[i].bot { laden(k, g, s, i, w.plaetze.get(i).map(|p| p.geraet)) } },
        Phase::Ende { gewonnen } => { k.spawn(feld(400.0, 190.0, 800.0)).with_children(|k| { let mut b = kasten(if *gewonnen { GOLD } else { ROT }, LACK); b.0.align_items = AlignItems::Center; b.0.padding = UiRect::all(px(30)); b.0.row_gap = px(10); k.spawn(b).with_children(|k| {
            k.spawn(s.h(if *gewonnen { "ALL YOU CAN EAT!" } else { "AUFGEGESSEN" }, 92.0, if *gewonnen { GOLD } else { ROT })); k.spawn(s.t(if *gewonnen { "Der Tempel gehört euch. Das Buffet auch.".to_string() } else if g.im_tempel() { format!("Bis Etage {} gekommen", g.runde - r.etappen) } else { format!("{} von 100 Kilometern geschafft", g.km() as u32) }, 28.0, PAPIER));
            k.spawn(s.t(format!("{} Gegner besiegt · {:.0} Minuten unterwegs", g.bewertung, g.gesamtzeit / 60.0), 22.0, MATT)); if let Some(p) = w.plaetze.first() { k.spawn(zeile(10.0)).with_children(|k| { taste(k, s, tasten(p.geraet)[0]); k.spawn(s.t("Zurück zur Auswahl", 20.0, PAPIER)); }); } }); }); }
        _ => {}
    }
    if hilfe_an(w, g) { for (i, p) in w.plaetze.iter().enumerate() { let t = tasten(p.geraet); k.spawn(Node { align_items: AlignItems::FlexStart, bottom: px(LEISTE + 30.0), top: Val::Auto, ..feld(spalte(i), 0.0, SPALTE) }).with_children(|k| { let mut b = kasten(RILLE, LACK); b.0.row_gap = px(5); k.spawn(b).with_children(|k| for (a, n) in [(t[0], "Springen, zweimal für Salto"), (t[3], "Waffe wechseln"), (t[4], "Kraft"), (t[2], "Sprinten"), (t[1], "Trinken")] { k.spawn(zeile(8.0)).with_children(|k| { taste(k, s, a); k.spawn(s.t(n, 18.0, PAPIER)); }); }); }); } }
}
/// Die feste Leiste eines Spielers am unteren Rand
fn leisten(k: &mut K, w: &Welt, g: &Spiel, s: &Schrift, i: usize, _spielt: bool) {
    let p = &g.spieler[i]; let ch = &g.d.charaktere[p.art]; let ta = w.plaetze.get(i).map(|x| tasten(x.geraet));
    k.spawn(Node { position_type: PositionType::Absolute, left: px(spalte(i)), bottom: px(14), width: px(SPALTE), height: px(LEISTE), ..default() }).with_children(|k| {
        let mut b = kasten(if p.am_boden { ROT } else { cf(ch.farbe) }, LACK); b.0.padding = UiRect::axes(px(14), px(6)); b.0.row_gap = px(5); b.0.height = percent(100);
        k.spawn(b).with_children(|k| {
            k.spawn(Node { height: px(28), ..reihe(8.0) }).with_children(|k| { k.spawn(s.h(ch.name.clone(), 27.0, hell(ch.farbe))); k.spawn(zeile(6.0)).with_children(|k| { if let Some(m) = p.mangel { k.spawn(s.t(m.name(), 15.0, ROT)); } k.spawn((Node { width: px(14), height: px(14), border_radius: BorderRadius::all(px(7)), ..default() }, BackgroundColor(GOLD))); k.spawn((s.t("", 20.0, PAPIER), Lebend::Geld(i))); }); });
            if p.am_boden { k.spawn(s.h("Umgefallen! Stellt euch daneben", 24.0, ROT)); return }
            k.spawn(Node { width: percent(100), height: px(20), ..default() }).with_children(|k| { balken(k, 20.0, Lebend::Leben(i), Color::srgb(0.86, 0.25, 0.27)); k.spawn(Node { position_type: PositionType::Absolute, width: percent(100), justify_content: JustifyContent::Center, top: px(0), height: percent(100), align_items: AlignItems::Center, ..default() }).with_child((s.t("", 16.0, PAPIER), TextShadow { offset: Vec2::splat(1.5), color: TINTE }, Lebend::LebenText(i))); });
            k.spawn(reihe(8.0)).with_children(|k| { for (n, l, f) in [("Magen", Lebend::Magen(i), GRUEN), ("Puste", Lebend::Puste(i), if p.puste { ROT } else { BLAU })] { k.spawn(Node { width: percent(49), ..zeile(6.0) }).with_children(|k| { k.spawn(Node { width: px(44), flex_shrink: 0.0, ..default() }).with_child(s.t(n, 14.0, MATT)); balken(k, 8.0, l, f); }); } });
            k.spawn(Node { height: px(22), ..reihe(6.0) }).with_children(|k| {
                let feld = |k: &mut K, tast: Option<&str>, t: String, an: bool| { k.spawn(zeile(5.0)).with_children(|k| { if let Some(x) = tast.filter(|x| x.len() < 3) { taste(k, s, x) } k.spawn(s.t(t, 15.0, if an { PAPIER } else { MATT })); }); };
                feld(k, ta.map(|t| t[3]), p.waffe(&g.d).name.clone(), true); feld(k, ta.map(|t| t[4]), if p.faehig <= 0.0 { "Kraft bereit".into() } else { "Kraft lädt".into() }, p.faehig <= 0.0); feld(k, ta.map(|t| t[1]), p.tasche.map_or("leer".into(), |t| g.d.trank(t).name.clone()), p.tasche.is_some());
            });
        });
    });
}
fn karten(k: &mut K, w: &Welt, g: &Spiel, s: &Schrift, i: usize) {
    let p = &g.spieler[i]; if p.bot || p.karten.is_empty() { return } let f = g.d.charaktere[p.art].farbe;
    k.spawn(Node { align_items: AlignItems::Stretch, ..feld(spalte(i), 236.0, SPALTE) }).with_children(|k| {
        for (j, u) in p.karten.iter().enumerate() { let u = &g.d.upgrades[*u]; let an = j == p.wahl; if p.fertig && !an { continue }
            let mut b = if an { kasten(if p.fertig { GRUEN } else { cf(f) }, PAPIER) } else { kasten(RILLE, LACK) }; b.0.height = px(142); b.0.border = UiRect::all(px(if an { 6 } else { 3 }));
            k.spawn(b).with_children(|k| { k.spawn(s.h(u.name.clone(), 30.0, if an { TINTE } else { PAPIER })); for (w, v) in &u.werte { let gut = (*v > 0.0) == w.gut(); k.spawn(s.t(w.text(*v), 19.0, if an { if gut { Color::srgb(0.12, 0.45, 0.18) } else { Color::srgb(0.75, 0.15, 0.12) } } else if gut { GRUEN } else { ROT })); } }); }
        if p.fertig { k.spawn(s.h("Eingepackt", 30.0, GRUEN)); } else if let Some(x) = w.plaetze.get(i) { k.spawn(zeile(8.0)).with_children(|k| { taste(k, s, "Hoch / Runter"); k.spawn(s.t("wählen", 18.0, PAPIER)); taste(k, s, tasten(x.geraet)[0]); k.spawn(s.t("nehmen", 18.0, PAPIER)); }); }
    });
}
fn laden(k: &mut K, g: &Spiel, s: &Schrift, i: usize, ge: Option<Geraet>) {
    let p = &g.spieler[i]; let d = &g.d; let ok = ge.map_or("", |x| tasten(x)[0]); let f = cf(d.charaktere[p.art].farbe);
    k.spawn(Node { position_type: PositionType::Absolute, left: px(spalte(i)), bottom: px(LEISTE + 24.0), width: px(SPALTE), flex_direction: FlexDirection::Column, ..default() }).with_children(|k| { k.spawn(kasten(f, LACK)).with_children(|k| {
        let mach = |k: &mut K, t: &str| { k.spawn(zeile(8.0)).with_children(|k| { taste(k, s, ok); k.spawn(s.t(t, 18.0, PAPIER)); }); };
        if let Some((wahl, text)) = &p.gespraech { k.spawn(s.t(text.clone(), 20.0, GOLD)); for (j, t) in TOENE.iter().enumerate() { let an = j == *wahl; k.spawn((Node { width: percent(100), padding: UiRect::axes(px(10), px(1)), border_radius: BorderRadius::all(px(8)), ..default() }, BackgroundColor(if an { PAPIER } else { Color::NONE }))).with_child(s.t(format!("{} antworten", t.name()), 21.0, if an { TINTE } else { MATT })); } mach(k, "sagen"); return }
        let summe: u32 = p.wagen.iter().filter_map(|w| g.staende.iter().find(|s| s.ware == *w)).map(|s| s.preis).sum();
        if let Some(st) = g.stand_bei(p.pos).map(|x| &g.staende[x]) {
            let (name, zus) = st.name.split_once(" (").map_or((st.name.as_str(), ""), |x| (x.0, x.1.trim_end_matches(')'))); k.spawn(reihe(8.0)).with_children(|k| { k.spawn(s.h(name.to_string(), 28.0, PAPIER)); k.spawn(s.h(format!("{}", st.preis), 28.0, if st.preis <= p.geld { GOLD } else { ROT })); }); if !zus.is_empty() { k.spawn(s.t(zus.to_string(), 17.0, MATT)); }
            let werte: &[(Wert, f32)] = match st.ware { Ware::Upgrade(u) => &d.upgrades[u].werte, Ware::Trank(t) => &d.trank(t).werte, Ware::Supplement(x) => &d.supplemente[x].werte, _ => &[] }; for (w, v) in werte { k.spawn(s.t(w.text(*v), 18.0, if (*v > 0.0) == w.gut() { GRUEN } else { ROT })); }
            if let Ware::Upgrade(u) = st.ware { if let Some(n) = d.upgrades[u].nur { if n != p.art { k.spawn(s.t(format!("Nur für {}", d.charaktere[n].name), 18.0, ROT)); return } } } mach(k, if p.wagen.contains(&st.ware) { "zurücklegen" } else { "in den Wagen" });
        } else if nahe(g, p.pos) == 1 { if p.wagen.is_empty() { k.spawn(s.t("Dein Wagen ist leer", 20.0, PAPIER)); } else { mach(k, "bezahlen") } } else if nahe(g, p.pos) == 2 { mach(k, "Pause machen, Magen leeren") } else { k.spawn(s.t("Regale anschauen, an der Kasse zahlen,\nrechts geht es weiter", 18.0, MATT)); }
        if !p.wagen.is_empty() { k.spawn(s.t(format!("Im Wagen: {} für {} Münzen", p.wagen.len(), summe), 18.0, GOLD)); }
    }); });
}
fn pause(k: &mut K, w: &Welt, s: &Schrift) {
    k.spawn(feld(500.0, 170.0, 600.0)).with_children(|k| { let mut b = kasten(GOLD, LACK); b.0.align_items = AlignItems::Center; b.0.padding = UiRect::all(px(24)); b.0.row_gap = px(10); k.spawn(b).with_children(|k| { k.spawn(s.h("PAUSE", 84.0, GOLD)); for (a, n) in [("Esc oder Start", "weiterspielen"), ("X oder Select", "zurück zur Auswahl"), ("F11", "Vollbild")] { k.spawn(zeile(10.0)).with_children(|k| { taste(k, s, a); k.spawn(s.t(n, 22.0, PAPIER)); }); } }); });
    for (i, p) in w.plaetze.iter().enumerate() { let t = tasten(p.geraet); k.spawn(Node { position_type: PositionType::Absolute, left: px(spalte(i)), bottom: px(LEISTE + 24.0), width: px(SPALTE), ..default() }).with_children(|k| { let mut b = kasten(RILLE, LACK); b.0.row_gap = px(4); k.spawn(b).with_children(|k| for (a, n) in [(t[0], "Springen"), (t[3], "Waffe wechseln"), (t[4], "Kraft"), (t[2], "Sprinten"), (t[1], "Trinken")] { k.spawn(zeile(8.0)).with_children(|k| { taste(k, s, a); k.spawn(s.t(n, 18.0, PAPIER)); }); }); }); }
}
/// Aendert nur Breiten und Zahlen, die sich wirklich geaendert haben
pub fn werte(w: Res<Welt>, mut b: Query<(&Lebend, &mut Node), Without<Text>>, mut t: Query<(&Lebend, &mut Text)>) {
    let Some(g) = &w.spiel else { return }; let r = &g.d.regeln; let sp = |i: &usize| g.spieler.get(*i);
    for (l, mut n) in &mut b { let x = match l { Lebend::Leben(i) => sp(i).map_or(0.0, |p| p.leben / p.max_leben(&g.d)), Lebend::Magen(i) => sp(i).map_or(0.0, |p| p.satt(&g.d)), Lebend::Puste(i) => sp(i).map_or(0.0, |p| p.ausdauer / p.max_ausdauer()), Lebend::Kcal => g.kcal / g.kcal_ziel.max(1.0), Lebend::Boss => g.gegner.iter().find(|x| x.art.boss()).map_or(0.0, |x| x.leben / x.max), Lebend::Weg => (g.runde as f32 - 1.0 + (g.spieler.iter().map(|p| p.pos.x).fold(0.0, f32::max) / g.laenge).min(1.0) * (g.phase == Phase::Lauf) as u8 as f32) / (r.etappen + r.etagen) as f32, _ => continue }; let soll = percent((x.clamp(0.0, 1.0) * 250.0).round() / 2.5); if n.width != soll { n.width = soll } }
    for (l, mut n) in &mut t { let x = match l { Lebend::LebenText(i) => sp(i).map(|p| format!("{:.0}", p.leben.max(0.0).ceil())), Lebend::Geld(i) => sp(i).map(|p| p.geld.to_string()), Lebend::KcalText => Some(if g.tor_offen() { "Satt! Ab durchs Tor".into() } else if g.kcal >= g.kcal_ziel { "Erst den Boss besiegen".into() } else { format!("{:.0} von {:.0} Kilokalorien", g.kcal, g.kcal_ziel) }), _ => None }; if let Some(x) = x { if n.0 != x { n.0 = x } } }
}

#[allow(clippy::too_many_arguments)]
pub fn schilder(mut c: Commands, w: Res<Welt>, s: Res<Schrift>, cam: Single<(&Camera, &GlobalTransform), With<Auge>>, mut q: Query<(Entity, &mut Schild, &mut Node, &ComputedNode, &mut Visibility)>, zeit: Res<Time>, skala: Res<UiScale>, fenster: Single<&Window>) {
    let dt = zeit.delta_secs() * w.tempo().max(0.3); let neu = w.neu.iter().any(|e| matches!(e, Ereignis::Neu)); let offen = w.spiel.as_ref().is_some_and(|g| matches!(g.phase, Phase::Karten | Phase::Ende { .. })) || w.bild == Bild::Pause; let sk = skala.0; let (li, ob) = ((fenster.width() / sk - BREIT) / 2.0, (fenster.height() / sk - HOCH) / 2.0);
    // Wer neu spricht, loest seine alte Blase ab
    let redet: Vec<Wer> = w.neu.iter().filter_map(|e| match e { Ereignis::Spruch { wer, .. } => Some(Wer::Spieler(*wer)), Ereignis::Ruf { wer, .. } => Some(Wer::Gegner(*wer)), _ => None }).collect();
    for (e, mut x, mut n, gr, mut sicht) in &mut q {
        x.rest -= dt; if x.rest <= 0.0 || neu || x.wer != Wer::Ort && redet.contains(&x.wer) { c.entity(e).despawn(); continue } x.ort.y += x.steigt * dt;
        if let Some(g) = &w.spiel { match x.wer { Wer::Spieler(i) => if let Some(p) = g.spieler.get(i) { x.ort = zwischen(p.alt, p.pos, p.z, w.anteil()) + Vec3::Y * 3.1 }, Wer::Gegner(i) => if let Some(p) = g.gegner.iter().find(|p| p.id == i) { x.ort = zwischen(p.alt, p.pos, p.z, w.anteil()) + Vec3::Y * (2.0 + p.radius * 1.6) }, _ => {} } }
        if let Ok(v) = cam.0.world_to_viewport(cam.1, x.ort) { let g = gr.size() * gr.inverse_scale_factor(); let fest = x.wer != Wer::Ort; let (mut l, mut o) = (v.x / sk - g.x / 2.0, v.y / sk - g.y); if fest { l = l.clamp(li + 16.0, li + BREIT - 16.0 - g.x); o = o.clamp(ob + 150.0, ob + HOCH - LEISTE - 30.0 - g.y) } n.left = px(l); n.top = px(o); *sicht = if g.x < 1.0 || offen { Visibility::Hidden } else { Visibility::Inherited } } else { *sicht = Visibility::Hidden }
    }
    let Some(g) = &w.spiel else { return }; let mut zahlen = q.iter().count();
    let blase = |c: &mut Commands, t: &str, o: Vec3, wer: Wer, rest: f32, f: Color, gr: f32| { c.spawn((Node { position_type: PositionType::Absolute, padding: UiRect::axes(px(14), px(5)), border: UiRect::all(px(3)), border_radius: BorderRadius::all(px(14)), max_width: px(360), ..default() }, BackgroundColor(PAPIER), BorderColor::all(f), Visibility::Hidden, GlobalZIndex(-1), Schild { ort: o, wer, rest, steigt: 0.0 })).with_child((s.t(t, gr, TINTE), TextLayout::justify(Justify::Center))); };
    let frei = || Node { position_type: PositionType::Absolute, ..default() };
    for e in &w.neu { match e {
        Ereignis::Treffer { pos, z, schaden, krit: true } if zahlen < 24 => { zahlen += 1; c.spawn((s.h(format!("{:.0}", schaden.max(1.0)), 34.0, GOLD), TextShadow { offset: Vec2::splat(2.0), color: TINTE }, frei(), Visibility::Hidden, GlobalZIndex(-2), Schild { ort: ort(*pos, z + 2.0), wer: Wer::Ort, rest: 0.5, steigt: 2.6 })); }
        Ereignis::Gegessen { wer, kcal, art } if !g.spieler[*wer].bot || w.plaetze.is_empty() => { let p = &g.spieler[*wer]; c.spawn((s.h(format!("+{kcal:.0}"), 28.0, NAEHR[*art as usize]), TextShadow { offset: Vec2::splat(2.0), color: TINTE }, frei(), Visibility::Hidden, GlobalZIndex(-2), Schild { ort: ort(p.pos, p.z + 2.8), wer: Wer::Ort, rest: 0.8, steigt: 1.8 })); }
        Ereignis::Spruch { wer, text } => blase(&mut c, text, Vec3::ZERO, Wer::Spieler(*wer), 2.8, cf(g.d.charaktere[g.spieler[*wer].art].farbe), 21.0),
        Ereignis::Ruf { wer, text, art } => blase(&mut c, text, Vec3::ZERO, Wer::Gegner(*wer), 2.4, TINTE, if art.boss() { 24.0 } else { 18.0 }),
        Ereignis::Kasse { pos, text } => blase(&mut c, text, ort(*pos, 2.8), Wer::Ort, 3.2, ROT, 21.0),
        Ereignis::Supplement { wer, was } => blase(&mut c, &g.d.supplemente[*was].name, ort(g.spieler[*wer].pos, g.spieler[*wer].z + 3.8), Wer::Ort, 1.0, cf(g.d.supplemente[*was].farbe), 18.0),
        Ereignis::Getrunken { wer, was } => blase(&mut c, &g.d.trank(*was).name, ort(g.spieler[*wer].pos, g.spieler[*wer].z + 3.8), Wer::Ort, 0.9, cf(g.d.trank(*was).farbe), 18.0),
        Ereignis::Neu => { for st in &g.staende { c.spawn((s.h(format!("{}", st.preis), 24.0, GOLD), TextShadow { offset: Vec2::splat(2.0), color: TINTE }, frei(), Visibility::Hidden, GlobalZIndex(-2), Schild { ort: ort(st.pos - v(0.0, 2.0), 2.5), wer: Wer::Ort, rest: 9999.0, steigt: 0.0 })); }
            match g.phase { Phase::Rast(Ort::Wette) => { blase(&mut c, "Wette: Bosskampf!\nGewinn: 25 Münzen und ein Upgrade\nVerloren: 3 Etappen langsamer", ort(WETTE, 1.2), Wer::Ort, 9999.0, ROT, 20.0); blase(&mut c, "Lieber weiter", ort(v(g.laenge - 2.0, 2.0), 1.6), Wer::Ort, 9999.0, GRUEN, 20.0) } Phase::Rast(Ort::Supermarkt) => { blase(&mut c, "Kasse", ort(KASSE, 2.9), Wer::Ort, 9999.0, ROT, 20.0); blase(&mut c, "Ausgang", ort(v(g.laenge - 1.0, 0.0), 1.2), Wer::Ort, 9999.0, GRUEN, 20.0) } _ => {} } }
        _ => {}
    } }
}
