use crate::{daten::*, gelaende::*};

pub const DT: f32 = 1.0 / 60.0;
pub const MAX_GEGNER: usize = 130;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 { pub x: f32, pub y: f32 }
pub const fn v(x: f32, y: f32) -> V2 { V2 { x, y } }
impl V2 {
    pub fn len(self) -> f32 { (self.x * self.x + self.y * self.y).sqrt() }
    pub fn norm(self) -> V2 { let l = self.len(); if l > 1e-4 { v(self.x / l, self.y / l) } else { v(0.0, 0.0) } }
    pub fn dist(self, o: V2) -> f32 { (self - o).len() }
    pub fn dreh(self, a: f32) -> V2 { let (s, c) = a.sin_cos(); v(self.x * c - self.y * s, self.x * s + self.y * c) }
}
impl std::ops::Add for V2 { type Output = V2; fn add(self, o: V2) -> V2 { v(self.x + o.x, self.y + o.y) } }
impl std::ops::Sub for V2 { type Output = V2; fn sub(self, o: V2) -> V2 { v(self.x - o.x, self.y - o.y) } }
impl std::ops::Mul<f32> for V2 { type Output = V2; fn mul(self, f: f32) -> V2 { v(self.x * f, self.y * f) } }
impl std::ops::AddAssign for V2 { fn add_assign(&mut self, o: V2) { *self = *self + o; } }

