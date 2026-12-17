//! Speicherstand und Protokoll im Benutzerordner.
use std::{fs, io::Write, path::PathBuf, sync::Mutex};
pub fn ordner() -> PathBuf {
    let h = |k: &str| std::env::var(k).map(PathBuf::from).unwrap_or_else(|_| ".".into());
    let p = if cfg!(windows) { h("APPDATA").join("Tempelterror") } else if cfg!(target_os = "macos") { h("HOME").join("Library/Application Support/Tempelterror") } else { h("HOME").join(".local/share/tempelterror") };
    let _ = fs::create_dir_all(&p); p
}
static DATEI: Mutex<Option<fs::File>> = Mutex::new(None);
pub fn start() {
    let p = ordner().join("protokoll.txt"); let _ = fs::rename(&p, ordner().join("protokoll-davor.txt"));
    *DATEI.lock().unwrap() = fs::File::create(p).ok();
    let alt = std::panic::take_hook(); std::panic::set_hook(Box::new(move |i| { log(&format!("ABSTURZ {i}\n{}", std::backtrace::Backtrace::force_capture())); alt(i) }));
    log(&format!("Tempelterror {} auf {} {}", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH));
}
pub fn log(t: &str) { println!("[TT] {t}"); if let Ok(mut d) = DATEI.lock() { if let Some(f) = d.as_mut() { let _ = writeln!(f, "{t}"); let _ = f.flush(); } } }
#[derive(Clone, Copy, Default)] pub struct Stand { pub stufe: u32, pub km: u32, pub runde: u32, pub laeufe: u32 }
pub fn laden() -> Stand { let mut s = Stand::default(); if let Ok(t) = fs::read_to_string(ordner().join("stand.txt")) { for z in t.lines() { if let Some((k, w)) = z.split_once('=') { let w = w.trim().parse().unwrap_or(0); match k.trim() { "stufe" => s.stufe = w, "km" => s.km = w, "runde" => s.runde = w, "laeufe" => s.laeufe = w, _ => {} } } } } s }
pub fn sichern(s: Stand) { let _ = fs::write(ordner().join("stand.txt"), format!("stufe={}\nkm={}\nrunde={}\nlaeufe={}\n", s.stufe, s.km, s.runde, s.laeufe)); }
