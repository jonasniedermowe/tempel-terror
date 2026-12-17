//! Bots spielen viele Durchgaenge ohne Grafik: `balance [Anzahl]`
use regeln::*; use std::sync::Arc;
fn main() {
    let n: u64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(20);
    let (d, s) = (Arc::new(Daten::laden(std::fs::read_to_string("daten/spiel.ron").ok().as_deref()).0), Arc::new(Sprueche::laden()));
    println!("{:28} {:>5} {:>7} {:>8} {:>9} {:>8}", "Team", "Stufe", "Siege", "Runde", "s/Etappe", "max.Geg");
    for (name, team) in [("Sumo", vec![0]), ("Oma", vec![1]), ("DJ", vec![2]), ("Krabbe", vec![3]), ("Sumo+Oma", vec![0, 1]), ("Alle vier", vec![0, 1, 2, 3])] {
        for stufe in [0, 3] {
            let t: Vec<_> = (0..n).map(|k| { let (d, s, team) = (d.clone(), s.clone(), team.clone()); std::thread::spawn(move || {
                let t: Vec<_> = team.iter().map(|&a| (a, true)).collect(); let mut g = Spiel::neu(d, s, &t, stufe, 77 + k * 13, 1); let mut mg = 0; 
                while !matches!(g.phase, Phase::Ende { .. }) && g.zeit < 400.0 { let e: Vec<_> = (0..g.spieler.len()).map(|i| bot::denke(&g, i)).collect(); g.schritt(&e); mg = mg.max(g.gegner.len()); }
                (matches!(g.phase, Phase::Ende { gewonnen: true }), g.runde, g.gesamtzeit, mg, matches!(g.phase, Phase::Ende { .. }), format!("{:?} kcal {:.0}/{:.0} laenge {} gegner {:?} spieler {:?} essen {:?} deko {:?}", g.phase, g.kcal, g.kcal_ziel, g.laenge, g.gegner.iter().take(3).map(|x| (x.art, x.pos, x.z)).collect::<Vec<_>>(), g.spieler.iter().map(|p| (p.pos, p.z, p.am_boden, p.satt(&g.d), p.tasche)).collect::<Vec<_>>(), g.funde.iter().take(5).map(|f| (f.was, f.pos)).collect::<Vec<_>>(), g.deko.iter().filter(|h| h.radius > 0.0 && g.spieler.iter().any(|p| p.pos.dist(h.pos) < 5.0)).map(|h| (h.pos, h.radius)).collect::<Vec<_>>())) }) }).map(|h| h.join().unwrap()).collect();
            let m = n as f32; println!("{:28} {:>5} {:>6.0}% {:>8.1} {:>9.0} {:>8}", name, stufe, t.iter().filter(|x| x.0).count() as f32 / m * 100.0, t.iter().map(|x| x.1 as f32).sum::<f32>() / m, t.iter().map(|x| x.2 / x.1 as f32).sum::<f32>() / m, t.iter().map(|x| x.3).max().unwrap());
            for x in t.iter().filter(|x| !x.4) { println!("   HAENGT in Runde {} Phase {}", x.1, x.5) }
        }
    }
}
