//! Tempelterror: alle Spielregeln ohne Grafik. Laeuft mit festen 60 Schritten je Sekunde.
//! Die Grafik liest nur den Zustand und schickt Eingaben. So koennen Bots, Tests und spaeter
//! das Netzwerk dieselben Regeln benutzen.
pub mod bot;
pub mod daten;
pub mod gelaende;
pub mod spiel;
pub use daten::*;
pub use gelaende::*;
pub use spiel::*;
