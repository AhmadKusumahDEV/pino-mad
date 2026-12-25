//! Kontrak kecil antara UI dengan penyimpanan pengaturan dan audio.

use eframe::egui::{self, pos2, Align2, FontId, Painter, Rect};
use pino_core::settings::{DEFAULT_COMPUTER_VELOCITY, DEFAULT_MASTER_DB, DEFAULT_REVERB};
use pino_core::{NoteId, Theme as ThemePreference, VelocityCurve as CoreVelocityCurve};
use pino_input::VelocityCurve as InputVelocityCurve;

use crate::input::AudioMessage;
use crate::keyboard::SIDE_MARGIN;
use crate::status::AudioStatus;
use crate::strings;
use crate::theme::Theme;

/// Status indikator MIDI di footer dan panel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum MidiStatus {
    /// Tidak ada perangkat yang pernah terlihat atau dipilih.
    #[default]
    NoDevice,
    /// Perangkat terhubung dan aktif menerima input.
    Connected(String),
    /// Perangkat yang pernah terhubung atau dipilih sedang tidak tersedia.
    Disconnected,
}

impl MidiStatus {
    /// `true` bila perangkat sedang terhubung.
    pub fn is_connected(&self) -> bool {
        matches!(self, Self::Connected(_))
    }

    /// Nama perangkat saat terhubung.
    pub fn connected_name(&self) -> Option<&str> {
        match self {
            Self::Connected(name) => Some(name),
            _ => None,
        }
    }
}

/// Snapshot MIDI untuk panel: status, daftar port, dan fase sambung ulang.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MidiSnapshot {
    pub status: MidiStatus,
    /// Nama port input MIDI yang terlihat, sesuai urutan dari backend.
    pub ports: Vec<String>,
    /// `true` bila thread MIDI masih menjadwalkan percobaan sambung ulang.
    pub reconnecting: bool,
    /// `true` bila percobaan membuka port gagal (mis. dipakai aplikasi lain).
    pub open_failed: bool,
}

impl MidiSnapshot {
    /// `true` bila tidak ada port yang terlihat.
    pub fn has_devices(&self) -> bool {
        !self.ports.is_empty()
    }
}

/// Snapshot bit 128 nada yang sedang ditekan oleh sumber mana pun.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PressedNotes {
    bits: [u64; 2],
}

impl PressedNotes {
    /// Snapshot kosong.
    pub const EMPTY: Self = Self { bits: [0, 0] };

    /// Membuat snapshot dari dua kata bit (nada 0–63 dan 64–127).
    pub const fn from_bits(bits: [u64; 2]) -> Self {
        Self { bits }
    }

    /// Dua kata bit snapshot.
    pub const fn bits(self) -> [u64; 2] {
        self.bits
    }

    /// `true` bila tidak ada nada yang ditekan.
    pub const fn is_empty(self) -> bool {
        self.bits[0] == 0 && self.bits[1] == 0
    }

    /// `true` bila nada ini sedang ditekan.
    pub fn contains(&self, note: NoteId) -> bool {
        let raw = usize::from(note.value());
        (self.bits[raw / 64] & (1u64 << (raw % 64))) != 0
    }

    /// Menandai nada sebagai ditekan.
    pub fn insert(&mut self, note: NoteId) {
        let raw = usize::from(note.value());
        self.bits[raw / 64] |= 1u64 << (raw % 64);
    }

    /// Menghapus tanda nada.
    pub fn remove(&mut self, note: NoteId) {
        let raw = usize::from(note.value());
        self.bits[raw / 64] &= !(1u64 << (raw % 64));
    }
}

/// Antarmuka kecil antara UI dan host audio.
///
/// `pino-ui` sengaja tidak mengetahui cpal atau implementasi audio; `pino-app`
/// menyediakan implementasi yang meneruskan pesan ke antrean rtrb.
pub trait AudioControl {
    /// Status audio terkini.
    fn status(&self) -> AudioStatus;
    /// Mengirim pesan kecil ke audio.
    fn send(&mut self, message: AudioMessage);
    /// Memulai ulang worker audio setelah gagal.
    fn retry(&mut self);
    /// Menghentikan audio dengan rapi.
    fn stop(&mut self);
    /// Snapshot nada yang sedang ditekan di worker, termasuk MIDI.
    fn pressed_notes(&self) -> PressedNotes {
        PressedNotes::EMPTY
    }
    /// Status indikator MIDI.
    fn midi_status(&self) -> MidiStatus {
        MidiStatus::NoDevice
    }
    /// Snapshot MIDI lengkap untuk panel pengaturan.
    fn midi_snapshot(&self) -> MidiSnapshot {
        MidiSnapshot {
            status: self.midi_status(),
            ..MidiSnapshot::default()
        }
    }
    /// Jumlah NoteOn MIDI yang benar-benar terkirim ke audio siap.
    fn midi_note_count(&self) -> u64 {
        0
    }
    /// Status sustain gabungan dari worker (UI dan pedal MIDI).
    fn sustain_active(&self) -> bool {
        false
    }
    /// `true` bila minimal satu pedal MIDI sedang aktif.
    fn midi_sustain_active(&self) -> bool {
        false
    }
    /// Mengganti kurva velocity untuk pemetaan MIDI di worker.
    fn set_velocity_curve(&mut self, _curve: InputVelocityCurve) {}
    /// Meminta pemindaian ulang perangkat MIDI tanpa memutus sambungan aktif.
    fn request_midi_scan(&mut self) {}
    /// Meminta pemindaian dan sambung ulang paksa sambungan MIDI aktif.
    fn request_midi_reconnect(&mut self) {}
    /// Meminta thread MIDI memakai pilihan perangkat baru (atau otomatis).
    fn request_midi_select(&mut self, _device: Option<String>) {}
}

