use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::prelude::get_time;

const SAMPLE_RATE: u32 = 22_050;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum SfxKind {
    Laser = 0,
    TurretFire = 1,
    Explosion = 2,
    PlaneLost = 3,
    BuildUnit = 4,
    BuildStructure = 5,
    PlaneDrop = 6,
    PlaneBoard = 7,
    MiningDeliver = 8,
    CycleTick = 9,
    CyclePaid = 10,
    Reward = 11,
    Eliminated = 12,
    Victory = 13,
    UiClick = 14,
    StartSim = 15,
}

impl SfxKind {
    pub const COUNT: usize = 16;

    pub fn cooldown(self) -> f64 {
        match self {
            SfxKind::Laser => 0.085,
            SfxKind::TurretFire => 0.11,
            SfxKind::Explosion => 0.095,
            SfxKind::PlaneLost => 0.22,
            SfxKind::BuildUnit => 0.14,
            SfxKind::BuildStructure => 0.12,
            SfxKind::PlaneDrop => 0.16,
            SfxKind::PlaneBoard => 0.18,
            SfxKind::MiningDeliver => 0.22,
            SfxKind::CycleTick => 0.50,
            SfxKind::CyclePaid => 0.25,
            SfxKind::Reward => 0.20,
            SfxKind::Eliminated => 0.25,
            SfxKind::Victory => 0.50,
            SfxKind::UiClick => 0.03,
            SfxKind::StartSim => 0.15,
        }
    }

    pub fn gain(self) -> f32 {
        match self {
            SfxKind::Laser => 0.24,
            SfxKind::TurretFire => 0.34,
            SfxKind::Explosion => 0.42,
            SfxKind::PlaneLost => 0.58,
            SfxKind::BuildUnit => 0.22,
            SfxKind::BuildStructure => 0.26,
            SfxKind::PlaneDrop => 0.30,
            SfxKind::PlaneBoard => 0.18,
            SfxKind::MiningDeliver => 0.14,
            SfxKind::CycleTick => 0.28,
            SfxKind::CyclePaid => 0.40,
            SfxKind::Reward => 0.52,
            SfxKind::Eliminated => 0.62,
            SfxKind::Victory => 0.68,
            SfxKind::UiClick => 0.32,
            SfxKind::StartSim => 0.50,
        }
    }
}

pub struct AudioEngine {
    sounds: Vec<Option<Sound>>,
    last_played: [f64; SfxKind::COUNT],
    pub muted: bool,
    pub volume: f32,
}

impl AudioEngine {
    pub async fn load() -> Self {
        let specs: [Vec<u8>; SfxKind::COUNT] = [
            gen_laser(),
            gen_turret_fire(),
            gen_explosion(),
            gen_plane_lost(),
            gen_build_unit(),
            gen_build_structure(),
            gen_plane_drop(),
            gen_plane_board(),
            gen_mining_deliver(),
            gen_cycle_tick(),
            gen_cycle_paid(),
            gen_reward(),
            gen_eliminated(),
            gen_victory(),
            gen_ui_click(),
            gen_start_sim(),
        ];

        let mut sounds = Vec::with_capacity(SfxKind::COUNT);
        for bytes in &specs {
            sounds.push(load_sound_from_bytes(bytes).await.ok());
        }

        Self {
            sounds,
            last_played: [-100.0; SfxKind::COUNT],
            muted: false,
            volume: 0.55,
        }
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }

    pub fn adjust_volume(&mut self, delta: f32) {
        self.volume = (self.volume + delta).clamp(0.0, 1.0);
        if self.volume > 0.01 && self.muted {
            self.muted = false;
        }
    }

    pub fn play(&mut self, kind: SfxKind) {
        if self.muted || self.volume <= 0.001 {
            return;
        }
        let idx = kind as usize;
        let now = get_time();
        if now - self.last_played[idx] < kind.cooldown() {
            return;
        }
        if let Some(Some(sound)) = self.sounds.get(idx) {
            self.last_played[idx] = now;
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: (self.volume * kind.gain()).clamp(0.0, 1.0),
                },
            );
        }
    }

    pub fn play_queue(&mut self, queue: &mut Vec<SfxKind>) {
        if queue.is_empty() {
            return;
        }
        for kind in queue.drain(..) {
            self.play(kind);
        }
    }
}

struct Lcg(u32);

impl Lcg {
    fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        let bits = (self.0 >> 8) as f32 / ((1u32 << 24) as f32);
        bits * 2.0 - 1.0
    }
}

fn build_wav(samples: &[f32]) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let file_size = 36 + data_bytes;
    let mut out = Vec::with_capacity((44 + data_bytes) as usize);

    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&file_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");

    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample

    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        let clamped = s.clamp(-1.0, 1.0);
        let val = (clamped * i16::MAX as f32) as i16;
        out.extend_from_slice(&val.to_le_bytes());
    }
    out
}

