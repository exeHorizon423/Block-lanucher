//! Echo cancellation for voice chat: what the phone's speaker plays (the game's
//! sounds, other players' voices) leaks into the microphone and would be sent
//! to everybody as if the player said it. The game knows exactly what it plays,
//! so that sound is the reference: an adaptive filter learns how it reaches the
//! microphone (speaker, room, phone body) and subtracts it.
//!
//! Output streams write what they play into one shared, time-indexed ring
//! ([`RefWriter`]); the microphone reads the stretch that ended just now
//! ([`EchoCanceller`]). Everything is mono, 16 kHz, on the 16-bit scale, like
//! the microphone frames. With nothing playing the canceller does no work.

use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// Sample rate of the reference ring and of the microphone frames.
pub const RATE: u32 = 16_000;
/// Samples in one microphone frame (20 ms).
pub const FRAME: usize = 320;
/// Filter length: how long after a sound left the speaker its echo may still
/// arrive at the microphone (about 190 ms).
pub const TAPS: usize = 3072;

const RING: usize = 1 << 16;
/// A writer that drifts further than this from the clock (30 ms) re-syncs.
const RESYNC: u64 = 480;
/// Reference peak (16-bit scale) below which nothing audible plays.
const QUIET_PEAK: f32 = 24.0;

struct Ring {
    buf: Vec<f32>,
    /// Slots before this index hold written (or zeroed) data.
    zeroed: u64,
}

static RING_CELL: Mutex<Ring> = Mutex::new(Ring {
    buf: Vec::new(),
    zeroed: 0,
});

fn now_samples() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    let start = *START.get_or_init(Instant::now);
    (start.elapsed().as_nanos() * u128::from(RATE) / 1_000_000_000) as u64 + RING as u64
}

/// The current position of the microphone clock, in reference samples.
pub fn clock() -> u64 {
    now_samples()
}

/// One output stream's writer into the reference ring. Keep one per stream:
/// the streams' sounds add up at their shared time.
#[derive(Default)]
pub struct RefWriter {
    cursor: u64,
    acc: f32,
    cnt: f32,
    phase: f32,
    mono: Vec<f32>,
}

impl RefWriter {
    /// Records what a stream is about to play: `data` is interleaved f32 in
    /// -1..1 at `rate`. Never blocks (the audio thread must not wait).
    pub fn push(&mut self, data: &[f32], channels: usize, rate: u32) {
        let ch = channels.max(1);
        let step = rate.max(1) as f32 / RATE as f32;
        self.mono.clear();
        for frame in data.chunks_exact(ch) {
            self.acc += frame.iter().sum::<f32>() / ch as f32;
            self.cnt += 1.0;
            self.phase += 1.0;
            if self.phase >= step {
                self.mono.push(self.acc / self.cnt * 32768.0);
                self.acc = 0.0;
                self.cnt = 0.0;
                self.phase -= step;
            }
        }
        if self.mono.is_empty() {
            return;
        }
        let Ok(mut ring) = RING_CELL.try_lock() else {
            return;
        };
        if ring.buf.len() != RING {
            ring.buf = vec![0.0; RING];
        }
        let now = now_samples();
        if self.cursor == 0 || self.cursor.abs_diff(now) > RESYNC {
            self.cursor = now;
        }
        let end = self.cursor + self.mono.len() as u64;
        let floor = end.saturating_sub(RING as u64 - 1);
        if ring.zeroed < floor {
            ring.zeroed = floor;
        }
        while ring.zeroed < end {
            let i = (ring.zeroed % RING as u64) as usize;
            ring.buf[i] = 0.0;
            ring.zeroed += 1;
        }
        for (k, s) in self.mono.iter().enumerate() {
            let i = ((self.cursor + k as u64) % RING as u64) as usize;
            ring.buf[i] += *s;
        }
        self.cursor = end;
    }
}

/// Copies the `len` reference samples that ended at `end` into `out`
/// (zeros where nothing was written). Returns the peak magnitude.
fn read_window(end: u64, len: usize, out: &mut Vec<f32>) -> f32 {
    out.clear();
    out.resize(len, 0.0);
    let Ok(ring) = RING_CELL.try_lock() else {
        return 0.0;
    };
    if ring.buf.len() != RING {
        return 0.0;
    }
    let start = end - len as u64;
    let mut peak = 0.0f32;
    for (k, o) in out.iter_mut().enumerate() {
        let t = start + k as u64;
        if t < ring.zeroed && ring.zeroed - t < RING as u64 {
            let v = ring.buf[(t % RING as u64) as usize];
            *o = v;
            peak = peak.max(v.abs());
        }
    }
    peak
}

