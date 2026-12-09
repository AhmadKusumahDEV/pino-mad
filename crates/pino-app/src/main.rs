// Build release Windows tidak membuka jendela console tambahan.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use pino_core::{note_name, NoteId};

fn main() {
    let range = NoteId::new(60)
        .zip(NoteId::new(83))
        .map(|(low, high)| format!("{}–{}", note_name(low), note_name(high)))
        .unwrap_or_default();
    println!("Pino v{} — rentang MVP {range}", env!("CARGO_PKG_VERSION"));
}