fn num_samples(dur_s: f32) -> usize {
    (dur_s * SAMPLE_RATE as f32).round().max(1.0) as usize
}

fn tau() -> f32 {
    std::f32::consts::TAU
}

fn envelope(t: f32, dur: f32, attack: f32, release_pow: f32) -> f32 {
    let atk = if attack <= 0.0001 {
        1.0
    } else {
        (t / attack).min(1.0)
    };
    let rem = (1.0 - t / dur).max(0.0);
    atk * rem.powf(release_pow)
}

fn gen_laser() -> Vec<u8> {
    let dur = 0.085;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let k = t / dur;
        let freq = 980.0 - 680.0 * k.powf(0.6);
        phase += freq / SAMPLE_RATE as f32;
        let w = (phase * tau()).sin() * 0.7 + ((phase * 2.0 * tau()).sin()) * 0.3;
        s.push(w * envelope(t, dur, 0.003, 1.8) * 0.65);
    }
    build_wav(&s)
}

fn gen_turret_fire() -> Vec<u8> {
    let dur = 0.115;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let k = t / dur;
        let freq = 520.0 * (0.28f32).powf(k);
        phase += freq / SAMPLE_RATE as f32;
        let raw = (phase * tau()).sin() * 0.6 + (phase * 1.5 * tau()).sin().signum() * 0.25;
        s.push(raw * envelope(t, dur, 0.004, 1.5) * 0.72);
    }
    build_wav(&s)
}

fn gen_explosion() -> Vec<u8> {
    let dur = 0.26;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    let mut rng = Lcg(0x1357_2468);
    let mut lp = 0.0f32;
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let k = t / dur;
        let cutoff = 0.42 * (1.0 - k * 0.85).max(0.05);
        lp += cutoff * (rng.next_f32() - lp);
        phase += (120.0 - 82.0 * k) / SAMPLE_RATE as f32;
        let sub = (phase * tau()).sin() * 0.55;
        let env = envelope(t, dur, 0.003, 2.2);
        s.push((lp * 0.85 + sub) * env * 0.75);
    }
    build_wav(&s)
}

fn gen_plane_lost() -> Vec<u8> {
    let dur = 0.48;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    let mut rng = Lcg(0x9E37_79B9);
    let mut lp = 0.0f32;
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let k = t / dur;
        let cutoff = 0.50 * (1.0 - k * 0.82).max(0.04);
        lp += cutoff * (rng.next_f32() - lp);
        phase += (105.0 - 74.0 * k.powf(0.7)) / SAMPLE_RATE as f32;
        let sub = (phase * tau()).sin() * 0.65;
        let env = envelope(t, dur, 0.005, 1.9);
        s.push((lp * 0.9 + sub).clamp(-1.0, 1.0) * env * 0.85);
    }
    build_wav(&s)
}

fn gen_build_unit() -> Vec<u8> {
    let dur = 0.11;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let freq = if t < 0.05 { 392.0 } else { 523.25 };
        phase += freq / SAMPLE_RATE as f32;
        let w = (phase * tau()).sin() * 0.85;
        s.push(w * envelope(t, dur, 0.005, 1.6) * 0.55);
    }
    build_wav(&s)
}

fn gen_build_structure() -> Vec<u8> {
    let dur = 0.12;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    let mut rng = Lcg(0xCAFE_BABE);
    let mut lp = 0.0f32;
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let k = t / dur;
        lp += 0.25 * (rng.next_f32() - lp);
        phase += (210.0 - 115.0 * k) / SAMPLE_RATE as f32;
        let clunk = (phase * tau()).sin() * 0.75 + lp * 0.35;
        s.push(clunk * envelope(t, dur, 0.002, 2.4) * 0.65);
    }
    build_wav(&s)
}

fn gen_plane_drop() -> Vec<u8> {
    let dur = 0.22;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    let mut rng = Lcg(0xDEAD_BEEF);
    let mut lp = 0.0f32;
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let k = t / dur;
        let cutoff = 0.12 + 0.38 * (1.0 - (k - 0.35).abs() * 2.0).max(0.0);
        lp += cutoff * (rng.next_f32() - lp);
        phase += (160.0 - 70.0 * k) / SAMPLE_RATE as f32;
        let thump = if t < 0.08 {
            (phase * tau()).sin() * envelope(t, 0.08, 0.004, 1.8) * 0.45
        } else {
            0.0
        };
        let whoosh = lp * envelope(t, dur, 0.025, 1.5) * 0.55;
        s.push(whoosh + thump);
    }
    build_wav(&s)
}

fn gen_plane_board() -> Vec<u8> {
    let dur = 0.075;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let freq = 440.0 + 260.0 * (t / dur);
        phase += freq / SAMPLE_RATE as f32;
        s.push((phase * tau()).sin() * envelope(t, dur, 0.004, 1.8) * 0.45);
    }
    build_wav(&s)
}

