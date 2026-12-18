//! Test reverb Freeverb (P1-005). Tanpa perangkat audio.

use pino_audio::{Mixer, Reverb, ReverbConfig, SoftLimiter, LIMITER_DRIVE};

fn fill_sine(buf: &mut [f32], rate: u32, start: usize) {
    for (k, frame) in buf.as_chunks_mut::<2>().0.iter_mut().enumerate() {
        let v = 0.5 * (2.0 * std::f32::consts::PI * 50.0 * (start + k) as f32 / rate as f32).sin();
        frame[0] = v;
        frame[1] = v;
    }
}

#[test]
fn reverb_defaults_and_clamps_match_fr() {
    let r = Reverb::new(48_000);
    assert_eq!(r.wet(), 0.18);
    assert_eq!(r.room_size(), 0.55);
    assert_eq!(r.damping(), 0.35);
    assert_eq!(r.current_wet(), 0.18);
    assert_eq!(r.latency_samples(), 0);
    assert_eq!(r.sample_rate(), 48_000);

    let mut r = Reverb::new(48_000);
    r.set_wet(-1.0);
    assert_eq!(r.wet(), 0.0);
    r.set_wet(2.0);
    assert_eq!(r.wet(), 1.0);
    r.set_room_size(0.1);
    assert_eq!(r.room_size(), 0.3);
    r.set_room_size(1.0);
    assert_eq!(r.room_size(), 0.9);
    r.set_damping(0.0);
    assert_eq!(r.damping(), 0.2);
    r.set_damping(1.0);
    assert_eq!(r.damping(), 0.8);

    let cfg = Reverb::with_config(
        48_000,
        ReverbConfig {
            wet: 5.0,
            room_size: -1.0,
            damping: 10.0,
        },
    );
    assert_eq!(cfg.wet(), 1.0);
    assert_eq!(cfg.room_size(), 0.3);
    assert_eq!(cfg.damping(), 0.8);
}

#[test]
fn reverb_wet_zero_is_exact_bypass_both_rates() {
    for rate in [44_100u32, 48_000u32] {
        let orig: Vec<f32> = (0..2 * 1024)
            .map(|i| ((i as f32) * 0.017).sin() * 0.5)
            .collect();

        let mut r = Reverb::with_config(
            rate,
            ReverbConfig {
                wet: 0.0,
                ..Default::default()
            },
        );
        let mut buf = orig.clone();
        r.process(&mut buf);
        assert_eq!(buf, orig, "wet 0 harus identik dengan bypass ({rate} Hz)");

        let mut r = Reverb::new(rate);
        r.set_wet(0.0);
        let mut silence = vec![0.0f32; 2 * 30_000];
        r.process(&mut silence);
        assert_eq!(r.current_wet(), 0.0);
        let mut buf = orig.clone();
        r.process(&mut buf);
        assert_eq!(
            buf, orig,
            "wet yang turun ke 0 harus bypass exact ({rate} Hz)"
        );
    }
}

#[test]
fn reverb_wet_change_has_no_zipper_both_rates() {
    const ZIPPER_MAX_DELTA: f32 = 0.02;
    for rate in [44_100u32, 48_000u32] {
        let mut r = Reverb::new(rate);
        let mut buf = vec![0.0f32; 2 * 512];
        let mut prev = 0.0f32;
        let mut worst = 0.0f32;
        for step in 0..70 {
            if step == 20 {
                r.set_wet(1.0);
            }
            if step == 50 {
                r.set_wet(0.0);
            }
            fill_sine(&mut buf, rate, step * 512);
            r.process(&mut buf);
            if step >= 3 {
                for frame in buf.as_chunks::<2>().0 {
                    let x = frame[0];
                    worst = worst.max((x - prev).abs());
                    prev = x;
                }
            } else {
                prev = buf[buf.len() - 2];
            }
        }
        assert!(
            worst < ZIPPER_MAX_DELTA,
            "zipper saat wet berubah ({rate} Hz): {worst}"
        );
    }
}

#[test]
fn reverb_impulse_starts_without_latency_and_has_tail_both_rates() {
    for rate in [44_100u32, 48_000u32] {
        let mut r = Reverb::new(rate);
        let mut buf = vec![0.0f32; 2 * rate as usize];
        buf[0] = 1.0;
        buf[1] = 1.0;
        r.process(&mut buf);
        assert!(buf.iter().all(|x| x.is_finite()));
        let dry = 1.0 - 0.35 * 0.18;
        assert!(
            (buf[0] - dry).abs() < 1e-4,
            "dry frame 0 = {} ({rate})",
            buf[0]
        );
        assert!(
            buf[2..].iter().any(|&x| x != 0.0),
            "tidak ada tail ({rate})"
        );
    }
}

#[test]
fn reverb_mixer_wet_zero_matches_dry_limiter() {
    for rate in [44_100u32, 48_000u32] {
        let mut mixer = Mixer::new(rate);
        mixer.set_master_gain_db(0.0);
        mixer.set_reverb_mix(0.0);
        assert_eq!(mixer.reverb_mix(), 0.0);
        let mut silence = vec![0.0f32; 2 * 40_000];
        mixer.process(&mut silence);
        assert!(silence.iter().all(|&x| x == 0.0));
        let vals = [
            0.4f32, -0.2, 0.9, -0.9, 0.0, 0.01, -0.35, 1.5, -1.5, 0.2, 0.3, -0.1, 0.25, 0.6, -0.45,
            0.05,
        ];
        let mut buf = vals.to_vec();
        mixer.process(&mut buf);
        let lim = SoftLimiter::new(LIMITER_DRIVE);
        for (got, &x) in buf.iter().zip(vals.iter()) {
            let expected = lim.process(x);
            assert!(
                (got - expected).abs() < 1e-6,
                "{got} != {expected} ({rate})"
            );
        }
    }
}
