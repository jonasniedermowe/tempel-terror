//! Spielwerte aus den Dateien in `daten/`.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Wert { Tempo, Schaden, Angriff, Reichweite, Leben, Ruestung, Magen, Verdauung, Kcal, Krit, Raub, Sog, Anzahl, Ausdauer, Sprung }
pub const WERTE: usize = 15;
pub type Werte = Vec<(Wert, f32)>;

impl Wert {
    /// Bei allen Werten ist mehr besser
    pub fn gut(self) -> bool { true }
    pub fn text(self, v: f32) -> String {
        let (n, prozent) = match self {
            Wert::Tempo => ("Tempo", true), Wert::Schaden => ("Schaden", true), Wert::Angriff => ("Angriffstempo", true),
            Wert::Reichweite => ("Reichweite", true), Wert::Leben => ("Leben", false), Wert::Ruestung => ("Rüstung", false),
            Wert::Magen => ("Magengröße", true), Wert::Verdauung => ("Verdauung", true), Wert::Kcal => ("Kalorien", true),
            Wert::Krit => ("Krit-Chance", true), Wert::Raub => ("Lebensraub", true), Wert::Sog => ("Sammelradius", true),
            Wert::Anzahl => ("Geschoss", false), Wert::Ausdauer => ("Ausdauer", true), Wert::Sprung => ("Sprunghöhe", true),
        };
        format!("{}{}{} {}", if v < 0.0 { "−" } else { "+" }, v.abs(), if prozent { " %" } else { "" }, n)
    }
}
pub fn werte_text(w: &Werte) -> String { w.iter().map(|(a, b)| a.text(*b)).collect::<Vec<_>>().join("\n") }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)] pub enum WaffenArt { Schlag, Wurf }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)] pub enum Faehigkeit { Wirbel, Rolle, Glitsch, Pausenbrot }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GegnerId { Schnorrer, Flyer, Coach, Grill, Roller, Tuersteher, Influencer, Goldjunge, Trainer, Grillkoenig, Chefkoch }
impl GegnerId { pub fn boss(self) -> bool { matches!(self, Self::Trainer | Self::Grillkoenig | Self::Chefkoch) } }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)] pub enum WaffenModell { Pistolen, Katanas, Gyoza, Nudelholz, Platten, Peitsche, Harpune, Anker }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)] pub enum Verhalten { Lauf, Sturm, Wurf, Platzer, Raser, Flucht, Boss }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)] pub enum Trank { Kaffee, Energy, Bier, Ashwagandha, Stoner, Wasser, Xanni }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)] pub enum EssenModell { Reisball, Rolle, Bao, Schale, Sushi, Ente, Schoko, Ei, Spiess, Steak, Tempura }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)] pub enum Naehr { Protein, Fett, Kohlenhydrate }
impl Naehr { pub fn name(self) -> &'static str { ["Protein", "Fett", "Kohlenhydrate"][self as usize] } }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)] pub enum Mangel { VitaminD, Krampf, Skorbut }
impl Mangel { pub fn name(self) -> &'static str { ["Zu wenig Sonne", "Krampf", "Skorbut"][self as usize] } }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Lage { Start, Satt, Verletzt, Trinken, Umgefallen, Aufgestanden, Ziel, Boss, Frech, Nett, Dumm, Drohend, Fall, Knall, Trip, Muede, Muskel, Dick, Flitzer, Waffe }

#[derive(Clone, Debug, Deserialize)]
pub struct Waffe { pub name: String, pub modell: WaffenModell, pub art: WaffenArt, pub schaden: f32, pub takt: f32, pub reichweite: f32, pub anzahl: u32, pub durchschlag: u32, pub flug: f32 }
#[derive(Clone, Debug, Deserialize)]
pub struct Charakter { pub name: String, pub titel: String, pub leben: f32, pub tempo: f32, pub magen: f32, pub waffen: Vec<Waffe>, pub faehigkeit: Faehigkeit, pub faehigkeit_name: String, pub abkling: f32, pub farbe: (f32, f32, f32) }
#[derive(Clone, Debug, Deserialize)]
pub struct GegnerArt { pub id: GegnerId, pub name: String, pub leben: f32, pub tempo: f32, pub schaden: f32, pub radius: f32, pub kosten: f32, pub ab: u32, pub verhalten: Verhalten }
#[derive(Clone, Debug, Deserialize)]
pub struct Essen { pub name: String, pub kcal: f32, pub ab: u32, pub bis: u32, pub modell: EssenModell, pub art: Naehr }
#[derive(Clone, Debug, Deserialize)] pub struct Koerperform { pub name: String, pub werte: Werte }
#[derive(Clone, Debug, Deserialize)] pub struct Supplement { pub name: String, pub preis: u32, pub werte: Werte, #[serde(default)] pub heilt: Option<Mangel>, pub farbe: (f32, f32, f32) }
#[derive(Clone, Debug, Deserialize)] pub struct MangelArt { pub id: Mangel, pub name: String, pub grund: String, pub werte: Werte }
#[derive(Clone, Debug, Deserialize)]
pub struct Getraenk { pub id: Trank, pub name: String, pub dauer: f32, pub preis: u32, pub werte: Werte, pub farbe: (f32, f32, f32) }
#[derive(Clone, Debug, Deserialize)]
pub struct Upgrade { pub name: String, pub preis: u32, pub werte: Werte, #[serde(default)] pub nur: Option<usize>, #[serde(default)] pub synergie: Option<(Trank, Werte)> }
#[derive(Clone, Debug, Deserialize)]
pub struct Regeln {
    pub etappen: u32, pub etagen: u32, pub km: u32, pub laenge: f32, pub laenge_etage: f32, pub breite: f32,
    pub kcal_start: f32, pub kcal_pro_runde: f32, pub kcal_tempel: f32, pub gegner_start: f32, pub gegner_pro_runde: f32,
    pub leben_pro_runde: f32, pub schaden_pro_runde: f32, pub stufe_leben: f32, pub stufe_schaden: f32, pub stufe_menge: f32,
    pub mitspieler_menge: f32, pub mitspieler_kcal: f32, pub beute: f32,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Sprueche { pub charaktere: Vec<HashMap<Lage, Vec<String>>>, #[serde(default)] pub gegner: HashMap<GegnerId, Vec<String>>, pub kassierer: Vec<String>, pub kassierer_gut: Vec<String>, pub kassierer_schlecht: Vec<String> }
#[derive(Clone, Debug, Deserialize)]
pub struct Daten { pub charaktere: Vec<Charakter>, pub gegner: Vec<GegnerArt>, pub essen: Vec<Essen>, pub koerper: Vec<Koerperform>, pub supplemente: Vec<Supplement>, pub maengel: Vec<MangelArt>, pub getraenke: Vec<Getraenk>, pub upgrades: Vec<Upgrade>, pub regeln: Regeln }

impl Daten {
    /// Eingebaute Werte. `extern_text` ersetzt sie, wenn er sich lesen laesst.
    pub fn laden(extern_text: Option<&str>) -> (Self, Option<String>) {
        let eingebaut = || ron::from_str(include_str!("../../daten/spiel.ron")).expect("daten/spiel.ron");
        match extern_text.map(ron::from_str::<Daten>) {
            Some(Ok(d)) => (d, None),
            Some(Err(e)) => (eingebaut(), Some(format!("spiel.ron ist fehlerhaft: {e}"))),
            None => (eingebaut(), None),
        }
    }
    pub fn gegner(&self, id: GegnerId) -> &GegnerArt { self.gegner.iter().find(|g| g.id == id).expect("Gegner fehlt") }
    pub fn trank(&self, id: Trank) -> &Getraenk { self.getraenke.iter().find(|g| g.id == id).expect("Getraenk fehlt") }
    pub fn mangel(&self, id: Mangel) -> &MangelArt { self.maengel.iter().find(|g| g.id == id).expect("Mangel fehlt") }
    pub fn heilt(&self, id: Mangel) -> usize { self.supplemente.iter().position(|s| s.heilt == Some(id)).expect("Heilmittel fehlt") }
    pub fn runden(&self) -> u32 { self.regeln.etappen + self.regeln.etagen }
}
impl Sprueche { pub fn laden() -> Self { ron::from_str(include_str!("../../daten/sprueche.ron")).expect("daten/sprueche.ron") } }