#[derive(Clone, Debug)]
pub struct Zufall(u64);
impl Zufall {
    pub fn neu(s: u64) -> Self { Zufall(s.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1) }
    pub fn u(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    pub fn f(&mut self) -> f32 { (self.u() >> 40) as f32 / (1u64 << 24) as f32 }
    pub fn r(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn n(&mut self, n: usize) -> usize { if n == 0 { 0 } else { (self.u() >> 20) as usize % n } }
}

/// Eingabe eines Spielers fuer einen Schritt. `ok`, `kraft`, `trinken`, `waffe` und die Richtungstasten sind nur im Moment des Drueckens wahr.
#[derive(Clone, Copy, Debug, Default)]
pub struct Eingabe { pub richtung: V2, /// Springen, im Menue: nehmen
    pub ok: bool, /// Sprungtaste gehalten: hoeher springen
    pub halten: bool, pub kraft: bool, pub trinken: bool, pub waffe: bool, pub links: bool, pub rechts: bool, pub sprint: bool }

#[derive(Clone, Debug)]
pub struct Spieler {
    pub art: usize, pub bot: bool, pub pos: V2, pub z: f32, vz: f32, /// Ort vor dem letzten Schritt, fuer fluessige Bilder
    pub alt: (V2, f32), pub tempo: V2, pub steht: bool, spruenge: u8, coyote: f32, puffer: f32, sicher: V2, glatt: V2, fest: (f32, f32, f32), pub blick: f32,
    pub leben: f32, pub voll: f32, pub geld: u32, pub upgrades: Vec<usize>, summe: [f32; WERTE],
    pub trank: Option<(Trank, f32)>, pub tasche: Option<Trank>, /// Rausch 0 bis 5, stapelt sich
    pub trip: f32, /// zu viele Beruhigungspillen 0 bis 4
    pub muede: f32, pub uebel: f32,
    pub waffe: usize, pub takt: f32, pub schlag: f32, pub zieht: f32, pub faehig: f32, pub wirbel: f32, pub rolle: f32, rollt: V2, hand: bool,
    pub schutz: f32, pub am_boden: bool, pub rettung: f32, pub karten: Vec<usize>, pub wahl: usize, pub fertig: bool,
    pub wagen: Vec<Ware>, /// Antwort an der Kasse, solange das Gespraech laeuft
    pub gespraech: Option<(usize, String)>, pub kcal: f32, pub anteil: f32, pub treffer: u32, satt_gesagt: bool,
    /// Protein, Fett, Kohlenhydrate von 0 bis 100. Formt Koerper und Werte.
    pub naehr: [f32; 3], form: Option<usize>, pub ausdauer: f32, pub sprintet: bool, pub puste: bool, pub supps: Vec<(usize, u32)>, pub mangel: Option<Mangel>,
}
#[derive(Clone, Debug)]
pub struct Gegner { pub id: u32, pub art: GegnerId, pub pos: V2, pub z: f32, vz: f32, pub alt: (V2, f32), pub steht: bool, pub blick: f32, pub leben: f32, pub max: f32, pub blitz: f32, pub radius: f32, stoss: V2, uhr: f32, pub lage: u8, ziel: V2, langsam: f32, pub laeuft: f32, verh: Verhalten }
#[derive(Clone, Debug)]
pub struct Geschoss { pub id: u32, pub pos: V2, pub z: f32, pub tempo: V2, pub vz: f32, pub zeit: f32, schaden: f32, rest: u32, pub von: Option<usize>, getroffen: Vec<u32>, pub modell: usize }
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Beute { Essen(usize), Trank(Trank), Supplement(usize) }
#[derive(Clone, Debug)] pub struct Fund { pub id: u32, pub pos: V2, pub z: f32, pub was: Beute, pub alter: f32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub enum DekoArt { Baum, Bambus, Stein, Laterne, Zaun, Saeule, Tisch, Regal, Kasse, Kuehlregal, Toilette, Tor, Statue, Busch, Brunnen, Wand, Auto, Tonne, Haus, Haus2, Imbiss, Strassenlampe, Tanne }
#[derive(Clone, Debug)] pub struct Deko { pub art: DekoArt, pub pos: V2, pub radius: f32, pub dreh: f32, pub gross: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub enum KistenArt { Fass, Kiste, Wagen }
#[derive(Clone, Debug)] pub struct Kiste { pub id: u32, pub art: KistenArt, pub pos: V2, pub z: f32, pub leben: f32, pub blitz: f32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub enum GefahrArt { Auto, Kugel, Nudel }
#[derive(Clone, Debug)] pub struct Gefahr { pub id: u32, pub art: GefahrArt, pub pos: V2, pub z: f32, pub alt: (V2, f32), pub tempo: V2, vz: f32, pub radius: f32, pub warte: f32, schaden: f32, getroffen: Vec<u32> }
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Ware { Upgrade(usize), Trank(Trank), Supplement(usize), Proviant }
#[derive(Clone, Debug)] pub struct Stand { pub pos: V2, pub ware: Ware, pub preis: u32, pub name: String }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Ton { Frech, Nett, Dumm, Drohend }
pub const TOENE: [Ton; 4] = [Ton::Frech, Ton::Nett, Ton::Dumm, Ton::Drohend];
impl Ton {
    pub fn lage(self) -> Lage { match self { Ton::Frech => Lage::Frech, Ton::Nett => Lage::Nett, Ton::Dumm => Lage::Dumm, Ton::Drohend => Lage::Drohend } }
    pub fn name(self) -> &'static str { match self { Ton::Frech => "Frech", Ton::Nett => "Nett", Ton::Dumm => "Dumm", Ton::Drohend => "Drohend" } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Ort { Supermarkt, Wette }
#[derive(Clone, Debug, PartialEq)] pub enum Phase { Lauf, Karten, Rast(Ort), Wettkampf, Ende { gewonnen: bool } }

/// Was in diesem Schritt passiert ist: fuer Toene, Effekte, Kamera und Sprechblasen.
#[derive(Clone, Debug)]
pub enum Ereignis {
    Treffer { pos: V2, z: f32, schaden: f32, krit: bool }, Tod { pos: V2, z: f32, art: GegnerId }, Verletzt { wer: usize }, Schlag { wer: usize }, Schuss { wer: usize },
    Gegessen { wer: usize, kcal: f32, art: Naehr }, Supplement { wer: usize, was: usize }, Aufgehoben { wer: usize }, Getrunken { wer: usize, was: Trank }, Faehigkeit { wer: usize }, Knall { pos: V2, z: f32, radius: f32, gross: bool },
    Sprung { wer: usize, doppelt: bool }, Landung { wer: usize }, Trampolin { wer: usize }, Sturz { wer: usize, pos: V2 }, Waffe { wer: usize }, Stampfer { wer: usize },
    Spruch { wer: usize, text: String }, Ruf { wer: u32, art: GegnerId, text: String }, Kasse { pos: V2, text: String }, Gekauft { wer: usize }, Umgefallen { wer: usize }, Aufgestanden { wer: usize },
    Meldung(String), Geschafft, Neu, Nein { wer: usize },
}

#[derive(Clone, Debug)]
pub struct Spiel {
    pub d: std::sync::Arc<Daten>, s: std::sync::Arc<Sprueche>, pub rng: Zufall, pub stufe: u32, pub runde: u32, pub phase: Phase,
    pub spieler: Vec<Spieler>, pub gegner: Vec<Gegner>, pub geschosse: Vec<Geschoss>, pub funde: Vec<Fund>, pub deko: Vec<Deko>, pub staende: Vec<Stand>,
    pub gelaende: Gelaende, pub plattformen: Vec<Plattform>, pub trampoline: Vec<V2>, pub kisten: Vec<Kiste>, pub gefahren: Vec<Gefahr>, pub vorfaelle: Vec<(f32, Vorfall)>,
    pub laenge: f32, pub breite: f32, pub kcal: f32, pub kcal_ziel: f32, pub vorrat: f32, pub zeit: f32, pub gesamtzeit: f32,
    pub ereignisse: Vec<Ereignis>, next: u32, vorrueck: f32, troepfeln: f32, pub warten: f32, pub rabatt: f32,
    pub handicap: u32, pub leben_extra: u32, boss_da: bool, liefer: f32, nach_wette: bool, pub bewertung: u32, spruch_pause: f32, ruf_pause: f32,
}

impl Spieler {
    fn neu(art: usize, bot: bool) -> Self {
        Spieler { art, bot, pos: v(0.0, 0.0), z: 0.0, vz: 0.0, alt: (v(0.0, 0.0), 0.0), tempo: v(0.0, 0.0), steht: true, spruenge: 0, coyote: 0.0, puffer: 0.0, sicher: v(3.0, 0.0), glatt: v(0.0, 0.0), fest: (0.0, 0.0, 0.0), blick: 0.0, leben: 1.0, voll: 0.0, geld: 15, upgrades: vec![], summe: [0.0; WERTE], trank: None, tasche: None, trip: 0.0, muede: 0.0, uebel: 0.0,
            waffe: 0, takt: 0.0, schlag: 0.0, zieht: 0.0, faehig: 0.0, wirbel: 0.0, rolle: 0.0, rollt: v(0.0, 0.0), hand: false, schutz: 0.0, am_boden: false, rettung: 0.0, karten: vec![], wahl: 0, fertig: false, wagen: vec![], gespraech: None, kcal: 0.0, anteil: 700.0, treffer: 0, satt_gesagt: false, naehr: [0.0; 3], form: None, ausdauer: 100.0, sprintet: false, puste: false, supps: vec![], mangel: None }
    }
    fn rechne(&mut self, d: &Daten) {
        let mut s = [0.0; WERTE];
        let mut dazu = |w: &Werte| for (a, b) in w { s[*a as usize] += b };
        for &u in &self.upgrades {
            let u = &d.upgrades[u]; dazu(&u.werte);
            if let (Some((t, w)), Some((jetzt, _))) = (&u.synergie, &self.trank) { if t == jetzt { dazu(w) } }
        }
        if let Some((t, _)) = self.trank { dazu(&d.trank(t).werte) }
        for (i, _) in &self.supps { dazu(&d.supplemente[*i].werte) }
        if let Some(m) = self.mangel { dazu(&d.mangel(m).werte) }
        // Einseitig essen lohnt sich: halb ausgeprägt bringt nur gut ein Drittel
        for (i, k) in d.koerper.iter().enumerate() { let a = (self.naehr[i] / 100.0).powf(1.5); for (w, x) in &k.werte { s[*w as usize] += x * a } }
        self.summe = s;
    }
    pub fn w(&self, w: Wert) -> f32 { self.summe[w as usize] }
    pub fn fak(&self, w: Wert) -> f32 { (1.0 + self.w(w) / 100.0).max(0.2) }
    pub fn max_leben(&self, d: &Daten) -> f32 { (d.charaktere[self.art].leben + self.w(Wert::Leben)).max(10.0) }
    pub fn magen(&self, d: &Daten) -> f32 { d.charaktere[self.art].magen / 100.0 * self.anteil * 0.8 * self.fak(Wert::Magen) }
    /// 0 = leer, 1 = voll
    pub fn satt(&self, d: &Daten) -> f32 { (self.voll / self.magen(d)).clamp(0.0, 1.0) }
    pub fn lauftempo(&self, d: &Daten) -> f32 {
        d.charaktere[self.art].tempo * self.fak(Wert::Tempo) * (1.0 - 0.26 * self.satt(d).powf(1.5)) * (1.0 - 0.16 * (self.muede - 0.9).clamp(0.0, 3.0)) * if self.uebel > 0.0 { 0.72 } else { 1.0 }
    }
    pub fn max_ausdauer(&self) -> f32 { 100.0 * self.fak(Wert::Ausdauer) }
    pub fn waffe<'a>(&self, d: &'a Daten) -> &'a Waffe { &d.charaktere[self.art].waffen[self.waffe] }
    /// Figur ohne Spiel, fuer die Vorhalle
    pub fn puppe(art: usize, waffe: usize, d: &Daten) -> Self { let mut p = Self::neu(art, true); p.waffe = waffe; p.leben = p.max_leben(d); p.zieht = 0.3; p }
    /// Linke oder rechte Hand schlaegt gerade
    pub fn linke_hand(&self) -> bool { self.hand }
    pub fn faellt(&self) -> f32 { self.vz }
}

impl Spiel {
    /// `start`: erste Runde. Spaeter starten heisst: passende Upgrades, Geld und ein Koerper sind schon da.
    pub fn neu(d: std::sync::Arc<Daten>, s: std::sync::Arc<Sprueche>, team: &[(usize, bool)], stufe: u32, saat: u64, start: u32) -> Self {
        let mut g = Spiel { breite: d.regeln.breite, d, s, rng: Zufall::neu(saat), stufe, runde: start.max(1), phase: Phase::Lauf, spieler: team.iter().map(|&(a, b)| Spieler::neu(a, b)).collect(),
            gegner: vec![], geschosse: vec![], funde: vec![], deko: vec![], staende: vec![], gelaende: Gelaende::neu(10.0), plattformen: vec![], trampoline: vec![], kisten: vec![], gefahren: vec![], vorfaelle: vec![], laenge: 0.0, kcal: 0.0, kcal_ziel: 0.0, vorrat: 0.0, zeit: 0.0, gesamtzeit: 0.0, ereignisse: vec![], next: 1, vorrueck: 0.0,
            troepfeln: 0.0, warten: 0.0, rabatt: 1.0, handicap: 0, leben_extra: if team.len() == 1 { 1 } else { 0 }, boss_da: false, liefer: 0.0, nach_wette: false, bewertung: 0, spruch_pause: 0.0, ruf_pause: 3.0 };
        let d = g.d.clone(); let mehr = g.runde - 1;
        for i in 0..g.spieler.len() {
            for _ in 0..mehr + mehr / 3 { g.karten(i); let w = g.rng.n(3); let p = &mut g.spieler[i]; let u = p.karten[w]; p.upgrades.push(u); p.karten.clear() }
            let k = g.rng.n(3); let p = &mut g.spieler[i]; if mehr > 0 { p.geld = 20 + mehr * 2; p.naehr[k] = (40.0 + mehr as f32 * 4.0).min(85.0) } p.rechne(&d); p.leben = p.max_leben(&d);
        }
        g.start_runde(); let w = g.rng.n(g.spieler.len()); g.sag(w, Lage::Start, true);
        g
    }
    pub fn im_tempel(&self) -> bool { self.runde > self.d.regeln.etappen }
    pub fn km(&self) -> f32 {
        let r = &self.d.regeln; if self.im_tempel() { return (r.etappen * r.km) as f32 }
        let im = if self.phase == Phase::Lauf { (self.spieler.iter().map(|p| p.pos.x).fold(0.0, f32::max) / self.laenge).clamp(0.0, 1.0) } else { 1.0 };
        ((self.runde - 1) as f32 + im) * r.km as f32
    }
    fn nr(&mut self) -> u32 { self.next += 1; self.next }
    fn e(&mut self, e: Ereignis) { self.ereignisse.push(e) }
    pub fn sag(&mut self, wer: usize, lage: Lage, wichtig: bool) {
        if !wichtig && (self.spruch_pause > 0.0 || self.rng.f() > 0.4) { return }
        let art = self.spieler[wer].art;
        if let Some(l) = self.s.charaktere[art].get(&lage) { if l.is_empty() { return } let t = l[self.rng.n(l.len())].clone(); self.spruch_pause = 4.5; self.e(Ereignis::Spruch { wer, text: t }) }
    }
    fn aufstellen(&mut self, x: f32) {
        let n = self.spieler.len() as f32;
        for (i, p) in self.spieler.iter_mut().enumerate() { p.pos = v(x, (i as f32 - (n - 1.0) / 2.0) * 2.2); p.z = 0.0; p.vz = 0.0; p.alt = (p.pos, 0.0); p.sicher = p.pos; p.steht = true; p.tempo = v(0.0, 0.0); p.glatt = v(0.0, 0.0); p.fest = (0.0, 0.0, 0.0); p.fertig = false; p.karten.clear(); p.wahl = 0; p.rolle = 0.0; p.wirbel = 0.0; p.blick = 0.0; p.gespraech = None; p.uebel = 0.0; }
    }
    fn leeren(&mut self) { self.gegner.clear(); self.geschosse.clear(); self.funde.clear(); self.deko.clear(); self.staende.clear(); self.plattformen.clear(); self.trampoline.clear(); self.kisten.clear(); self.gefahren.clear(); self.vorfaelle.clear(); self.zeit = 0.0; self.warten = 0.0; self.e(Ereignis::Neu); }
    pub(crate) fn essen_wahl(&mut self) -> usize {
        let r = self.runde; let art = [Naehr::Protein, Naehr::Fett, Naehr::Kohlenhydrate][self.rng.n(3)]; let m: Vec<usize> = self.d.essen.iter().enumerate().filter(|(_, e)| e.art == art && e.ab <= r && r <= e.bis).map(|(i, _)| i).collect();
        if m.is_empty() { 0 } else { m[self.rng.n(m.len())] }
    }
    fn fund(&mut self, pos: V2, was: Beute) { let z = self.gelaende.hoehe(pos).max(0.0); let b = self.breite - 0.6; self.fund_hoch(v(pos.x.clamp(1.5, (self.laenge - 3.0).max(2.0)), pos.y.clamp(-b, b)), z, was) }
    pub(crate) fn fund_hoch(&mut self, pos: V2, z: f32, was: Beute) { let id = self.nr(); self.funde.push(Fund { id, pos, z, was, alter: 0.0 }) }
    pub(crate) fn kiste(&mut self, pos: V2, art: KistenArt) { let id = self.nr(); let z = self.gelaende.hoehe(pos); self.kisten.push(Kiste { id, art, pos, z, leben: match art { KistenArt::Fass => 10.0, KistenArt::Kiste => 14.0, KistenArt::Wagen => 70.0 + 8.0 * self.runde as f32 }, blitz: 0.0 }) }

    pub fn start_runde(&mut self) {
        self.leeren(); let d = self.d.clone(); let r = &d.regeln; let t = self.im_tempel(); let n = self.spieler.len() as f32;
        self.phase = Phase::Lauf; self.laenge = if t { r.laenge_etage } else { r.laenge }; self.breite = r.breite;
        self.kcal_ziel = ((r.kcal_start + r.kcal_pro_runde * (self.runde - 1) as f32) * if t { r.kcal_tempel } else { 1.0 } * (1.0 + r.mitspieler_kcal * (n - 1.0)) / 50.0).round() * 50.0;
        self.kcal = self.vorrat.min(self.kcal_ziel * 0.6); self.vorrat = 0.0; self.vorrueck = 0.0; self.troepfeln = 4.0; self.boss_da = false; self.liefer = 0.0;
        self.aufstellen(3.0); let anteil = self.kcal_ziel / n;
        for p in &mut self.spieler { p.voll *= 0.4; p.anteil = anteil; if p.am_boden { p.am_boden = false; p.leben = p.max_leben(&d) * 0.5 } p.leben = (p.leben + p.max_leben(&d) * 0.35).min(p.max_leben(&d)); p.satt_gesagt = false;
            for x in &mut p.naehr { *x *= 0.8 } for x in &mut p.supps { x.1 -= 1 } p.supps.retain(|x| x.1 > 0); p.rechne(&d); p.ausdauer = p.max_ausdauer(); p.puste = false; }
        // Wenig Sonne in der Daemmerung und im Tempel, zu fettig gegessen: Da fehlt schnell etwas
        if self.runde > 3 { let dunkel = self.runde > 7; for i in 0..self.spieler.len() { let w = self.rng.f(); if dunkel && w < 0.12 { self.mangel(i, Mangel::VitaminD) } else if self.spieler[i].naehr[1] > 45.0 && w < 0.4 { self.mangel(i, Mangel::Skorbut) } } }
        self.baue(); let l = self.laenge;
        for f in &mut self.funde { let h = self.gelaende.hoehe(f.pos); f.z = f.z.max(h).max(0.0) }
        for k in &mut self.kisten { k.z = self.gelaende.hoehe(k.pos) } self.kisten.retain(|k| k.z > -1.0);
        for _ in 0..1 + self.rng.n(2) + self.spieler.len() / 2 { let w = self.trank_wahl(); if let Some(p) = self.platz(16.0, l - 14.0) { self.fund(p, Beute::Trank(w)) } }
        let fehlt: Vec<Mangel> = self.spieler.iter().filter_map(|p| p.mangel).collect(); for m in fehlt { if let Some(p) = self.platz(16.0, l * 0.6) { self.fund(p, Beute::Supplement(d.heilt(m))) } }
        if self.runde == d.runden() { self.deko.push(Deko { art: DekoArt::Brunnen, pos: v(l - 9.0, -5.0), radius: 2.4, dreh: 0.0, gross: 1.0, z: 0.0 }) }
        let m = if t { format!("Etage {}: {}", self.runde - r.etappen, ETAGEN[(self.runde - r.etappen - 1) as usize % ETAGEN.len()]) } else { format!("{} · Kilometer {}", ["Innenstadt", "Vorort", "Wald", "Tempelberg"][self.biom()], (self.runde - 1) * r.km) };
        self.e(Ereignis::Meldung(m));
    }
    pub(crate) fn trank_wahl(&mut self) -> Trank { let t = self.spieler.iter().map(|p| p.trip).fold(0.0, f32::max); let w = self.rng.f(); if t > 1.0 && w < 0.35 { return Trank::Xanni } if t > 0.5 && w < 0.6 { return Trank::Wasser } [Trank::Kaffee, Trank::Energy, Trank::Bier, Trank::Ashwagandha, Trank::Stoner, Trank::Stoner, Trank::Wasser, Trank::Xanni][self.rng.n(8)] }

    fn karten(&mut self, wer: usize) {
        let art = self.spieler[wer].art; let mut alle: Vec<usize> = (0..self.d.upgrades.len()).filter(|&i| self.d.upgrades[i].nur.is_none_or(|n| n == art)).collect();
        let mut k = vec![]; while k.len() < 3 && !alle.is_empty() { let i = self.rng.n(alle.len()); k.push(alle.swap_remove(i)) }
        let p = &mut self.spieler[wer]; p.karten = k; p.wahl = 1; p.fertig = false;
    }
    fn geschafft(&mut self) {
        self.e(Ereignis::Geschafft); let w = self.rng.n(self.spieler.len()); self.sag(w, Lage::Ziel, true); self.gegner.clear(); self.geschosse.clear(); self.gefahren.clear();
        if self.runde >= self.d.runden() { self.phase = Phase::Ende { gewonnen: true }; return }
        let extra = ((self.kcal - self.kcal_ziel).max(0.0) / 100.0) as u32; for p in &mut self.spieler { p.geld += 7 + self.runde / 2 + extra.min(10) }
        self.phase = Phase::Karten; self.zeit = 0.0; for i in 0..self.spieler.len() { self.karten(i) }
        self.handicap = self.handicap.saturating_sub(1);
    }
    fn nach_karten(&mut self) {
        for p in &mut self.spieler { p.karten.clear() }
        let r = self.runde;
        if std::mem::take(&mut self.nach_wette) { self.runde += 1; self.start_runde() } else if matches!(r, 3 | 6 | 10 | 14 | 18 | 22 | 26 | 29) { self.rast(Ort::Supermarkt) } else if matches!(r, 4 | 8 | 13 | 20 | 25) { self.rast(Ort::Wette) } else { self.runde += 1; self.start_runde() }
    }
    fn rast(&mut self, o: Ort) {
        self.leeren(); self.phase = Phase::Rast(o); for p in &mut self.spieler { p.trip *= 0.5; p.muede *= 0.5 } self.laenge = if o == Ort::Supermarkt { 36.0 } else { 30.0 }; self.breite = if o == Ort::Supermarkt { 10.0 } else { 9.0 }; self.gelaende = Gelaende::neu(self.laenge); self.aufstellen(3.0); self.rabatt = 1.0; let d = self.d.clone();
        for p in &mut self.spieler { if p.am_boden { p.am_boden = false } p.leben = p.max_leben(&d); p.wagen.clear(); }
        let l = self.laenge;
        if o == Ort::Supermarkt {
            let mut alle: Vec<usize> = (0..d.upgrades.len()).filter(|&i| d.upgrades[i].nur.is_none_or(|n| self.spieler.iter().any(|p| p.art == n))).collect();
            for (i, (x, y)) in [(9.0, -4.2), (14.0, -4.2), (19.0, -4.2), (9.0, 3.2), (14.0, 3.2), (19.0, 3.2)].into_iter().enumerate() {
                self.deko.push(Deko { art: DekoArt::Regal, pos: v(x, y), radius: 1.5, dreh: 0.0, gross: 1.0, z: 0.0 });
                let k = self.rng.n(alle.len()); let u = alle.swap_remove(k); let _ = i;
                self.staende.push(Stand { pos: v(x, y + 2.0), ware: Ware::Upgrade(u), preis: self.preis(d.upgrades[u].preis), name: d.upgrades[u].name.clone() });
            }
            for (i, t) in [Trank::Kaffee, Trank::Energy, Trank::Bier, Trank::Ashwagandha, Trank::Stoner, Trank::Xanni, Trank::Wasser].into_iter().enumerate() {
                let x = 3.5 + i as f32 * 3.3; self.deko.push(Deko { art: DekoArt::Kuehlregal, pos: v(x, -9.2), radius: 1.2, dreh: 0.0, gross: 1.0, z: 0.0 });
                self.staende.push(Stand { pos: v(x, -7.4), ware: Ware::Trank(t), preis: self.preis(d.trank(t).preis), name: d.trank(t).name.clone() });
            }
            self.deko.push(Deko { art: DekoArt::Kuehlregal, pos: v(26.2, -9.2), radius: 1.2, dreh: 0.0, gross: 1.0, z: 0.0 });
            for (x, y) in [(24.0, -4.2), (24.0, 4.2)] { self.deko.push(Deko { art: DekoArt::Regal, pos: v(x, y), radius: 1.5, dreh: 0.0, gross: 1.0, z: 0.0 }); let k = { let mut k = self.rng.n(d.supplemente.len()); if let Some(m) = self.spieler.iter().find_map(|p| p.mangel) { k = d.heilt(m) } if self.staende.iter().any(|s| s.ware == Ware::Supplement(k)) { k = (k + 1) % d.supplemente.len() } k }; self.staende.push(Stand { pos: v(x, y + 2.0), ware: Ware::Supplement(k), preis: self.preis(d.supplemente[k].preis), name: d.supplemente[k].name.clone() }) }
            self.staende.push(Stand { pos: v(26.2, -7.4), ware: Ware::Proviant, preis: self.preis(10), name: "Proviant (300 kcal)".into() });
            self.deko.push(Deko { art: DekoArt::Kasse, pos: KASSE + v(0.0, -2.0), radius: 1.7, dreh: 0.0, gross: 1.0, z: 0.0 });
            self.deko.push(Deko { art: DekoArt::Toilette, pos: WC + v(0.0, -2.0), radius: 1.3, dreh: 0.0, gross: 1.0, z: 0.0 });
            self.e(Ereignis::Meldung(if self.im_tempel() { "Tempel-Kiosk".into() } else { format!("Supermarkt bei Kilometer {}", self.runde * d.regeln.km) }));
        } else {
            self.deko.push(Deko { art: DekoArt::Statue, pos: v(l / 2.0, -6.0), radius: 1.6, dreh: 0.0, gross: 2.2, z: 0.0 });
            self.e(Ereignis::Meldung("Rastplatz: Wagt ihr die Wette?".into()));
        }
        self.deko.push(Deko { art: DekoArt::Tor, pos: v(l, 0.0), radius: 0.0, dreh: 0.0, gross: 1.0, z: 0.0 });
    }
    fn preis(&self, p: u32) -> u32 { (p as f32 * (1.0 + 0.035 * self.runde as f32)).round() as u32 }
    fn wettkampf(&mut self) {
        self.leeren(); self.phase = Phase::Wettkampf; self.laenge = 34.0; self.breite = 10.0; let mut g = Gelaende::neu(34.0);
        for s in 0..g.spalten as i32 { for r in 0..REIHEN as i32 { let x = X0 + (s as f32 + 0.5) * ZELLE - 17.0; let y = (r as f32 + 0.5) * ZELLE - 12.0; if (x / 16.0).powi(2) + (y / 11.0).powi(2) > 1.0 { g.setz(s, r, GRUBE) } } } self.gelaende = g;
        self.aufstellen(8.0); for (x, y) in [(13.0, -7.0), (13.0, 7.0), (22.0, -7.0), (22.0, 7.0)] { self.kiste(v(x, y), KistenArt::Fass) }
        let wer = if self.im_tempel() { GegnerId::Grillkoenig } else { GegnerId::Trainer };
        self.setze(wer, v(25.0, 0.0)); let w = self.rng.n(self.spieler.len()); self.sag(w, Lage::Boss, true);
        let n = self.d.gegner(wer).name.clone(); self.e(Ereignis::Meldung(format!("{n}!")));
    }
    fn setze(&mut self, art: GegnerId, pos: V2) {
        if self.gegner.len() >= MAX_GEGNER { return }
        let z = self.gelaende.hoehe(pos); if z < -1.0 { return }
        let d = self.d.clone(); let a = d.gegner(art); let r = &d.regeln; let n = self.spieler.len() as f32; let boss = art.boss();
        let m = a.leben * (1.0 + r.leben_pro_runde * (self.runde - 1) as f32) * (1.0 + r.stufe_leben * self.stufe as f32) * if boss { 1.0 + 0.8 * (n - 1.0) } else { 1.0 };
        let id = self.nr(); let uhr = self.rng.r(0.4, 2.0);
        self.gegner.push(Gegner { id, art, pos, z, vz: 0.0, alt: (pos, z), steht: true, blick: 3.14, leben: m, max: m, blitz: 0.0, radius: a.radius, stoss: v(0.0, 0.0), uhr, lage: 0, ziel: v(0.0, 0.0), langsam: 0.0, laeuft: 0.0, verh: a.verhalten });
        if boss { self.ruf(id, art) }
    }
    fn ruf(&mut self, wer: u32, art: GegnerId) { let s = self.s.clone(); if let Some(l) = s.gegner.get(&art) { if !l.is_empty() { let t = l[self.rng.n(l.len())].clone(); self.ruf_pause = 4.0; self.e(Ereignis::Ruf { wer, art, text: t }) } } }
    fn welle(&mut self, mut punkte: f32, mitte: f32) {
        let d = self.d.clone(); let b = self.breite;
        while punkte >= 1.0 {
            let r = self.runde; let m: Vec<&GegnerArt> = d.gegner.iter().filter(|g| g.ab <= r && g.kosten <= punkte.max(1.0)).collect(); if m.is_empty() { break }
            let g = m[self.rng.n(m.len())]; punkte -= g.kosten; let gruppe = if g.id == GegnerId::Schnorrer { 3 } else { 1 };
            for _ in 0..8 { let p = v((mitte + self.rng.r(-5.0, 6.0)).min(self.laenge + 4.0), self.rng.r(-b, b)); if self.gelaende.hoehe(p) < -1.0 { continue } for k in 0..gruppe { if k > 0 { punkte -= g.kosten } self.setze(g.id, p + v(k as f32 * 0.8, (k % 2) as f32 * 0.9)) } break }
        }
    }
    fn schade(&mut self, gi: usize, schaden: f32, von: Option<usize>, stoss: V2) {
        let (mut s, mut krit) = (schaden, false);
        if let Some(w) = von { if self.rng.f() * 100.0 < self.spieler[w].w(Wert::Krit) + 4.0 + self.spieler[w].trip * 9.0 { s *= 2.0; krit = true } }
        let g = &mut self.gegner[gi]; if g.leben <= 0.0 { return } g.leben -= s; g.blitz = 0.1; if g.verh != Verhalten::Boss { g.stoss += stoss * if g.radius > 0.8 { 0.4 } else { 1.0 }; if stoss.len() > 9.0 && g.steht { g.vz = 6.0; g.steht = false } }
        let (pos, z, tot, art) = (g.pos, g.z, g.leben <= 0.0, g.art); self.e(Ereignis::Treffer { pos, z, schaden: s, krit });
        if let Some(w) = von { let d = self.d.clone(); let p = &mut self.spieler[w]; p.treffer += 1; let raub = p.w(Wert::Raub) / 100.0; if raub > 0.0 && !p.am_boden { p.leben = (p.leben + s.min(60.0) * raub).min(p.max_leben(&d)) } }
        if tot { self.besiegt(pos, z, art) }
    }
    fn besiegt(&mut self, pos: V2, z: f32, art: GegnerId) {
        self.bewertung += 1; self.e(Ereignis::Tod { pos, z, art });
        let dazu = match art { GegnerId::Tuersteher => 3, GegnerId::Trainer | GegnerId::Grillkoenig => 20, GegnerId::Chefkoch => 40, GegnerId::Goldjunge => 25, GegnerId::Schnorrer => (self.rng.f() < 0.35) as u32, _ => 1 }; for p in &mut self.spieler { p.geld += dazu }
        if art == GegnerId::Influencer { self.explosion(pos, z, 3.2, 26.0, 9.0) }
        if art.boss() { self.explosion(pos, z, 7.0, 200.0, 0.0); for _ in 0..8 { let w = Beute::Essen(self.essen_wahl()); let p = pos + v(self.rng.r(-4.0, 4.0), self.rng.r(-4.0, 4.0)); self.fund(p, w) } }
        let knapp = 1.0 - 0.5 * (self.zeit / 120.0).min(1.0); let chance = self.d.regeln.beute * knapp * if art == GegnerId::Schnorrer { 0.5 } else { 1.0 };
        if z < -1.0 { return }
        if self.phase == Phase::Lauf && self.rng.f() < chance { let w = Beute::Essen(self.essen_wahl()); self.fund(pos, w) } else if self.rng.f() < 0.015 { let w = self.trank_wahl(); self.fund(pos, Beute::Trank(w)) }
    }
    /// Trifft alle im Umkreis, zuendet Faesser mit an
    fn explosion(&mut self, pos: V2, z: f32, radius: f32, gegen: f32, team: f32) {
        self.e(Ereignis::Knall { pos, z, radius, gross: radius > 4.0 }); let hart = 1.0 + 0.1 * (self.runde - 1) as f32;
        if gegen > 0.0 { for g in 0..self.gegner.len() { let ab = self.gegner[g].pos - pos; if ab.len() < radius + self.gegner[g].radius && (self.gegner[g].z - z).abs() < 4.0 { self.schade(g, gegen * hart, None, ab.norm() * 16.0) } } }
        if team > 0.0 { for i in 0..self.spieler.len() { let ab = self.spieler[i].pos - pos; if ab.len() < radius && (self.spieler[i].z - z).abs() < 3.0 { self.verletze(i, team); let p = &mut self.spieler[i]; if !p.am_boden { p.tempo = ab.norm() * 14.0; p.vz = 8.0; p.steht = false } } } }
        for k in 0..self.kisten.len() { if self.kisten[k].leben > 0.0 && self.kisten[k].pos.dist(pos) < radius + 0.5 { self.triff_kiste(k, 99.0) } }
        if radius > 4.0 && self.rng.f() < 0.3 { let w = self.rng.n(self.spieler.len()); self.sag(w, Lage::Knall, false) }
    }
    fn triff_kiste(&mut self, k: usize, schaden: f32) {
        let q = &mut self.kisten[k]; if q.leben <= 0.0 { return } q.leben -= schaden; q.blitz = 0.1; if q.leben > 0.0 { return } let (pos, z, art) = (q.pos, q.z, q.art);
        match art {
            KistenArt::Fass => self.explosion(pos, z, 4.8, 60.0, 14.0),
            KistenArt::Kiste => { self.e(Ereignis::Knall { pos, z, radius: 1.2, gross: false }); let w = match self.rng.n(5) { 0 => Beute::Trank(self.trank_wahl()), 1 => Beute::Supplement(self.rng.n(self.d.supplemente.len())), _ => Beute::Essen(self.essen_wahl()) }; self.fund(pos, w); for p in &mut self.spieler { p.geld += 1 } }
            KistenArt::Wagen => { self.explosion(pos, z, 5.0, 40.0, 0.0); for i in 0..6 + self.spieler.len() { let w = Beute::Essen(self.essen_wahl()); self.fund(pos + v(2.6, 0.0).dreh(i as f32 * 0.8), w) } self.e(Ereignis::Meldung("Buffetwagen geknackt!".into())) }
        }
    }
    fn verletze(&mut self, i: usize, schaden: f32) {
        let d = self.d.clone(); let r = &d.regeln; let p = &mut self.spieler[i]; if p.am_boden || p.schutz > 0.0 || p.rolle > 0.0 { return }
        let s = schaden * (1.0 + r.schaden_pro_runde * (self.runde - 1) as f32) * (1.0 + r.stufe_schaden * self.stufe as f32) * (1.0 - 0.18 * p.satt(&d)) * (1.0 - 0.08 * p.muede);
        let ru = p.w(Wert::Ruestung); let s = if ru >= 0.0 { s * 15.0 / (15.0 + ru) } else { s * (1.0 - ru / 15.0) };
        p.leben -= s; p.schutz = 0.5; self.e(Ereignis::Verletzt { wer: i });
        if self.spieler[i].leben <= 0.0 { self.faellt_um(i) } else { self.sag(i, Lage::Verletzt, false) }
    }
    fn faellt_um(&mut self, i: usize) { let p = &mut self.spieler[i]; p.leben = 0.0; p.am_boden = true; p.rettung = 0.0; p.tempo = v(0.0, 0.0); p.gespraech = None; self.e(Ereignis::Umgefallen { wer: i }); self.sag(i, Lage::Umgefallen, true) }
    fn mangel(&mut self, i: usize, m: Mangel) {
        let d = self.d.clone(); let p = &mut self.spieler[i]; let h = d.heilt(m); if p.mangel.is_some() || p.supps.iter().any(|s| s.0 == h) { return }
        p.mangel = Some(m); p.rechne(&d); let t = format!("{}: {}", d.charaktere[p.art].name, d.mangel(m).name); self.e(Ereignis::Meldung(t));
    }
    fn supplement(&mut self, i: usize, k: usize) {
        let d = self.d.clone(); let p = &mut self.spieler[i]; p.supps.retain(|s| s.0 != k); p.supps.push((k, 3)); if p.supps.len() > 3 { p.supps.remove(0); }
        if p.mangel.is_some() && p.mangel == d.supplemente[k].heilt { p.mangel = None } p.rechne(&d); self.e(Ereignis::Supplement { wer: i, was: k });
    }
    fn iss(&mut self, i: usize, k: usize) {
        let d = self.d.clone(); let e = &d.essen[k]; let p = &mut self.spieler[i]; let kc = e.kcal * p.fak(Wert::Kcal); p.voll += e.kcal; p.kcal += kc; self.kcal += kc;
        let plus = e.kcal / p.anteil * 58.0; for x in 0..3 { p.naehr[x] = (p.naehr[x] + if x == e.art as usize { plus } else { plus * -0.3 }).clamp(0.0, 100.0) }
        p.rechne(&d); p.leben = (p.leben + 2.0).min(p.max_leben(&d)); p.ausdauer = (p.ausdauer + if e.art == Naehr::Kohlenhydrate { 18.0 } else { 4.0 }).min(p.max_ausdauer());
        let form = (0..3).find(|&x| p.naehr[x] > 60.0); let neu = form.is_some() && form != p.form; if form.is_some() { p.form = form }
        self.e(Ereignis::Gegessen { wer: i, kcal: kc, art: e.art }); if neu { self.sag(i, [Lage::Muskel, Lage::Dick, Lage::Flitzer][form.unwrap()], true) }
        if self.spieler[i].satt(&d) > 0.9 && !self.spieler[i].satt_gesagt { self.spieler[i].satt_gesagt = true; self.sag(i, Lage::Satt, true) }
    }
    fn trinken(&mut self, i: usize, t: Trank) {
        let d = self.d.clone(); let p = &mut self.spieler[i]; let mut lage = Lage::Trinken;
        match t {
            Trank::Wasser => p.trip = (p.trip - 1.0).max(0.0), Trank::Stoner => { p.trip = (p.trip + 1.6).min(5.0); lage = Lage::Trip }
            Trank::Xanni => { p.trip = 0.0; p.muede = (p.muede + 1.0).min(4.0); if p.muede > 1.5 { lage = Lage::Muede } } _ => {}
        }
        // Wasser und Pille ueberschreiben kein laufendes Getraenk
        if !matches!(t, Trank::Wasser | Trank::Xanni) || p.trank.is_none() { p.trank = Some((t, d.trank(t).dauer)) } p.leben = (p.leben + 8.0).min(p.max_leben(&d)); p.rechne(&d);
        self.e(Ereignis::Getrunken { wer: i, was: t }); self.sag(i, lage, lage != Lage::Trinken);
    }

    pub fn schritt(&mut self, ein: &[Eingabe]) {
        self.ereignisse.clear(); self.zeit += DT; self.gesamtzeit += DT; self.spruch_pause -= DT; self.ruf_pause -= DT;
        for p in &mut self.spieler { p.alt = (p.pos, p.z) } for g in &mut self.gegner { g.alt = (g.pos, g.z) } for g in &mut self.gefahren { g.alt = (g.pos, g.z) }
        for q in &mut self.plattformen { q.alt = q.pos; q.phase += DT * q.takt; q.pos = q.mitte + q.weg * q.phase.sin(); if q.alt.len() < 0.01 { q.alt = q.pos } }
        match self.phase.clone() {
            Phase::Ende { .. } => {}
            Phase::Karten => {
                for i in 0..self.spieler.len() {
                    let e = ein.get(i).copied().unwrap_or_default(); let d = self.d.clone(); let p = &mut self.spieler[i]; if p.fertig { continue } let n = p.karten.len();
                    if e.links { p.wahl = (p.wahl + n - 1) % n } if e.rechts { p.wahl = (p.wahl + 1) % n }
                    if e.ok && self.zeit > 0.4 { p.upgrades.push(p.karten[p.wahl]); p.fertig = true; let alt = p.max_leben(&d); p.rechne(&d); p.leben = (p.leben + (p.max_leben(&d) - alt).max(0.0)).min(p.max_leben(&d)); self.e(Ereignis::Gekauft { wer: i }) }
                }
                if self.spieler.iter().all(|p| p.fertig) { self.nach_karten() }
            }
            Phase::Lauf | Phase::Wettkampf => { self.bewege(ein); self.kampf(ein); self.gefahr_schritt(); self.regie() }
            Phase::Rast(o) => { self.bewege(ein); self.rasten(o, ein) }
        }
    }

    fn bewege(&mut self, ein: &[Eingabe]) {
        let d = self.d.clone(); let lauf = self.phase == Phase::Lauf; let rast = matches!(self.phase, Phase::Rast(_)); let offen = self.tor_offen(); let zeit = self.gesamtzeit;
        // Vorderster Mensch fuehrt; wer weit zurueckfaellt, wird in einer Blase nachgeholt
        let mensch = self.spieler.iter().any(|p| !p.bot && !p.am_boden); let vorn = self.spieler.iter().filter(|p| !p.am_boden && (!p.bot || !mensch)).max_by(|a, b| a.pos.x.total_cmp(&b.pos.x)).map(|p| (p.pos, p.sicher));
        let alle: Vec<(V2, f32, bool)> = self.spieler.iter().map(|p| (p.pos, p.z, p.am_boden)).collect(); let mut krampf = vec![]; let mut ev = vec![]; let mut sturz = vec![]; let wuerfel = self.rng.f(); let Spiel { spieler, gelaende, plattformen, trampoline, deko, kisten, .. } = self;
        for (i, p) in spieler.iter_mut().enumerate() {
            for t in [&mut p.takt, &mut p.schlag, &mut p.zieht, &mut p.faehig, &mut p.wirbel, &mut p.schutz, &mut p.uebel, &mut p.coyote, &mut p.puffer] { *t = (*t - DT).max(0.0) }
            p.trip = (p.trip - DT * 0.07).max(0.0); p.muede = (p.muede - DT * 0.06).max(0.0);
            if let Some((_, z)) = &mut p.trank { *z -= DT; if *z <= 0.0 { p.trank = None; p.rechne(&d) } }
            p.voll = (p.voll - p.anteil * 0.016 * p.fak(Wert::Verdauung) * DT).max(0.0); p.leben = p.leben.min(p.max_leben(&d));
            let e = ein.get(i).copied().unwrap_or_default(); let mut r = e.richtung; if r.len() > 1.0 { r = r.norm() } if p.bot { p.glatt = p.glatt + (r - p.glatt) * 0.14; r = p.glatt; if r.len() < 0.12 { r = v(0.0, 0.0) } }
            if p.am_boden || p.gespraech.is_some() { r = v(0.0, 0.0) } if p.trip > 1.5 { r = r.dreh((zeit * 1.7 + i as f32).sin() * 0.12 * (p.trip - 1.0)) }
            let max = p.max_ausdauer(); p.sprintet = e.sprint && r.len() > 0.2 && !p.puste && p.ausdauer > 0.0;
            if p.sprintet { if !rast { p.ausdauer -= 26.0 * DT } if p.ausdauer <= 0.0 { p.puste = true; if wuerfel < 0.2 && lauf { krampf.push(i) } } } else { p.ausdauer = (p.ausdauer + (10.0 + 0.06 * max) * DT).min(max); if p.ausdauer > max * 0.3 { p.puste = false } }
            let mal = if self.handicap > 0 && lauf { 0.85 } else { 1.0 } * if p.sprintet { 1.38 } else { 1.0 };
            if p.rolle > 0.0 { p.rolle -= DT; p.tempo = p.rollt * 25.0; p.vz = p.vz.max(0.0) } else { let soll = r * (p.lauftempo(&d) * mal); let k = if !p.steht { 0.10 } else if r.len() < 0.1 { 0.34 } else { 0.26 }; p.tempo = p.tempo + (soll - p.tempo) * k }
            if r.len() > 0.2 && p.zieht <= 0.0 { p.blick = r.y.atan2(r.x) }
            // Waagerecht, je Achse einzeln, damit man an Kanten entlanggleitet
            for q in [v(p.tempo.x * DT, 0.0), v(0.0, p.tempo.y * DT)] { if gelaende.frei(p.pos + q, 0.42, p.z) { p.pos += q } else if q.x != 0.0 { p.tempo.x *= 0.5 } else { p.tempo.y *= 0.5 } }
            for (k, (q, z, b)) in alle.iter().enumerate() { if k != i && !b && (z - p.z).abs() < 1.2 { let ab = p.pos - *q; let l = ab.len(); if l < 1.0 { let s = if l > 0.01 { ab.norm() } else { v(0.0, i as f32 - 1.5) } * ((1.0 - l) * 0.12); if gelaende.frei(p.pos + s, 0.42, p.z) { p.pos += s } } } }
            for h in deko.iter() { if h.radius > 0.0 && p.z < h.z + 1.5 && p.z > h.z - 1.0 { let ab = p.pos - h.pos; let min = h.radius + 0.45; if ab.len() < min { p.pos = h.pos + ab.norm() * min } } }
            for h in kisten.iter() { if p.z < h.z + 1.1 && p.z > h.z - 1.0 { let ab = p.pos - h.pos; if ab.len() < 1.0 { p.pos = h.pos + ab.norm() } } }
            let b = self.breite - 0.4; p.pos.y = p.pos.y.clamp(-b, b);
            let max = if lauf { if offen { self.laenge + 3.0 } else { self.laenge - 1.5 } } else { self.laenge + if rast { 2.0 } else { 4.0 } }; p.pos.x = p.pos.x.clamp(if self.phase == Phase::Wettkampf { -4.0 } else { 0.5 }, max.max(0.5));
            // Senkrecht
            let fest = gelaende.boden(p.pos, 0.34, p.z + 0.45); let mut h = fest; let mut auf = false;
            for q in plattformen.iter() { if q.drauf(p.pos) && q.z <= p.z + 0.45 && q.z >= h { h = q.z; auf = true; if p.steht { p.pos += q.pos - q.alt } } }
            let sp = p.fak(Wert::Sprung).sqrt() * (1.0 - 0.06 * p.muede); if e.ok && !rast && !p.am_boden { p.puffer = 0.13 }
            if p.puffer > 0.0 && (p.steht || p.coyote > 0.0) { p.vz = 11.6 * sp; p.steht = false; p.coyote = 0.0; p.puffer = 0.0; p.spruenge = 1; ev.push(Ereignis::Sprung { wer: i, doppelt: false }) }
            else if p.puffer > 0.0 && p.spruenge < 2 && !p.steht { p.vz = 10.2 * sp; p.puffer = 0.0; p.spruenge = 2; ev.push(Ereignis::Sprung { wer: i, doppelt: true }) }
            if !p.steht { let g = if p.vz > 0.0 && !e.halten && !p.bot { 62.0 } else if p.vz > 0.0 { 31.0 } else { 40.0 }; p.vz = (p.vz - g * DT).max(-26.0); p.z += p.vz * DT }
            if p.vz <= 0.0 { if p.z <= h + 0.02 || p.steht && h >= p.z - 0.45 { if !p.steht && p.vz < -7.0 { ev.push(Ereignis::Landung { wer: i }) } p.z = h; p.vz = 0.0; p.steht = true; p.spruenge = 0 } else if p.steht { p.steht = false; p.coyote = 0.1; p.spruenge = 1 } }
            if p.steht && !auf && gelaende.boden(p.pos, 0.0, 99.0) == p.z && [v(1.0, 0.0), v(-1.0, 0.0), v(0.0, 1.0), v(0.0, -1.0)].iter().all(|o| gelaende.hoehe(p.pos + *o) > -1.0) { p.sicher = p.pos }
            if p.steht && trampoline.iter().any(|t| t.dist(p.pos) < 1.3) { p.vz = 18.5; p.steht = false; p.spruenge = 1; p.z += 0.1; ev.push(Ereignis::Trampolin { wer: i }) }
            if p.z < -7.0 { sturz.push(i) }
            // Mitlaeufer, die sich festgelaufen haben, kommen in der Blase weiter
            if p.bot && lauf && !p.am_boden { if p.pos.x > p.fest.0 + 1.0 || p.kcal > p.fest.1 || p.pos.x > self.laenge - 25.0 && !offen { p.fest = (p.pos.x.max(p.fest.0), p.kcal, 0.0) } else { p.fest.2 += DT; if p.fest.2 > 8.0 { p.fest.2 = 0.0; for k in 3..14 { let q = v(p.fest.0 + k as f32, p.pos.y); if gelaende.hoehe(q) > -1.0 && gelaende.frei(q, 0.5, gelaende.hoehe(q)) { p.pos = q; p.z = gelaende.hoehe(q) + 4.0; p.alt = (p.pos, p.z); p.steht = false; break } } } } }
            if let Some((v0, si)) = vorn { if lauf && p.pos.x < v0.x - 21.0 { p.pos = si + v(-0.6, (i as f32 - 1.5) * 0.4); p.z = gelaende.hoehe(p.pos).max(gelaende.hoehe(si)) + 5.0; p.alt = (p.pos, p.z); p.vz = 0.0; p.steht = false; p.schutz = 1.2; p.sicher = si } }
        }
        self.ereignisse.append(&mut ev); for i in krampf { self.mangel(i, Mangel::Krampf) }
        for i in sturz {
            let pos = self.spieler[i].pos; self.e(Ereignis::Sturz { wer: i, pos }); let p = &mut self.spieler[i]; let bot = p.bot; let ml = p.max_leben(&d);
            // Mitlaeufer landen auf der anderen Seite, Menschen dort, wo sie sicher standen
            let mut ziel = p.sicher; if bot { for k in 0..14 { let q = v(pos.x + k as f32, p.sicher.y); if self.gelaende.boden(q, 0.8, 99.0) > -1.0 && self.gelaende.hoehe(q) > -1.0 && self.gelaende.hoehe(q + v(0.9, 0.0)) > -1.0 { ziel = q; break } } }
            p.pos = ziel; p.z = self.gelaende.hoehe(ziel).max(0.0) + 4.0; p.alt = (p.pos, p.z); p.vz = 0.0; p.tempo = v(0.0, 0.0); p.steht = false; p.spruenge = 1;
            if !p.am_boden { p.leben -= ml * if bot { 0.05 } else { 0.16 }; p.schutz = 1.6; if p.leben <= 0.0 { self.faellt_um(i) } else { self.sag(i, Lage::Fall, !bot) } }
        }
    }
    pub fn tor_offen(&self) -> bool { self.kcal >= self.kcal_ziel && !self.gegner.iter().any(|g| g.verh == Verhalten::Boss) }

    fn kampf(&mut self, ein: &[Eingabe]) {
        let d = self.d.clone();
        for i in 0..self.spieler.len() {
            let e = ein.get(i).copied().unwrap_or_default();
            if self.spieler[i].am_boden {
                let pos = self.spieler[i].pos; let hilfe = self.spieler.iter().enumerate().filter(|(k, q)| *k != i && !q.am_boden && q.pos.dist(pos) < 2.6).count() as f32;
                let p = &mut self.spieler[i]; p.rettung = if hilfe > 0.0 { p.rettung + DT * hilfe / 2.0 } else { (p.rettung - DT * 0.3).max(0.0) };
                if p.rettung >= 1.0 { p.am_boden = false; p.leben = p.max_leben(&d) * 0.45; p.schutz = 1.5; self.e(Ereignis::Aufgestanden { wer: i }); self.sag(i, Lage::Aufgestanden, true) }
                continue;
            }
            if e.trinken { if let Some(t) = self.spieler[i].tasche.take() { self.trinken(i, t) } }
            if e.waffe { let p = &mut self.spieler[i]; p.waffe = 1 - p.waffe; p.takt = 0.1; self.e(Ereignis::Waffe { wer: i }); self.sag(i, Lage::Waffe, false) }
            if e.kraft && self.spieler[i].faehig <= 0.0 { self.faehigkeit(i, e.richtung) }
            let (pos, z, vz) = { let p = &self.spieler[i]; (p.pos, p.z, p.vz) };
            if self.spieler[i].wirbel > 0.0 && (self.spieler[i].wirbel / DT) as u32 % 9 == 0 { let s = self.schaden(i) * 0.5; self.rundum(i, pos, z, 4.6, s, 7.0) }
            if self.spieler[i].rolle > 0.0 && (self.spieler[i].rolle / DT) as u32 % 5 == 0 { let s = 22.0 * self.spieler[i].fak(Wert::Schaden); self.rundum(i, pos, z, 2.4, s, 14.0) }
            // Auf den Kopf springen
            if vz < -2.0 { if let Some(g) = self.gegner.iter().position(|g| g.leben > 0.0 && g.pos.dist(pos) < g.radius + 0.65 && z > g.z + 0.7 && z < g.z + 1.2 + g.radius * 1.6) { let s = 24.0 * self.spieler[i].fak(Wert::Schaden); self.schade(g, s, Some(i), v(0.0, 0.0)); let p = &mut self.spieler[i]; p.vz = 11.0; p.spruenge = 1; p.schutz = p.schutz.max(0.25); self.e(Ereignis::Stampfer { wer: i }) } }
            self.schlage(i);
        }
        // Geschosse
        let mut gs = std::mem::take(&mut self.geschosse);
        for s in &mut gs {
            s.pos += s.tempo * DT; s.z += s.vz * DT; s.zeit -= DT;
            match s.von {
                Some(w) => { for g in 0..self.gegner.len() { if s.rest == 0 { break } let q = &self.gegner[g]; let hoch = q.z + 0.9 * (q.radius / 0.55).max(1.0); if q.leben > 0.0 && q.pos.dist(s.pos) < q.radius + 0.45 && (s.z - hoch).abs() < 1.5 + q.radius && !s.getroffen.contains(&q.id) { s.getroffen.push(q.id); s.rest -= 1; self.schade(g, s.schaden, Some(w), s.tempo.norm() * 2.5) } }
                    for k in 0..self.kisten.len() { if s.rest > 0 && self.kisten[k].leben > 0.0 && self.kisten[k].pos.dist(s.pos) < 1.0 && (s.z - self.kisten[k].z - 0.8).abs() < 1.4 && !s.getroffen.contains(&self.kisten[k].id) { s.getroffen.push(self.kisten[k].id); s.rest -= 1; self.triff_kiste(k, s.schaden) } } }
                None => for i in 0..self.spieler.len() { let p = &self.spieler[i]; if !p.am_boden && p.pos.dist(s.pos) < 0.8 && (s.z - p.z - 0.9).abs() < 1.3 { if p.schutz <= 0.0 && s.modell == 10 { self.spieler[i].uebel = 3.5 } self.verletze(i, s.schaden); s.rest = 0 } },
            }
            if self.gelaende.hoehe(s.pos) > s.z + 0.1 || self.deko.iter().any(|h| h.radius > 0.0 && s.z < h.z + 1.6 && h.pos.dist(s.pos) < h.radius * 0.8) { s.rest = 0 }
        }
        gs.retain(|s| s.zeit > 0.0 && s.rest > 0); gs.append(&mut self.geschosse); self.geschosse = gs;
        self.gegner_schritt(); self.kisten.retain(|k| k.leben > 0.0); for k in &mut self.kisten { k.blitz = (k.blitz - DT).max(0.0) }
        // Einsammeln
        let mut fu = std::mem::take(&mut self.funde);
        fu.retain_mut(|f| {
            f.alter += DT; let mut wer = None; let mut nah = f32::MAX;
            for (i, p) in self.spieler.iter().enumerate() { let a = p.pos.dist(f.pos).max((p.z - f.z).abs() - 1.2); if !p.am_boden && a < nah && (!matches!(f.was, Beute::Trank(_)) || p.tasche.is_none()) { nah = a; wer = Some(i) } }
            let Some(i) = wer else { return true }; let sog = 2.2 * self.spieler[i].fak(Wert::Sog) * (1.0 + self.spieler[i].trip * 0.15); if nah > sog { return true }
            if matches!(f.was, Beute::Essen(_)) && self.spieler[i].satt(&d) >= 0.995 { return true }
            if nah > 0.9 { f.pos += (self.spieler[i].pos - f.pos).norm() * (16.0 * DT); f.z += (self.spieler[i].z - f.z) * 0.2; return true }
            match f.was {
                Beute::Essen(k) => self.iss(i, k), Beute::Supplement(k) => self.supplement(i, k),
                Beute::Trank(t) => { self.spieler[i].tasche = Some(t); self.ereignisse.push(Ereignis::Aufgehoben { wer: i }) }
            }
            false
        });
        fu.append(&mut self.funde); self.funde = fu;
    }
    fn rundum(&mut self, i: usize, pos: V2, z: f32, weit: f32, s: f32, stoss: f32) {
        for g in 0..self.gegner.len() { let ab = self.gegner[g].pos - pos; if ab.len() < weit + self.gegner[g].radius && (self.gegner[g].z - z).abs() < 3.0 { self.schade(g, s, Some(i), ab.norm() * stoss) } }
        for k in 0..self.kisten.len() { if self.kisten[k].pos.dist(pos) < weit { self.triff_kiste(k, s) } }
    }
    fn schaden(&self, i: usize) -> f32 { let p = &self.spieler[i]; p.waffe(&self.d).schaden * p.fak(Wert::Schaden) }
    fn faehigkeit(&mut self, i: usize, r: V2) {
        let d = self.d.clone(); let p = &mut self.spieler[i]; let c = &d.charaktere[p.art]; p.faehig = c.abkling; let (pos, z) = (p.pos, p.z);
        match c.faehigkeit {
            Faehigkeit::Wirbel => { p.wirbel = 1.4; p.schutz = p.schutz.max(1.0) }
            Faehigkeit::Rolle => { p.rolle = 0.34; p.rollt = if r.len() > 0.2 { r.norm() } else { v(p.blick.cos(), p.blick.sin()) } }
            Faehigkeit::Glitsch => { let s = 24.0 * p.fak(Wert::Schaden); for g in 0..self.gegner.len() { let ab = self.gegner[g].pos - pos; if ab.len() < 8.0 { self.gegner[g].langsam = 4.0; self.schade(g, s, Some(i), ab.norm() * 15.0) } } self.e(Ereignis::Knall { pos, z, radius: 8.0, gross: false }) }
            Faehigkeit::Pausenbrot => for p in &mut self.spieler { if p.pos.dist(pos) < 10.0 { if p.am_boden { p.rettung += 0.5 } else { p.leben = (p.leben + 30.0).min(p.max_leben(&d)) } } },
        }
        self.e(Ereignis::Faehigkeit { wer: i });
    }
    /// Greift von allein an: naechster Gegner, sonst Kisten und Faesser in der Naehe
    fn schlage(&mut self, i: usize) {
        let d = self.d.clone(); let p = &self.spieler[i]; if p.takt > 0.0 || p.rolle > 0.0 || p.wirbel > 0.0 { return } let w = p.waffe(&d); let (pos, z) = (p.pos, p.z);
        let weit = w.reichweite * p.fak(Wert::Reichweite);
        let ziel = self.gegner.iter().filter(|g| g.leben > 0.0 && (g.z - z).abs() < 4.5).map(|g| (g.pos, g.z + 0.9 * (g.radius / 0.55).max(1.0), g.pos.dist(pos) - g.radius)).chain(self.kisten.iter().filter(|k| (k.z - z).abs() < 2.0 && (k.art != KistenArt::Fass || k.pos.dist(pos) > 5.0 && self.gegner.iter().any(|g| g.pos.dist(k.pos) < 4.0))).map(|k| (k.pos, k.z + 0.8, k.pos.dist(pos) + if k.art == KistenArt::Fass { -3.0 } else { 3.0 }))).filter(|x| x.2 < weit).min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((ziel, zz, _)) = ziel else { return };
        let r = (ziel - pos).norm(); let s = self.schaden(i); let takt = w.takt / p.fak(Wert::Angriff) * (1.0 + 0.1 * p.muede); let mehr = p.w(Wert::Anzahl).max(0.0) as u32;
        let p = &mut self.spieler[i]; p.takt = takt; p.schlag = takt.min(0.2); p.zieht = 0.35; p.blick = r.y.atan2(r.x); p.hand = !p.hand; let hand = if p.hand { 0.4 } else { -0.4 };
        match w.art {
            WaffenArt::Schlag => { self.e(Ereignis::Schlag { wer: i }); let weit = weit * (1.0 + 0.1 * mehr as f32); let s = s * (1.0 + 0.2 * mehr as f32);
                for g in 0..self.gegner.len() { let ab = self.gegner[g].pos - pos; let n = ab.norm(); if ab.len() - self.gegner[g].radius < weit && (self.gegner[g].z - z).abs() < 2.6 && n.x * r.x + n.y * r.y > 0.2 { self.schade(g, s, Some(i), n * 8.0) } }
                for k in 0..self.kisten.len() { let ab = self.kisten[k].pos - pos; if ab.len() < weit && ab.norm().x * r.x + ab.norm().y * r.y > 0.2 { self.triff_kiste(k, s) } } }
            WaffenArt::Wurf => { self.e(Ereignis::Schuss { wer: i }); let n = w.anzahl + mehr; let hoch = z + 1.0; let weg = (ziel.dist(pos)).max(1.0);
                for k in 0..n { let a = (k as f32 - (n - 1) as f32 / 2.0) * 0.17 + self.rng.r(-0.03, 0.03); let id = self.nr(); self.geschosse.push(Geschoss { id, pos: pos + r * 0.7 + v(-r.y, r.x) * hand, z: hoch, tempo: r.dreh(a) * w.flug, vz: (zz - hoch) / weg * w.flug, zeit: weit / w.flug * 1.15, schaden: s, rest: w.durchschlag, von: Some(i), getroffen: vec![], modell: w.modell as usize }) } }
        }
    }
    fn gegner_schritt(&mut self) {
        let d = self.d.clone(); let ziele: Vec<(usize, V2, f32)> = self.spieler.iter().enumerate().filter(|(_, p)| !p.am_boden).map(|(i, p)| (i, p.pos, p.z)).collect(); if ziele.is_empty() { return }
        let orte: Vec<(V2, f32)> = self.gegner.iter().map(|g| (g.pos, g.radius)).collect(); let mut treffer = vec![]; let mut knalle = vec![]; let mut schuesse = vec![]; let mut rufe = vec![]; let mut tief = vec![]; let Spiel { gegner, gelaende, deko, .. } = self;
        for (gi, g) in gegner.iter_mut().enumerate() {
            if g.leben <= 0.0 { continue } let a = d.gegner(g.art); g.blitz = (g.blitz - DT).max(0.0); g.langsam = (g.langsam - DT).max(0.0); g.uhr -= DT;
            let &(zi, zp, zz) = ziele.iter().min_by(|a, b| a.1.dist(g.pos).total_cmp(&b.1.dist(g.pos))).unwrap(); let ab = zp - g.pos; let weit = ab.len(); let hin = ab.norm();
            let mut t = a.tempo * if g.langsam > 0.0 { 0.4 } else { 1.0 }; let mut r = hin;
            match g.verh {
                Verhalten::Lauf => {}
                Verhalten::Sturm => match g.lage { 0 => if weit < 8.0 && g.uhr <= 0.0 { g.lage = 1; g.uhr = 0.5; g.ziel = hin }, 1 => { t = 0.0; if g.uhr <= 0.0 { g.lage = 2; g.uhr = 0.6 } }, _ => { r = g.ziel; t = 16.0; if g.uhr <= 0.0 { g.lage = 0; g.uhr = 2.0 } } },
                Verhalten::Wurf => { if weit < 6.0 { r = hin * -0.6 } else if weit < 10.0 { t = 0.0 } if g.uhr <= 0.0 && weit < 13.0 { g.uhr = if g.art == GegnerId::Grill { 2.6 } else { 1.9 }; schuesse.push((g.pos, g.z + 1.2, hin * 10.0, (zz - g.z) / weit.max(1.0) * 10.0, a.schaden, if g.art == GegnerId::Grill { 10 } else { 11 })) } }
                Verhalten::Platzer => match g.lage { 0 => if weit < 2.0 { g.lage = 1; g.uhr = 0.55 }, _ => { t = 0.0; if g.uhr <= 0.0 { g.leben = 0.0; knalle.push((g.pos, g.z, 3.2, a.schaden)) } } },
                Verhalten::Raser => { if g.lage == 0 { g.lage = 4; g.ziel = v(if ab.x < 0.0 { -1.0 } else { 1.0 }, 0.0) } r = v(g.ziel.x, (ab.y * 0.12).clamp(-0.3, 0.3)) }
                Verhalten::Flucht => { r = v(1.0, (g.uhr * 2.0).sin() * 0.5); if weit > 12.0 { t *= 0.3 } if weit < 4.0 { t *= 1.1 } }
                Verhalten::Boss => {
                    let wut = if g.leben < g.max * 0.4 { 1.4 } else { 1.0 };
                    match g.lage {
                        0 => { t *= wut; if g.uhr <= 0.0 { if weit < 16.0 && (g.id + (g.leben as u32)) % 2 == 0 { g.lage = 1; g.uhr = 0.75; g.ziel = hin } else { g.lage = 3; g.uhr = 0.7 } } }
                        1 => { t = 0.0; if g.uhr <= 0.0 { g.lage = 2; g.uhr = 0.7; g.vz = 9.0; g.steht = false } }
                        2 => { r = g.ziel; t = 18.0; if g.uhr <= 0.0 { g.lage = 0; g.uhr = 2.2 / wut; knalle.push((g.pos, g.z, 4.6, a.schaden)) } }
                        _ => { t = 0.0; if g.uhr <= 0.0 { g.lage = 0; g.uhr = 2.0 / wut; let n = if wut > 1.0 { 16 } else { 11 }; let m = if g.art == GegnerId::Trainer { 12 } else { 10 }; for k in 0..n { schuesse.push((g.pos, g.z + 1.0, hin.dreh(k as f32 / n as f32 * 6.283) * 8.5, 0.0, a.schaden * 0.6, m)) } if g.art != GegnerId::Trainer { rufe.push((g.pos, g.art)) } } }
                    }
                }
            }
            let mut weg = v(0.0, 0.0); if g.lage != 2 { for (k, (o, ra)) in orte.iter().enumerate() { if k != gi { let q = g.pos - *o; let l = q.len(); let m = (ra + g.radius) * 1.1; if l < m { weg += if l > 0.01 { q * ((m - l) / l) } else { v(0.1, 0.0) } } } } }
            let geh = r * (t * DT); g.laeuft = g.laeuft * 0.8 + t * r.len() * 0.2; let q = geh + weg * 0.12; let boss = g.verh == Verhalten::Boss;
            // Kanten: hochspringen, ueber Gruben springen oder stehen bleiben. Gestossene fallen hinein.
            if g.steht && t > 0.1 { let vor = g.pos + r.norm() * (g.radius + 0.5); let h = gelaende.hoehe(vor); if h > g.z + 0.4 { if h < g.z + 3.2 { g.vz = 11.0 + (h - g.z) * 1.6; g.steht = false } } else if h < -1.0 && g.stoss.len() < 3.0 { let drueben = (2..6).any(|k| gelaende.hoehe(g.pos + r.norm() * k as f32) > -1.0); if drueben && !boss { g.vz = 11.0; g.steht = false } } }
            let schub = if g.steht { q } else { geh * 1.25 }; for s in [v(schub.x, 0.0), v(0.0, schub.y)] { let n = g.pos + s; let h = gelaende.hoehe(n); if h <= g.z + 0.4 && (h > -1.0 || !g.steht) { g.pos = n } }
            for s in [v(g.stoss.x * DT, 0.0), v(0.0, g.stoss.y * DT)] { let n = g.pos + s; let h = gelaende.hoehe(n); if h <= g.z + 0.5 && (h > -1.0 || !boss) { g.pos = n } }
            g.stoss = g.stoss * 0.88; if t > 0.1 || g.lage == 1 { g.blick = if matches!(g.verh, Verhalten::Raser | Verhalten::Flucht) { r.y.atan2(r.x) } else { hin.y.atan2(hin.x) } }
            for h in deko.iter() { if h.radius > 0.0 && g.z < h.z + 1.5 { let q = g.pos - h.pos; let m = h.radius + g.radius * 0.8; if q.len() < m { g.pos = h.pos + q.norm() * m; let seit = v(-q.y, q.x).norm(); let vz = if seit.x * r.x + seit.y * r.y > 0.0 { 1.0 } else { -1.0 }; g.pos += seit * (vz * t * DT) } } }
            let b = self.breite; g.pos.y = g.pos.y.clamp(-b, b);
            let h = gelaende.hoehe(g.pos); if !g.steht { g.vz -= 32.0 * DT; g.z += g.vz * DT } if g.vz <= 0.0 { if g.z <= h + 0.02 && g.z > h - 1.5 || g.steht && h > g.z - 1.6 { g.z = h; g.vz = 0.0; g.steht = true } else { g.steht = false } }
            if boss && self.phase == Phase::Lauf && g.pos.x < self.laenge - 34.0 { g.pos.x = self.laenge - 34.0 }
            if g.z < -7.0 { if boss { g.pos = v(if self.phase == Phase::Lauf { self.laenge - 14.0 } else { 17.0 }, 0.0); g.z = 6.0; g.vz = 0.0 } else { g.leben = 0.0; tief.push((g.pos, g.z, g.art)) } }
            if weit < g.radius + 0.7 && (zz - g.z).abs() < 1.3 && g.verh != Verhalten::Platzer && a.schaden > 0.0 { treffer.push((zi, a.schaden, g.art, r)) }
        }
        for (i, s, art, r) in treffer { let vor = self.spieler[i].schutz <= 0.0; self.verletze(i, s); if vor { let p = &mut self.spieler[i]; if art == GegnerId::Schnorrer { p.geld = p.geld.saturating_sub(1) } if art == GegnerId::Roller { p.tempo = r * 18.0; p.vz = 6.0; p.steht = false } } }
        for (p, z, r, s) in knalle { self.explosion(p, z, r, if r < 4.0 { 20.0 } else { 0.0 }, s) } for (p, z, a) in tief { self.besiegt(p, z, a) }
        for (pos, z, tempo, vz, schaden, modell) in schuesse { let id = self.nr(); self.geschosse.push(Geschoss { id, pos, z, tempo, vz, zeit: 2.6, schaden, rest: 1, von: None, getroffen: vec![], modell }) }
        for (p, a) in rufe { if self.gegner.len() > 45 { break } for k in 0..3 { self.setze(if a == GegnerId::Chefkoch { GegnerId::Influencer } else { GegnerId::Grill }, p + v(2.8, 0.0).dreh(k as f32 * 2.1)) } }
        if self.ruf_pause <= 0.0 { let nah: Vec<(u32, GegnerId)> = self.gegner.iter().filter(|g| ziele.iter().any(|z| z.1.dist(g.pos) < 10.0)).map(|g| (g.id, g.art)).collect(); if !nah.is_empty() { let (id, a) = nah[self.rng.n(nah.len())]; self.ruf(id, a) } self.ruf_pause = self.ruf_pause.max(2.5) }
        let vorne = ziele.iter().map(|z| z.1.x).fold(f32::MAX, f32::min); let l = self.laenge; self.gegner.retain(|g| g.leben > 0.0 && (g.pos.x > vorne - 26.0 || g.verh == Verhalten::Boss) && g.pos.x < l + 24.0 && !(g.verh == Verhalten::Flucht && g.pos.x > l - 4.0));
    }
    fn gefahr(&mut self, art: GefahrArt, pos: V2, z: f32, tempo: V2, radius: f32, warte: f32, schaden: f32) { let id = self.nr(); self.gefahren.push(Gefahr { id, art, pos, z, alt: (pos, z), tempo, vz: 0.0, radius, warte, schaden, getroffen: vec![] }) }
    fn vorfall(&mut self, a: Vorfall, vorn: f32) {
        let b = self.breite; let n = self.spieler.len() as f32;
        match a {
            Vorfall::Verkehr => { let mut da = 0; for k in 0..4 { let x = vorn + 4.0 + k as f32 * 5.0; let s = Gelaende::spalte(x); if (0..REIHEN as i32).any(|r| self.gelaende.zelle(s, r).abs() > 0.1) { continue } let von = if k % 2 == 0 { -1.0 } else { 1.0 }; self.gefahr(GefahrArt::Auto, v(x, von * (b + 9.0)), 0.0, v(0.0, -von * 22.0), 1.7, 1.1 + k as f32 * 0.45, 20.0); da += 1 } if da == 0 { return self.vorfall(Vorfall::Raser, vorn) } self.e(Ereignis::Meldung("Achtung, Verkehr!".into())) }
            Vorfall::Kugeln => { for k in 0..4 { let y = self.rng.r(-b + 1.5, b - 1.5); self.gefahr(GefahrArt::Kugel, v(vorn + 26.0 + k as f32 * 3.0, y), 6.0, v(-12.0, 0.0), 1.5, 0.6 * k as f32, 22.0) } let m = if self.im_tempel() { "Rollende Sushi!" } else { "Steinschlag!" }; self.e(Ereignis::Meldung(m.into())) }
            Vorfall::Regen => { for k in 0..10 { let p = v(vorn + self.rng.r(-3.0, 16.0), self.rng.r(-b + 1.0, b - 1.0)); let h = self.gelaende.hoehe(p); if h < -1.0 { continue } self.gefahr(GefahrArt::Nudel, p, h + 26.0, v(0.0, 0.0), 2.4, 0.5 + k as f32 * 0.35, 18.0) } self.e(Ereignis::Meldung("Es regnet Dampfnudeln!".into())) }
            Vorfall::Hinterhalt => { for k in 0..8 + self.runde / 3 + n as u32 * 2 { let p = v(vorn + 2.0, 0.0) + v(9.0, 0.0).dreh(k as f32 * 0.7); let art = if k % 4 == 0 && self.runde > 1 { GegnerId::Coach } else { GegnerId::Schnorrer }; self.setze(art, v(p.x, p.y.clamp(-b, b))) } self.e(Ereignis::Meldung("Hinterhalt!".into())) }
            Vorfall::Goldjunge => { if let Some(p) = self.platz(vorn + 6.0, vorn + 14.0) { self.setze(GegnerId::Goldjunge, p); self.e(Ereignis::Meldung("Goldener Schnorrer! Hinterher!".into())) } }
            Vorfall::Raser => { for k in 0..3 + self.runde / 5 { let y = self.rng.r(-b + 1.0, b - 1.0); self.setze(GegnerId::Roller, v(vorn + 20.0 + k as f32 * 3.0, y)) } self.e(Ereignis::Meldung("E-Scooter-Gang!".into())) }
            Vorfall::Wagen => { if let Some(p) = self.platz(vorn + 6.0, vorn + 16.0) { self.kiste(p, KistenArt::Wagen); self.e(Ereignis::Meldung("Ein Buffetwagen! Knackt ihn!".into())) } }
        }
    }
    fn gefahr_schritt(&mut self) {
        let mut ge = std::mem::take(&mut self.gefahren); let vorn = self.spieler.iter().map(|p| p.pos.x).fold(0.0, f32::max); let b = self.breite;
        ge.retain_mut(|g| {
            if g.warte > 0.0 { g.warte -= DT; return true } g.pos += g.tempo * DT;
            match g.art {
                GefahrArt::Nudel => { g.vz -= 34.0 * DT; g.z += g.vz * DT; if g.z <= self.gelaende.hoehe(g.pos).max(-3.0) { let h = self.gelaende.hoehe(g.pos).max(0.0); self.explosion(g.pos, h, g.radius, 40.0, g.schaden); if self.rng.f() < 0.5 { let w = Beute::Essen(self.essen_wahl()); self.fund(g.pos, w) } return false } return true }
                GefahrArt::Kugel => { let h = self.gelaende.hoehe(g.pos); if g.z > h + 0.05 { g.vz -= 32.0 * DT; g.z = (g.z + g.vz * DT).max(if h < -1.0 { -20.0 } else { h }); } else { g.z = h; g.vz = 0.0 } if g.z < -8.0 || g.pos.x < vorn - 24.0 { return false } }
                GefahrArt::Auto => if g.pos.y.abs() > b + 14.0 { return false },
            }
            let r = g.tempo.norm();
            for i in 0..self.spieler.len() { let p = &self.spieler[i]; if p.pos.dist(g.pos) < g.radius + 0.3 && p.z < g.z + g.radius * 1.2 && p.z > g.z - 1.5 && p.schutz <= 0.0 && p.rolle <= 0.0 && !p.am_boden { self.verletze(i, g.schaden); let p = &mut self.spieler[i]; p.tempo = r * 16.0; p.vz = 9.0; p.steht = false } }
            for k in 0..self.gegner.len() { let q = &self.gegner[k]; if q.pos.dist(g.pos) < g.radius + q.radius && (q.z - g.z).abs() < 2.0 && !g.getroffen.contains(&q.id) { g.getroffen.push(q.id); let s = 60.0 + 8.0 * self.runde as f32; self.schade(k, s, None, r * 20.0) } }
            for k in 0..self.kisten.len() { if self.kisten[k].pos.dist(g.pos) < g.radius + 0.6 { self.triff_kiste(k, 99.0) } }
            true
        });
        ge.append(&mut self.gefahren); self.gefahren = ge;
    }
    fn regie(&mut self) {
        let d = self.d.clone(); let r = &d.regeln; let n = self.spieler.len() as f32;
        if self.spieler.iter().all(|p| p.am_boden) {
            if self.phase == Phase::Wettkampf { self.e(Ereignis::Meldung("Wette verloren: 3 Etappen Muskelkater".into())); for p in &mut self.spieler { p.am_boden = false; p.leben = p.max_leben(&d) * 0.6 } self.handicap = 3; self.runde += 1; self.start_runde(); return }
            if self.leben_extra > 0 { self.leben_extra -= 1; for i in 0..self.spieler.len() { let p = &mut self.spieler[i]; p.am_boden = false; p.leben = p.max_leben(&d) * 0.6; p.schutz = 2.5; let (pos, z) = (p.pos, p.z); self.e(Ereignis::Aufgestanden { wer: i }); self.explosion(pos, z, 8.0, 15.0, 0.0) } self.e(Ereignis::Meldung("Zweite Portion Leben!".into())); return }
            self.phase = Phase::Ende { gewonnen: false }; return
        }
        if self.phase == Phase::Wettkampf { if self.gegner.iter().all(|g| !g.art.boss()) { self.warten += DT; if self.warten > 2.5 { for p in &mut self.spieler { p.geld += 25 } self.e(Ereignis::Meldung("Wette gewonnen!".into())); self.gegner.clear(); self.gefahren.clear(); self.phase = Phase::Karten; self.zeit = 0.0; self.nach_wette = true; for i in 0..self.spieler.len() { self.spieler[i].am_boden = false; self.karten(i) } } } return }
        let mensch = self.spieler.iter().any(|p| !p.bot && !p.am_boden); let vorn = self.spieler.iter().filter(|p| !p.am_boden && (!p.bot || !mensch)).map(|p| p.pos.x).fold(0.0, f32::max);
        let menge = (r.gegner_start + r.gegner_pro_runde * (self.runde - 1) as f32) * (1.0 + r.mitspieler_menge * (n - 1.0)) * (1.0 + r.stufe_menge * self.stufe as f32);
        while let Some(k) = self.vorfaelle.iter().position(|x| x.0 < vorn) { let (_, a) = self.vorfaelle.swap_remove(k); self.vorfall(a, vorn) }
        let wellen = 7.0;
        if vorn > self.vorrueck { self.vorrueck += self.laenge / wellen; self.welle(menge / wellen * 1.8, vorn + 17.0) }
        self.troepfeln -= DT; if self.troepfeln <= 0.0 && self.gegner.len() < 70 && !(self.boss_da && self.tor_offen()) { self.troepfeln = if self.boss_da { 6.0 } else { 2.4 }; let x = if self.rng.f() < 0.75 { vorn + 17.0 } else { vorn - 16.0 }; self.welle((menge * 0.055 * (1.0 + (self.zeit / 60.0).min(1.5))).max(1.0), x) }
        // Damit niemand vor dem Tor verhungert: Ist nichts Essbares mehr da, kommt der Lieferdienst
        if vorn > self.laenge - 24.0 && !self.tor_offen() && !self.funde.iter().any(|f| matches!(f.was, Beute::Essen(_)) && f.pos.x > vorn - 12.0) {
            self.liefer += DT; if self.liefer > 2.5 { self.liefer = 0.0; let z = v((vorn + 4.0).min(self.laenge - 4.0), 0.0); for k in 0..3 + self.spieler.len() { let w = Beute::Essen(self.essen_wahl()); self.fund(z + v(2.2, 0.0).dreh(k as f32 * 1.1), w) } self.e(Ereignis::Meldung("Der Lieferdienst war da!".into())) }
        }
        if self.runde == d.runden() && !self.boss_da && vorn > self.laenge - 30.0 { self.boss_da = true; let l = self.laenge; self.setze(GegnerId::Chefkoch, v(l - 6.0, 0.0)); self.e(Ereignis::Meldung("Der Küchenchef!".into())); let w = self.rng.n(self.spieler.len()); self.sag(w, Lage::Boss, true) }
        // Mitlaeufer halten niemanden auf
        let da = self.spieler.iter().filter(|p| !p.am_boden && (!p.bot || !mensch)).all(|p| p.pos.x > self.laenge - 6.0);
        if da && self.tor_offen() { self.warten += DT; if self.warten > 0.4 { self.geschafft() } } else { self.warten = 0.0 }
    }

    fn rasten(&mut self, o: Ort, ein: &[Eingabe]) {
        let d = self.d.clone();
        if o == Ort::Supermarkt { for i in 0..self.spieler.len() {
            let e = ein.get(i).copied().unwrap_or_default(); let pos = self.spieler[i].pos;
            if let Some((mut wahl, text)) = self.spieler[i].gespraech.take() {
                if e.links { wahl = (wahl + 3) % 4 } if e.rechts { wahl = (wahl + 1) % 4 } if !e.ok { self.spieler[i].gespraech = Some((wahl, text)); continue }
                let ton = TOENE[wahl]; self.sag(i, ton.lage(), true);
                let w = self.rng.f(); let f = match ton { Ton::Nett => 0.9, Ton::Frech => if w < 0.5 { 0.78 } else { 1.15 }, Ton::Dumm => if w < 0.3 { 0.7 } else { 1.0 }, Ton::Drohend => if w < 0.35 { 0.55 } else { 1.35 } };
                if f != 1.0 { let t = if f < 1.0 { &self.s.kassierer_gut } else { &self.s.kassierer_schlecht }; let text = t[self.rng.n(t.len())].clone(); self.e(Ereignis::Kasse { pos: KASSE + v(0.0, -2.0), text }) }
                self.rabatt = f; let wagen = std::mem::take(&mut self.spieler[i].wagen); let mut weg = 0;
                for w in wagen {
                    let Some(st) = self.staende.iter().find(|s| s.ware == w) else { continue }; let preis = (st.preis as f32 * f).round() as u32; let p = &mut self.spieler[i]; if p.geld < preis { weg += 1; continue } p.geld -= preis;
                    match w { Ware::Upgrade(u) => { let alt = p.max_leben(&d); p.upgrades.push(u); p.rechne(&d); p.leben += (p.max_leben(&d) - alt).max(0.0) } Ware::Trank(t) => p.tasche = Some(t), Ware::Supplement(k) => self.supplement(i, k), Ware::Proviant => self.vorrat += 300.0 }
                    self.ereignisse.push(Ereignis::Gekauft { wer: i });
                }
                if weg > 0 { self.e(Ereignis::Nein { wer: i }) } continue
            }
            if !e.ok { continue }
            if pos.dist(KASSE) < 2.6 { if self.spieler[i].wagen.is_empty() { self.e(Ereignis::Nein { wer: i }) } else { let text = self.s.kassierer[self.rng.n(self.s.kassierer.len())].clone(); self.e(Ereignis::Kasse { pos: KASSE + v(0.0, -2.0), text: text.clone() }); self.spieler[i].gespraech = Some((1, text)) } continue }
            if pos.dist(WC) < 2.4 { if self.spieler[i].voll > 0.0 || self.spieler[i].trip > 0.0 { self.spieler[i].voll = 0.0; self.spieler[i].trip = 0.0; self.e(Ereignis::Getrunken { wer: i, was: Trank::Wasser }) } continue }
            if let Some(s) = self.stand_bei(pos).map(|k| self.staende[k].clone()) {
                let passt = match s.ware { Ware::Upgrade(u) => d.upgrades[u].nur.is_none_or(|n| n == self.spieler[i].art), _ => true };
                let w = &mut self.spieler[i].wagen; if let Some(k) = w.iter().position(|x| *x == s.ware) { w.remove(k); self.e(Ereignis::Nein { wer: i }) } else if passt { if matches!(s.ware, Ware::Trank(_)) { w.retain(|x| !matches!(x, Ware::Trank(_))) } w.push(s.ware); self.e(Ereignis::Aufgehoben { wer: i }) } else { self.e(Ereignis::Nein { wer: i }) }
            }
        } }
        // Alle am Ausgang oder alle auf dem Wettfeld
        let l = self.laenge; let mensch = self.spieler.iter().any(|p| !p.bot); let raus = self.spieler.iter().filter(|p| !p.bot || !mensch).all(|p| p.pos.x > l - 4.0 && (o == Ort::Supermarkt || p.pos.y > -2.0)); let wette = o == Ort::Wette && self.spieler.iter().filter(|p| !p.bot || !mensch).all(|p| p.pos.dist(WETTE) < 3.2);
        if raus || wette { self.warten += DT; if self.warten > 0.8 { if wette { self.wettkampf() } else { self.runde += 1; self.start_runde() } } } else { self.warten = 0.0 }
    }
    pub fn stand_bei(&self, pos: V2) -> Option<usize> { self.staende.iter().enumerate().map(|(i, s)| (i, s.pos.dist(pos))).filter(|x| x.1 < 1.9).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0) }
}
pub const KASSE: V2 = v(28.0, 1.5);
pub const WC: V2 = v(31.5, -6.4);
pub const WETTE: V2 = v(15.0, -2.0);
pub const ETAGEN: [&str; 20] = ["Garderobe", "Vorspeisen", "Salat, leider", "Suppenküche", "Teigtaschen", "Sushi-Band", "Nudelbar", "Dämpferei", "Grillstation", "Alles frittiert", "Fettige Ente", "Mongolenplatte", "Scharfe Ecke", "Meeresfrüchte", "Schokobrunnen", "Eistheke", "Kalte Küche", "Spülküche", "Chefbüro", "Alles auf einmal"];
// Einstiege fuer Probelaeufe
impl Spiel { pub fn probe_rast(&mut self, o: Ort) { self.rast(o) } pub fn probe_boss(&mut self) { self.wettkampf() } pub fn probe_vorfall(&mut self, a: Vorfall) { let x = self.spieler[0].pos.x; self.vorfall(a, x) } pub fn probe_karten(&mut self) { self.geschafft() } }