fn gen_mining_deliver() -> Vec<u8> {
    let dur = 0.095;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let w = (t * 880.0 * tau()).sin() * 0.55 + (t * 1318.5 * tau()).sin() * 0.35;
        s.push(w * envelope(t, dur, 0.003, 2.2) * 0.50);
    }
    build_wav(&s)
}

fn gen_cycle_tick() -> Vec<u8> {
    let dur = 0.07;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let w = (t * 740.0 * tau()).sin();
        s.push(w * envelope(t, dur, 0.004, 2.0) * 0.55);
    }
    build_wav(&s)
}

fn gen_cycle_paid() -> Vec<u8> {
    let dur = 0.34;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let note = if t < 0.10 {
            392.0
        } else if t < 0.20 {
            493.88
        } else {
            587.33
        };
        let w = (t * note * tau()).sin() * 0.75 + (t * note * 2.0 * tau()).sin() * 0.2;
        s.push(w * envelope(t, dur, 0.008, 1.4) * 0.65);
    }
    build_wav(&s)
}

fn gen_reward() -> Vec<u8> {
    let dur = 0.46;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    let notes = [523.25f32, 659.25, 783.99, 1046.5];
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let mut acc = 0.0f32;
        for (idx, &freq) in notes.iter().enumerate() {
            let start = idx as f32 * 0.065;
            if t >= start {
                let lt = t - start;
                let env = envelope(lt, dur - start, 0.006, 1.7);
                acc += ((lt * freq * tau()).sin() * 0.7 + (lt * freq * 2.0 * tau()).sin() * 0.2)
                    * env;
            }
        }
        s.push((acc * 0.42).clamp(-1.0, 1.0));
    }
    build_wav(&s)
}

fn gen_eliminated() -> Vec<u8> {
    let dur = 0.62;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    let mut rng = Lcg(0x55AA_55AA);
    let mut lp = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let k = t / dur;
        let freq = 220.0 * (0.36f32).powf(k);
        phase += freq / SAMPLE_RATE as f32;
        lp += 0.14 * (rng.next_f32() - lp);
        let horn = (phase * tau()).sin() * 0.65 + (phase * 0.5 * tau()).sin() * 0.35;
        let env = envelope(t, dur, 0.01, 1.45);
        s.push((horn * 0.8 + lp * 0.35) * env * 0.80);
    }
    build_wav(&s)
}

fn gen_victory() -> Vec<u8> {
    let dur = 0.95;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    let notes = [261.63f32, 329.63, 392.0, 523.25, 659.25, 783.99];
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let mut acc = 0.0f32;
        for (idx, &freq) in notes.iter().enumerate() {
            let start = idx as f32 * 0.075;
            if t >= start {
                let lt = t - start;
                let env = envelope(lt, dur - start, 0.012, 1.35);
                let tone = (lt * freq * tau()).sin() * 0.65
                    + (lt * freq * 2.0 * tau()).sin() * 0.25
                    + (lt * freq * 3.0 * tau()).sin() * 0.08;
                acc += tone * env;
            }
        }
        s.push((acc * 0.30).clamp(-1.0, 1.0));
    }
    build_wav(&s)
}

fn gen_ui_click() -> Vec<u8> {
    let dur = 0.032;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let w = (t * 1150.0 * tau()).sin() * 0.7 + (t * 620.0 * tau()).sin() * 0.3;
        s.push(w * envelope(t, dur, 0.001, 2.5) * 0.55);
    }
    build_wav(&s)
}

fn gen_start_sim() -> Vec<u8> {
    let dur = 0.28;
    let n = num_samples(dur);
    let mut s = Vec::with_capacity(n);
    let notes = [329.63f32, 440.0, 659.25];
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let mut acc = 0.0f32;
        for (idx, &freq) in notes.iter().enumerate() {
            let start = idx as f32 * 0.06;
            if t >= start {
                let lt = t - start;
                let env = envelope(lt, dur - start, 0.005, 1.6);
                acc += (lt * freq * tau()).sin() * env;
            }
        }
        s.push((acc * 0.48).clamp(-1.0, 1.0));
    }
    build_wav(&s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_wavs_have_valid_headers() {
        let all = [
            gen_laser(),
            gen_turret_fire(),
            gen_explosion(),
            gen_plane_lost(),
            gen_build_unit(),
            gen_build_structure(),
            gen_plane_drop(),
            gen_plane_board(),
            gen_mining_deliver(),
            gen_cycle_tick(),
            gen_cycle_paid(),
            gen_reward(),
            gen_eliminated(),
            gen_victory(),
            gen_ui_click(),
            gen_start_sim(),
        ];
        assert_eq!(all.len(), SfxKind::COUNT);
        for wav in all {
            assert!(wav.len() > 44);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert_eq!(&wav[36..40], b"data");
            let data_len = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as usize;
            assert_eq!(data_len, wav.len() - 44);
        }
    }
}
