# Dependency Graph — Pino

Dokumen ini menunjukkan urutan kerja. Gunakan saat memutuskan task berikutnya.

## MVP desktop

~~~text
P0-001 Bootstrap
  ├─ P0-002 Audio spike
  └─ P2-004 Settings
        ↓
      P1-001 Note model
        ↓
      P1-002 Sample loader ── P0-003 Sample license
        ├─ P0-004 Lengkapi sample C4–C6
        ↓
      P1-003 Voice pool
        ↓
      P1-004 Envelope/mixer
        ↓
      P1-005 Reverb
        ↓
      P1-006 Audio host ← P0-002
        ↓
      P2-001 Keyboard state
        ↓
      P2-002 Keyboard widget
        ↓
      P2-003 Pointer/keyboard
        ↓
      P2-005 Onboarding/status
        ↓
      P2-006 Settings panel
        ↓
      P3-001 MIDI parser ─┐
                          ├─ P3-002 MIDI device ──▶ P3-005 Panel MIDI ← P2-006
      P3-004 Sustain ─────┘        ↓
                            P3-003 Device picker ← P2-006
                                 ↓
                            P4-001 Latency
                                 ↓
                            P4-002 Error/recovery
                                 ↓
                            P4-003 Packaging
~~~

## MVP 1.5

~~~text
P5-001 Accessibility  ← P2-005, P2-006
P5-002 Sound presets ← P1-005
P5-003 Update check  ← P4-003
~~~

## MVP 2

~~~text
P6-001 Note set storage
  ├─ P6-002 Editor
  │     ↓
  │   P6-003 Chromatic keyboard
  └─ P6-004 Import/export
~~~

## Parallelisasi yang aman

Dapat berjalan paralel:

- P0-003 dengan P0-001.
- P1-001 dengan P0-002 setelah workspace ada.
- P2-004 dengan P1-002.
- P3-001 dengan P2-002.
- P6-001 dengan P4-001 setelah note model stabil.

Tidak boleh paralel:

- P1-003 dan P1-004 pada file engine yang sama.
- P2-002 dan P6-003 pada widget keyboard.
- P4-003 sebelum P2-005 selesai.

