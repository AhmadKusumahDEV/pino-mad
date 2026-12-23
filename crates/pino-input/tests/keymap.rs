//! Test keymap tombol fisik FR-KEY-003 (P2-003).

use std::collections::HashSet;

use pino_core::natural_14;
use pino_input::{note_for, PhysicalKey, SourceId};

#[test]
fn keymap_maps_14_physical_keys_to_natural_14() {
    let expected = [
        ("Z", "C4", 60u8),
        ("X", "D4", 62),
        ("C", "E4", 64),
        ("V", "F4", 65),
        ("B", "G4", 67),
        ("N", "A4", 69),
        ("M", "B4", 71),
        ("Q", "C5", 72),
        ("W", "D5", 74),
        ("E", "E5", 76),
        ("R", "F5", 77),
        ("T", "G5", 79),
        ("Y", "A5", 81),
        ("U", "B5", 83),
    ];
    let natural = natural_14();

    assert_eq!(PhysicalKey::ALL.len(), 14);
    assert_eq!(natural.len(), expected.len());

    for (index, (key, (key_label, note_label, midi))) in
        PhysicalKey::ALL.iter().zip(expected).enumerate()
    {
        let note = key.note();
        assert_eq!(note.value(), midi, "tombol {key_label} harus MIDI {midi}");
        assert_eq!(note.to_string(), note_label);
        assert_eq!(note, natural[index], "urutan nada harus menaik");
        assert_eq!(note_for(*key), note);
    }
}

#[test]
fn keymap_physical_keys_have_unique_codes_and_sources() {
    let codes: HashSet<u32> = PhysicalKey::ALL.iter().map(|key| key.scan_code()).collect();
    let sources: HashSet<SourceId> = PhysicalKey::ALL.iter().map(|key| key.source()).collect();

    assert_eq!(codes.len(), PhysicalKey::ALL.len());
    assert_eq!(sources.len(), PhysicalKey::ALL.len());
    for key in PhysicalKey::ALL {
        assert_eq!(key.source(), SourceId::keyboard(key.scan_code()));
    }
}

#[test]
fn keymap_uses_layout_independent_usb_hid_usage_ids() {
    assert_eq!(PhysicalKey::Z.scan_code(), 0x1D);
    assert_eq!(PhysicalKey::Q.scan_code(), 0x14);
    assert_eq!(PhysicalKey::M.scan_code(), 0x10);
    assert_eq!(PhysicalKey::U.scan_code(), 0x18);
}