/// The adaptive echo canceller of one microphone.
pub struct EchoCanceller {
    w: Vec<f32>,
    window: Vec<f32>,
    echo: Vec<f32>,
}

impl Default for EchoCanceller {
    fn default() -> Self {
        Self {
            w: vec![0.0; TAPS],
            window: Vec::new(),
            echo: vec![0.0; FRAME],
        }
    }
}

impl EchoCanceller {
    /// Removes the echo of what was played from one microphone frame that
    /// ended at clock position `end` (see [`clock`]).
    pub fn process(&mut self, mic: &[i16], end: u64) -> Vec<i16> {
        let mut window = std::mem::take(&mut self.window);
        let peak = read_window(end, TAPS + FRAME - 1, &mut window);
        let out = self.cancel(mic, &window, peak);
        self.window = window;
        out
    }

    /// The filter itself: `reference` holds `TAPS + FRAME - 1` samples ending
    /// at the frame's last sample, `peak` is its largest magnitude.
    pub fn cancel(&mut self, mic: &[i16], reference: &[f32], peak: f32) -> Vec<i16> {
        let n = mic.len().min(FRAME);
        if n < FRAME || reference.len() < TAPS + FRAME - 1 || peak < QUIET_PEAK {
            // Nothing played in the last 190 ms: nothing to remove.
            return mic.to_vec();
        }
        // Echo estimate: y[i] = sum_k w[k] * ref[(TAPS - 1) + i - k].
        let y = &mut self.echo;
        y.fill(0.0);
        for (k, &wk) in self.w.iter().enumerate() {
            if wk == 0.0 {
                continue;
            }
            let src = &reference[TAPS - 1 - k..TAPS - 1 - k + FRAME];
            for (acc, r) in y.iter_mut().zip(src) {
                *acc += wk * r;
            }
        }
        let mut err = [0.0f32; FRAME];
        let (mut mic_e, mut echo_e, mut err_e) = (0.0f32, 0.0f32, 0.0f32);
        for i in 0..FRAME {
            let m = f32::from(mic[i]);
            err[i] = m - y[i];
            mic_e += m * m;
            echo_e += y[i] * y[i];
            err_e += err[i] * err[i];
        }
        // Learn: normalised block LMS. Slower while the leftover is much
        // louder than the echo estimate (the player is talking over it).
        // The step is normalised by the loudest stretch of the window, not
        // its average: a burst after silence must not blow the filter up.
        let per_sample = reference
            .chunks(384)
            .map(|c| c.iter().map(|r| r * r).sum::<f32>() / c.len() as f32)
            .fold(0.0f32, f32::max);
        if err_e > 50.0 * (mic_e + 1_000_000.0) {
            // The filter made things worse: start over, send the plain signal.
            self.w.fill(0.0);
            return mic.to_vec();
        }
        if per_sample > QUIET_PEAK * QUIET_PEAK * 0.05 {
            let share = echo_e / (echo_e + err_e + 1.0);
            let mu = 0.5 * share.max(0.3);
            // A block update of all taps at once is stable only when scaled by the
            // largest eigenvalue of its input matrix, about (TAPS + FRAME) * power.
            let scale = mu / ((TAPS + FRAME) as f32 * per_sample + 1.0);
            for (k, wk) in self.w.iter_mut().enumerate() {
                let src = &reference[TAPS - 1 - k..TAPS - 1 - k + FRAME];
                let g: f32 = err.iter().zip(src).map(|(e, r)| e * r).sum();
                *wk += scale * g;
            }
        }
        // What is left that still looks like the echo is turned down further;
        // a voice well above the echo estimate passes untouched.
        let echo_rms = (echo_e / FRAME as f32).sqrt();
        let err_rms = (err_e / FRAME as f32).sqrt();
        let gain = if echo_rms > 20.0 && err_rms < echo_rms {
            (err_rms / echo_rms).clamp(0.15, 1.0)
        } else {
            1.0
        };
        err.iter()
            .map(|e| (e * gain).clamp(-32768.0, 32767.0) as i16)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic noise-like "game sound": bursts of filtered noise.
    struct Sound(u32);
    impl Sound {
        fn next(&mut self) -> f32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((self.0 >> 8) as f32 / 8_388_608.0) - 1.0
        }
    }

