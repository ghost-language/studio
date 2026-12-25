//! What plays a song while it is worked on: the synthesizer of Lumen, and the speakers. It is
//! the same one that a game has, so what is heard here is what will be heard there.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use lumen::synth::player::Seen;
use lumen::synth::{self, Player, Song};
use rune_media_av::audio::{AudioOutput, AudioOutputSpec, SampleFormat};

/// How many samples a second there are.
pub const RATE: u32 = 48_000;
/// How many bars a picture of the tones has.
pub const BANDS: usize = 64;
/// How many samples a picture of the tones is made of.
const LOOKED: usize = 2048;

/// The player, and what is seen of it.
pub struct Desk {
    player: Arc<Mutex<Player>>,
    /// The speakers, which nobody needs before something is played for the first time.
    output: Option<AudioOutput>,
    /// Whether it stays silent, as in a test.
    pub is_silent: bool,
    /// Why nothing is heard, though it plays.
    pub trouble: Option<String>,
    pub seen: Seen,
    /// How loud each tone is, from 0 to 1.
    pub bands: [f32; BANDS],
}

impl Desk {
    pub fn new(song: Arc<Song>) -> Desk {
        let mut player = Player::new(RATE, song);
        player.is_repeating = true;
        let mut seen = Seen::default();
        player.look(&mut seen);
        Desk {
            player: Arc::new(Mutex::new(player)),
            output: None,
            is_silent: cfg!(test),
            trouble: None,
            seen,
            bands: [0.0; BANDS],
        }
    }

    pub fn player(&self) -> MutexGuard<'_, Player> {
        // It has nothing that a panic could leave half done.
        self.player.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Has it play a song that was changed. It goes on where it is.
    pub fn change(&mut self, song: Arc<Song>) {
        self.player().change(song);
    }

    /// Asks for the speakers.
    fn open(&mut self) {
        if self.output.is_some() {
            return;
        }
        let spec = || {
            let player = Arc::clone(&self.player);
            let both = Mutex::new(Vec::new());
            AudioOutputSpec::new(SampleFormat::F32, RATE, 2)
                .app_name("Lumen Studio")
                .stream_name("editor")
                .target_latency(synth::AHEAD)
                .on_render(move |out: &mut [f32], info| {
                    let channels = usize::from(info.channels()).max(1);
                    let mut both = both.lock().unwrap_or_else(PoisonError::into_inner);
                    both.resize(out.len() / channels, [0.0; 2]);
                    player.lock().unwrap_or_else(PoisonError::into_inner).fill(&mut both);
                    for (frame, both) in out.chunks_exact_mut(channels).zip(both.iter()) {
                        match frame {
                            [one] => *one = (both[0] + both[1]) / 2.0,
                            [left, right, ..] => (*left, *right) = (both[0], both[1]),
                            [] => {}
                        }
                    }
                    both.len()
                })
        };
        let opened = if self.is_silent {
            AudioOutput::open_silent(spec())
        } else {
            AudioOutput::open(spec()).or_else(|why| {
                self.trouble = Some(format!("Nothing is heard: {why}"));
                AudioOutput::open_silent(spec())
            })
        };
        match opened {
            Ok(output) => {
                output.play();
                self.output = Some(output);
            }
            Err(why) => self.trouble = Some(format!("Nothing is heard: {why}")),
        }
    }

    pub fn play(&mut self) {
        self.open();
        self.player().play();
    }

    pub fn stop(&mut self) {
        self.player().stop();
    }

    /// Strikes a key, until it is let go.
    pub fn press(&mut self, track: usize, key: u8, touch: f32) {
        self.open();
        self.player().press(track, key, touch);
    }

    pub fn lift(&mut self, track: usize, key: u8) {
        self.player().lift(track, key);
    }

    /// Whether there is something to see that moves.
    pub fn is_heard(&self) -> bool {
        self.output.is_some() && self.player().is_heard() || self.bands.iter().any(|it| *it > 0.004)
    }