const FOOTER_MIDI_FONT_SIZE: f32 = 11.5;
const FOOTER_MIDI_DOT_RADIUS: f32 = 3.0;
const FOOTER_MIDI_DOT_GAP: f32 = 6.0;
const FOOTER_MIDI_GAP: f32 = 18.0;

/// Menggambar indikator MIDI kecil di sisi kanan footer.
pub(crate) fn paint_midi_indicator(
    painter: &Painter,
    footer: Rect,
    center_right: f32,
    status: &MidiStatus,
    theme: &Theme,
) {
    let (text, dot_color) = match status {
        MidiStatus::NoDevice => return,
        MidiStatus::Connected(name) => (name.as_str(), theme.status_ready_dot),
        MidiStatus::Disconnected => (strings::FOOTER_MIDI_DISCONNECTED, theme.status_error_dot),
    };
    let right = footer.right() - SIDE_MARGIN;
    let font = FontId::proportional(FOOTER_MIDI_FONT_SIZE);
    let color = theme.text_muted;
    let reserved = FOOTER_MIDI_GAP + FOOTER_MIDI_DOT_RADIUS * 2.0 + FOOTER_MIDI_DOT_GAP;
    let max_width = right - center_right - reserved;
    if max_width <= 0.0 {
        return;
    }
    let fitted = fit_footer_text(painter, text, font.clone(), color, max_width);
    if fitted.is_empty() {
        return;
    }
    let text_width = painter
        .layout_no_wrap(fitted.clone(), font.clone(), color)
        .size()
        .x;
    let text_left = right - text_width;
    let dot_center = pos2(
        text_left - FOOTER_MIDI_DOT_GAP - FOOTER_MIDI_DOT_RADIUS,
        footer.center().y,
    );
    painter.circle_filled(dot_center, FOOTER_MIDI_DOT_RADIUS, dot_color);
    painter.text(
        pos2(right, footer.center().y),
        Align2::RIGHT_CENTER,
        fitted,
        font,
        color,
    );
}

/// Memotong teks dengan elipsis agar lebar galley tidak melewati batas.
pub(crate) fn fit_footer_text(
    painter: &Painter,
    text: &str,
    font: FontId,
    color: egui::Color32,
    max_width: f32,
) -> String {
    if max_width <= 0.0 {
        return String::new();
    }
    let measure = |candidate: &str| {
        painter
            .layout_no_wrap(candidate.to_owned(), font.clone(), color)
            .size()
            .x
    };
    if measure(text) <= max_width {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let mut candidate: String = chars.iter().collect();
        candidate.push('…');
        if measure(&candidate) <= max_width {
            return candidate;
        }
    }
    if measure("…") <= max_width {
        "…".to_owned()
    } else {
        String::new()
    }
}

/// Preferensi UI yang dibaca dari store pengaturan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiPreferences {
    pub theme: ThemePreference,
    pub show_note_labels: bool,
    pub show_key_labels: bool,
    pub onboarding_completed: bool,
}

impl Default for UiPreferences {
    fn default() -> Self {
        Self {
            theme: ThemePreference::System,
            show_note_labels: true,
            show_key_labels: true,
            onboarding_completed: false,
        }
    }
}

/// Preferensi suara yang dibaca dan diubah dari panel pengaturan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundPreferences {
    pub master_db: f32,
    pub reverb: f32,
    pub velocity_curve: CoreVelocityCurve,
    pub computer_velocity: f32,
}

impl Default for SoundPreferences {
    fn default() -> Self {
        Self {
            master_db: DEFAULT_MASTER_DB,
            reverb: DEFAULT_REVERB,
            velocity_curve: CoreVelocityCurve::Linear,
            computer_velocity: DEFAULT_COMPUTER_VELOCITY,
        }
    }
}

/// Kontrak kecil pengaturan agar `pino-ui` tidak bergantung pada `pino-storage`.
pub trait SettingsControl {
    fn preferences(&self) -> UiPreferences;
    fn sound(&self) -> SoundPreferences;
    fn is_read_only(&self) -> bool;
    fn set_onboarding_completed(&mut self, completed: bool);
    fn set_theme(&mut self, theme: ThemePreference);
    fn set_show_note_labels(&mut self, show: bool);
    fn set_show_key_labels(&mut self, show: bool);
    fn set_master_db(&mut self, db: f32);
    fn set_reverb(&mut self, mix: f32);
    fn set_velocity_curve(&mut self, curve: CoreVelocityCurve);
    fn set_computer_velocity(&mut self, velocity: f32);
    /// Nama perangkat MIDI tersimpan; `None` berarti otomatis.
    fn midi_device(&self) -> Option<String> {
        None
    }
    /// Menyimpan pilihan perangkat MIDI; read-only tetap berlaku untuk sesi ini.
    fn set_midi_device(&mut self, _device: Option<String>) {}
    fn reset_preferences(&mut self);
    fn notice(&self) -> Option<String>;
    fn dismiss_notice(&mut self);
    fn poll(&mut self);
    fn flush(&mut self);
}