    fn rms(v: &[f32]) -> f32 {
        (v.iter().map(|s| s * s).sum::<f32>() / v.len() as f32).sqrt()
    }

    /// Plays `blocks` frames of reference through a fake room (delay 50 ms,
    /// echo of a few reflections) and returns per-frame (mic, residual) rms.
    fn run(blocks: usize, talker: bool) -> Vec<(f32, f32, f32)> {
        const DELAY: usize = 800;
        let mut snd = Sound(1);
        let total = blocks * FRAME + TAPS + DELAY + 10;
        let mut refr = vec![0.0f32; total];
        let mut env = 0.0f32;
        for (i, r) in refr.iter_mut().enumerate() {
            if i % 4000 == 0 {
                env = if snd.next() > -0.2 { 6000.0 } else { 0.0 };
            }
            *r = snd.next() * env;
        }
        let echo_at = |i: usize| -> f32 {
            let g = |d: usize, c: f32| if i >= d { refr[i - d] * c } else { 0.0 };
            g(DELAY, 0.35) + g(DELAY + 90, 0.15) + g(DELAY + 400, 0.08)
        };
        let mut ec = EchoCanceller::default();
        let mut out = Vec::new();
        for b in 0..blocks {
            let base = TAPS + DELAY + b * FRAME; // first sample of this frame
            let mut mic = Vec::new();
            let mut voice = Vec::new();
            for i in 0..FRAME {
                let v = if talker {
                    ((base + i) as f32 * 0.07).sin() * 3000.0
                } else {
                    0.0
                };
                voice.push(v);
                mic.push((echo_at(base + i) + v).clamp(-32768.0, 32767.0) as i16);
            }
            let window = &refr[base + FRAME - (TAPS + FRAME - 1)..base + FRAME];
            let peak = window.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            let res = ec.cancel(&mic, window, peak);
            let micf: Vec<f32> = mic.iter().map(|&s| f32::from(s)).collect();
            let resf: Vec<f32> = res.iter().map(|&s| f32::from(s)).collect();
            let diff: Vec<f32> = resf.iter().zip(&voice).map(|(r, v)| r - v).collect();
            out.push((rms(&micf), rms(&resf), rms(&diff)));
        }
        out
    }

    #[test]
    fn learns_the_room_and_removes_the_game_sound() {
        let r = run(900, false);
        let late = &r[800..];
        let mic: f32 = late.iter().map(|x| x.0).sum();
        let res: f32 = late.iter().map(|x| x.1).sum();
        assert!(mic > 1000.0, "echo must be audible in the test: {mic}");
        assert!(res < mic * 0.12, "echo {mic} -> {res} (less than -18 dB)");
    }

    #[test]
    fn a_talking_player_still_comes_through_over_the_echo() {
        let r = run(900, true);
        let late = &r[800..];
        // The residual is the voice plus a little leftover echo: the part
        // that is not the voice must be small, and the voice must not vanish.
        let diff: f32 = late.iter().map(|x| x.2).sum::<f32>() / late.len() as f32;
        let res: f32 = late.iter().map(|x| x.1).sum::<f32>() / late.len() as f32;
        assert!(res > 1500.0, "voice kept: {res}");
        assert!(diff < 1100.0, "leftover echo and damage: {diff}");
    }

    #[test]
    fn silence_costs_nothing_and_passes_the_microphone_untouched() {
        let mut ec = EchoCanceller::default();
        let mic: Vec<i16> = (0..FRAME as i16).map(|i| i * 20).collect();
        let window = vec![0.0f32; TAPS + FRAME - 1];
        assert_eq!(ec.cancel(&mic, &window, 0.0), mic);
    }

    #[test]
    fn writers_add_up_and_the_window_ends_at_the_clock() {
        let mut a = RefWriter::default();
        let mut b = RefWriter::default();
        // 48 kHz stereo: 960 frames = 20 ms = 320 reference samples.
        let loud = vec![0.5f32; 960 * 2];
        let end = clock() + 400;
        a.push(&loud, 2, 48_000);
        b.push(&loud, 2, 48_000);
        let mut w = Vec::new();
        let peak = read_window(end + 400, 1200, &mut w);
        // Both added: 0.5 * 32768 * 2 on the written stretch, nothing before.
        assert!((peak - 32768.0).abs() < 1.0, "peak {peak}");
        assert!(w.iter().filter(|s| **s > 1.0).count() >= 300);
    }
}