    /// Looks at what is heard now. `seconds` is how long that was done last.
    pub fn look(&mut self, seconds: f32) {
        let mut seen = std::mem::take(&mut self.seen);
        self.player().look(&mut seen);
        self.seen = seen;
        let tones = tones(&self.seen.heard);
        let fall = (-seconds / 0.12).exp();
        for (at, tone) in tones.into_iter().enumerate() {
            self.bands[at] = tone.max(self.bands[at] * fall);
        }
    }

    /// Has it play for some seconds at once, for a picture of the window.
    pub fn run(&mut self, seconds: f32) {
        let mut both = vec![[0.0; 2]; RATE as usize / 60];
        for _ in 0..(seconds * 60.0) as usize {
            self.player().fill(&mut both);
            self.look(1.0 / 60.0);
        }
    }
}

/// How loud the tones are that something is made of, from low to high, from 0 to 1.
pub fn tones(heard: &[[f32; 2]]) -> [f32; BANDS] {
    let mut parts = [[0.0_f32; 2]; LOOKED];
    let last = &heard[heard.len().saturating_sub(LOOKED)..];
    for (at, (part, frame)) in parts.iter_mut().zip(last).enumerate() {
        let turn = at as f32 / LOOKED as f32 * std::f32::consts::TAU;
        part[0] = (frame[0] + frame[1]) / 2.0 * (0.5 - 0.5 * turn.cos());
    }
    turn_over(&mut parts);
    let step = RATE as f32 / LOOKED as f32;
    let loud = |at: usize| {
        let [re, im] = parts[at.clamp(1, LOOKED / 2 - 1)];
        (re * re + im * im).sqrt() * 4.0 / LOOKED as f32
    };
    std::array::from_fn(|band| {
        let tone = |band: f32| 30.0 * (600.0_f32).powf(band / BANDS as f32);
        let (from, to) = (tone(band as f32) / step, tone(band as f32 + 1.0) / step);
        let loud = if to - from < 1.0 {
            // Between two of what is known, for the low ones.
            let (whole, rest) = (from as usize, from.fract());
            loud(whole) + (loud(whole + 1) - loud(whole)) * rest
        } else {
            (from as usize..=to as usize).map(loud).fold(0.0, f32::max)
        };
        // High tones are quieter in nearly everything, and are to be seen as well.
        let decibels = 20.0 * loud.max(0.000_01).log10() + band as f32 / BANDS as f32 * 18.0;
        ((decibels + 66.0) / 66.0).clamp(0.0, 1.0)
    })
}

/// Takes a sound apart into its tones, in place. There have to be a power of two.
fn turn_over(parts: &mut [[f32; 2]]) {
    let count = parts.len();
    let bits = count.trailing_zeros();
    for at in 0..count {
        let to = at.reverse_bits() >> (usize::BITS - bits);
        if to > at {
            parts.swap(at, to);
        }
    }
    let mut size = 2;
    while size <= count {
        let turn = -std::f32::consts::TAU / size as f32;
        for from in (0..count).step_by(size) {
            for at in 0..size / 2 {
                let (sin, cos) = (turn * at as f32).sin_cos();
                let ([a, b], [c, d]) = (parts[from + at], parts[from + at + size / 2]);
                let (re, im) = (c * cos - d * sin, c * sin + d * cos);
                parts[from + at] = [a + re, b + im];
                parts[from + at + size / 2] = [a - re, b - im];
            }
        }
        size *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_is_seen_where_it_is() {
        for (tone, wanted) in [(110.0, 13), (1_000.0, 35), (8_000.0, 55)] {
            let turn = std::f32::consts::TAU * tone / RATE as f32;
            let heard: Vec<_> = (0..4096).map(|at| [(at as f32 * turn).sin() * 0.5; 2]).collect();
            let bands = tones(&heard);
            let most = (0..BANDS).max_by(|a, b| bands[*a].total_cmp(&bands[*b])).unwrap();
            assert!(most.abs_diff(wanted) <= 1, "{tone} is at {most}");
            assert!(bands[most] > 0.8 && bands[(most + 20) % BANDS] < 0.4);
        }
    }
}
