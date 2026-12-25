//! A drum that turns, with balls in it. Where one hits its side a note is written, so that they
//! come at odd times that still belong together. The same throw always lands the same.

use lumen::synth::{BEAT, Chance, Note};

/// How many corners the drum has, and how many balls are in it.
const CORNERS: usize = 6;
const BALLS: usize = 3;
/// How many ticks there are between two places a note can be written at.
const STEP: u32 = BEAT / 4;

struct Ball {
    at: [f32; 2],
    goes: [f32; 2],
    key: usize,
}

/// The notes of a throw, over so many ticks, with some of these keys.
pub fn throw(seed: u32, length: u32, keys: &[u8]) -> Vec<Note> {
    if keys.is_empty() {
        return Vec::new();
    }
    let mut chance = Chance::new(seed.wrapping_mul(7_919).max(1));
    let mut balls: Vec<Ball> = (0..BALLS)
        .map(|_| Ball {
            at: [chance.side() * 0.4, chance.side() * 0.4],
            goes: [chance.side() * 0.6, chance.side() * 0.6],
            key: (chance.part() * keys.len() as f32) as usize % keys.len(),
        })
        .collect();
    let speed = 0.4 + chance.part() * 0.8;
    let mut notes: Vec<Note> = Vec::new();
    // Each tick is a step of the balls, of which a beat has 96.
    let share = 1.0 / BEAT as f32;
    for tick in 0..length {
        let turn = tick as f32 * share * speed;
        for ball in &mut balls {
            ball.goes[1] += 1.9 * share;
            for side in 0..2 {
                ball.at[side] += ball.goes[side] * share * 2.0;
            }
            for corner in 0..CORNERS {
                let angle = turn + corner as f32 / CORNERS as f32 * std::f32::consts::TAU;
                let out = [angle.cos(), angle.sin()];
                let far = ball.at[0] * out[0] + ball.at[1] * out[1];
                let into = ball.goes[0] * out[0] + ball.goes[1] * out[1];
                if far < 0.86 || into <= 0.0 {
                    continue;
                }
                // It comes back with nearly all it had, and the side gives it some of its own.
                for (side, out) in out.into_iter().enumerate() {
                    ball.goes[side] -= out * into * 1.86;
                    ball.at[side] -= out * (far - 0.86);
                }
                ball.goes[0] -= out[1] * speed * 0.35;
                ball.goes[1] += out[0] * speed * 0.35;
                if into < 0.22 {
                    continue;
                }
                let at = (tick / STEP) * STEP;
                let up = [0, 1, 2, 4, 1][corner % 5];
                let key = keys[(ball.key + up) % keys.len()];
                if !notes.iter().any(|it| it.at == at && it.key == key) {
                    let touch = (0.35 + into * 0.45).min(1.0);
                    notes.push(Note { touch, ..Note::new(at, STEP, key) });
                }
            }
        }
    }
    // Of a wild throw only the hardest hits are kept.
    notes.sort_by(|a, b| b.touch.total_cmp(&a.touch));
    notes.truncate((length / BEAT * 4) as usize);
    notes.sort_by_key(|it| (it.at, it.key));
    notes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_writes_some_notes_and_not_too_many() {
        let keys = [57, 60, 62, 64, 67, 69, 72];
        for seed in 1..40 {
            let notes = throw(seed, BEAT * 8, &keys);
            assert!((4..=32).contains(&notes.len()), "{seed} wrote {}", notes.len());
            assert!(notes.iter().all(|it| it.end() <= BEAT * 8 && keys.contains(&it.key)));
            assert_eq!(notes, throw(seed, BEAT * 8, &keys));
        }
    }
}
