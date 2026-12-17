//! Einfacher Mitspieler: fuer leere Plaetze und fuer die Balance-Laeufe.
use crate::{daten::*, spiel::*};

pub fn denke(s: &Spiel, i: usize) -> Eingabe {
    let p = &s.spieler[i]; let mut e = Eingabe::default(); let takt = (s.zeit * 60.0) as u32;
    match &s.phase {
        Phase::Ende { .. } => {}
        Phase::Karten => { e.ok = s.zeit.fract() < 0.02 && takt > 20 || takt % 45 == 10 + i as u32 }
        Phase::Rast(Ort::Wette) => { // folgt den Menschen, allein geht er weiter
            let mensch = s.spieler.iter().find(|q| !q.bot); let ziel = mensch.map(|m| m.pos).unwrap_or(v(s.laenge, 0.0)); if ziel.dist(p.pos) > 1.2 { e.richtung = (ziel - p.pos).norm() } }
        Phase::Rast(Ort::Supermarkt) => {
            if p.gespraech.is_some() { e.ok = takt % 50 == 0; return e }
            let mensch = s.spieler.iter().any(|q| !q.bot); let wunsch = s.staende.iter().filter(|w| matches!(w.ware, Ware::Upgrade(u) if s.d.upgrades[u].nur.is_none_or(|n| n == p.art))).filter(|w| w.preis <= p.geld).nth(i % 3);
            let ziel = if let (Some(w), true) = (wunsch, p.wagen.is_empty() && s.zeit < 25.0) { w.pos } else if !p.wagen.is_empty() { KASSE } else if mensch { let m = s.spieler.iter().find(|q| !q.bot).unwrap().pos; if m.x > s.laenge - 5.0 { v(s.laenge, 0.0) } else { v(s.laenge - 3.0, -4.0 + i as f32 * 2.0) } } else { v(s.laenge + 1.0, 0.0) };
            if p.pos.dist(ziel) > 0.9 { e.richtung = ausweichen(s, p.pos, (ziel - p.pos).norm()) } else { e.ok = takt % 30 == 0 }
        }
        _ => {
            let nah = s.gegner.iter().map(|g| (g, g.pos.dist(p.pos) - g.radius)).min_by(|a, b| a.1.total_cmp(&b.1));
            let mut r = v(0.0, 0.0); let fern = p.waffe(&s.d).art == WaffenArt::Wurf; let mensch = s.spieler.iter().find(|q| !q.bot && !q.am_boden);
            if let Some(q) = s.spieler.iter().enumerate().filter(|(k, q)| *k != i && q.am_boden).map(|x| x.1).min_by(|a, b| a.pos.dist(p.pos).total_cmp(&b.pos.dist(p.pos))) { r = (q.pos - p.pos).norm() * 1.3; if q.pos.dist(p.pos) < 1.8 { r = v(0.0, 0.0) } }
            else {
                let essen = s.funde.iter().filter(|f| matches!(f.was, Beute::Essen(_)) && p.satt(&s.d) < 0.9 || matches!(f.was, Beute::Supplement(_)) || matches!(f.was, Beute::Trank(_)) && p.tasche.is_none()).filter(|f| f.pos.x > p.pos.x - if s.tor_offen() { 2.0 } else if s.zeit > 60.0 { 300.0 } else { 14.0 }).map(|f| (f.pos, f.pos.dist(p.pos) + match f.was { Beute::Essen(k) => if s.d.essen[k].art as usize == [1, 0, 2, 0][p.art] { 0.0 } else { 4.0 }, _ => 0.0 })).filter(|f| f.1 < if s.zeit > 60.0 && !s.tor_offen() { 400.0 } else { 15.0 }).min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((z, _)) = essen { r = (z - p.pos).norm() } else { let vor = mensch.map(|m| m.pos.x + 2.0).unwrap_or(f32::MAX); let eng = s.gegner.iter().filter(|g| g.pos.dist(p.pos) < 9.0).count(); if s.phase == Phase::Wettkampf { if let Some((g, l)) = nah { let z = (g.pos - p.pos).norm(); let soll = if fern { 6.0 } else { 1.2 }; r = if l > soll { z } else { v(-z.y, z.x) * 0.7 } } } else { r.x = if p.pos.x > vor { -0.3 } else if eng > 7 { 0.15 } else { 1.0 }; r.y = if p.pos.y.abs() > 4.0 { -p.pos.y * 0.04 } else { 0.0 } } }
            }
            for g in &s.gegner { let ab = p.pos - g.pos; let l = ab.len() - g.radius; let sorge = if fern { 4.2 } else { 1.6 } + if g.lage == 1 || g.radius > 1.5 { 2.0 } else { 0.0 }; if l < sorge { r += ab.norm() * ((sorge - l) / sorge * 1.5) } }
            for g in &s.geschosse { if g.von.is_none() { let ab = p.pos - g.pos; if ab.len() < 2.5 { let q = v(-g.tempo.y, g.tempo.x).norm(); let vz = if q.x * ab.x + q.y * ab.y > 0.0 { 1.0 } else { -1.0 }; r += q * vz } } }
            e.richtung = ausweichen(s, p.pos, r.norm());
            e.sprint = p.ausdauer > p.max_ausdauer() * if p.sprintet { 0.25 } else { 0.7 } && (nah.is_some_and(|n| n.1 < 2.0) || s.tor_offen());
            e.kraft = match s.d.charaktere[p.art].faehigkeit { Faehigkeit::Pausenbrot => s.spieler.iter().any(|q| q.leben < q.max_leben(&s.d) * 0.5), Faehigkeit::Rolle => nah.is_some_and(|n| n.1 < 1.0) && sicher(s, p.pos, e.richtung, 8.0), _ => s.gegner.iter().filter(|g| g.pos.dist(p.pos) < 4.5).count() >= 3 };
            e.trinken = p.tasche.is_some_and(|t| if t == Trank::Xanni { p.trip > 2.0 } else { p.trank.is_none() && s.gegner.len() > 5 && (t != Trank::Stoner || p.trip < 1.5) });
            // Nah dran lieber die Nahwaffe
            let soll = if nah.is_some_and(|n| n.1 < 2.0) && s.gegner.iter().filter(|g| g.pos.dist(p.pos) < 4.0).count() > 2 { 1 } else { 0 }; e.waffe = p.waffe != soll && takt % 60 == i as u32 * 7;
            if e.richtung.x < 0.2 && p.steht && !sicher(s, p.pos, e.richtung, 2.0) { e.richtung = v(1.0, e.richtung.y * 0.3) }
            springe(s, p, &mut e);
        }
    }
    e
}
fn ausweichen(s: &Spiel, pos: V2, r: V2) -> V2 {
    for h in &s.deko { if h.radius > 0.0 { let ab = h.pos - pos; if ab.len() < h.radius + 1.4 && ab.x * r.x + ab.y * r.y > 0.0 { let q = v(-ab.y, ab.x).norm(); let vz = if q.x * r.x + q.y * r.y >= 0.0 { 1.0 } else { -1.0 }; return (r * 0.3 + q * vz).norm() } } }
    r
}
/// Kommt in der Richtung auf dieser Laenge nirgends ein Abgrund?
fn sicher(s: &Spiel, pos: V2, r: V2, weit: f32) -> bool { r.len() > 0.1 && (1..=(weit as i32)).all(|k| s.gelaende.hoehe(pos + r.norm() * k as f32) > -1.0) }
/// Springt ueber Gruben und auf Stufen, wartet vor bewegten Plattformen auf den richtigen Moment
fn springe(s: &Spiel, p: &Spieler, e: &mut Eingabe) {
    if e.richtung.len() < 0.1 { return } let r = e.richtung.norm(); let g = Ueber(s); let unten = g.hoehe(p.pos); e.halten = true;
    if p.steht {
        let vor = g.hoehe(p.pos + r * 0.9); let vor2 = g.hoehe(p.pos + r * 1.6);
        if vor > p.z + 0.4 || vor2 > p.z + 0.4 { e.ok = true }
        else if vor < -1.0 || vor2 < -1.0 {
            // Ziel hinter dem Abgrund suchen, sonst geradeaus weiter
            let mut best = None; for w in [0.0f32, 0.3, -0.3, 0.6, -0.6, 0.9, -0.9] { for k in 2..12 { let q = p.pos + v(1.0, 0.0).dreh(w) * k as f32; let h = g.hoehe(q); if q.y.abs() < s.breite && h > -1.0 && h < p.z + 3.0 && g.hoehe(q + v(0.8, 0.0)) > -1.0 && k >= 3 { if best.is_none_or(|b: (f32, V2)| (k as f32) < b.0) { best = Some((k as f32 + w.abs(), q)) } break } } }
            let platte = s.plattformen.iter().filter(|q| q.pos.x > p.pos.x + 1.5 && q.pos.x - p.pos.x < 9.0).min_by(|a, b| a.pos.x.total_cmp(&b.pos.x));
            if r.x < -0.3 { if vor < -1.0 { e.ok = true } }
            else if let (Some(q), true) = (platte, best.is_none_or(|b| b.0 > 7.0)) { let z = q.pos - p.pos; if z.y.abs() < 2.5 { e.richtung = z.norm(); e.ok = vor < -1.0 } else { e.richtung = v(0.0, z.y).norm() * 0.6; } }
            else if let Some((_, q)) = best { e.richtung = (q - p.pos).norm(); e.sprint = true; e.ok = vor < -1.0 }
            else { e.ok = vor < -1.0 }
        }
    } else {
        // In der Luft: Plattform oder Land ansteuern, zweiter Sprung, wenn es sonst nicht reicht
        if unten < -1.0 { if let Some(q) = s.plattformen.iter().filter(|q| (q.pos.x - p.pos.x).abs() < 6.0 && q.pos.x > p.pos.x - 0.4).min_by(|a, b| a.pos.dist(p.pos).total_cmp(&b.pos.dist(p.pos))) { let z = q.pos - p.pos; e.richtung = if z.len() > 0.6 { z.norm() } else { v(0.0, 0.0) } } else if e.richtung.x < 0.2 { e.richtung = v(1.0, 0.0) } }
        let bald = g.hoehe(p.pos + r * 1.2); if p.faellt() < -3.0 && (unten < -1.0 && p.z < 1.0 || bald > p.z - 0.2) { let drauf = s.plattformen.iter().any(|q| q.drauf(p.pos) && q.z <= p.z); if !drauf { e.ok = true } }
    }
}
/// Gelaende samt bewegter Plattformen
struct Ueber<'a>(&'a Spiel);
impl Ueber<'_> { fn hoehe(&self, p: V2) -> f32 { self.0.plattformen.iter().filter(|q| q.drauf(p)).map(|q| q.z).fold(self.0.gelaende.hoehe(p), f32::max) } }
