//! The shape of a sound.

/// The lowest and the highest sample of each of so many parts of a sound, over all channels.
pub fn peaks(samples: &[f32], channels: usize, count: usize) -> Vec<[f32; 2]> {
    let frames = samples.len() / channels.max(1);
    let part = |at: usize| {
        // Every part has a frame at least, also in a sound that is shorter than it is drawn.
        let from = (at * frames / count).min(frames.saturating_sub(1));
        let to = ((at + 1) * frames / count).clamp(from + 1, frames.max(from + 1));
        let part = samples.get(from * channels..to * channels).unwrap_or_default();
        part.iter().fold([0.0_f32; 2], |[low, high], &it| [low.min(it), high.max(it)])
    };
    (0..count).map(part).collect()
}

/// How long something is, or how far in, as `1:04.25`.
pub fn time(seconds: f64) -> String {
    // Many sounds of a game are shorter than a tenth of a second.
    let parts = (seconds.max(0.0) * 100.0).floor() as u64;
    format!("{}:{:02}.{:02}", parts / 6_000, parts / 100 % 60, parts % 100)
}

/// What stands at the end of a WAV that the editor wrote: with which program it was made.
const MADE_BY: &[u8] = b"LIST\x12\0\0\0INFOISFT\x06\0\0\0Lumen\0";

/// Whether a WAV was written by the editor, which may then write it again.
pub fn is_ours(file: &[u8]) -> bool {
    file.starts_with(b"RIFF") && file.ends_with(MADE_BY)
}

/// Writes a sound as a WAV of 16 bits, which every other program can read.
pub fn write(samples: &[f32], channels: u16, rate: u32) -> Vec<u8> {
    let size = samples.len() as u32 * 2;
    let mut file = Vec::with_capacity(size as usize + 44 + MADE_BY.len());
    file.extend(b"RIFF");
    file.extend((36 + size + MADE_BY.len() as u32).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16_u32.to_le_bytes());
    file.extend(1_u16.to_le_bytes());
    file.extend(channels.to_le_bytes());
    file.extend(rate.to_le_bytes());
    file.extend((rate * u32::from(channels) * 2).to_le_bytes());
    file.extend((channels * 2).to_le_bytes());
    file.extend(16_u16.to_le_bytes());
    file.extend(b"data");
    file.extend(size.to_le_bytes());
    for it in samples {
        file.extend(((it.clamp(-1.0, 1.0) * 32_767.0).round() as i16).to_le_bytes());
    }
    file.extend(MADE_BY);
    file
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_the_loudest_of_each_part() {
        let sound = [0.1, -0.5, 0.9, 0.0, -0.2, -0.3, 0.4, 0.2];
        assert_eq!(peaks(&sound, 2, 2), [[-0.5, 0.9], [-0.3, 0.4]]);
        assert_eq!(peaks(&sound, 1, 8)[1], [-0.5, 0.0]);
        assert_eq!(peaks(&[0.5], 1, 3), [[0.0, 0.5]; 3]);
        assert_eq!(peaks(&[], 2, 2), [[0.0; 2]; 2]);
    }

    #[test]
    fn writes_what_others_can_read() {
        let file = write(&[0.0, 1.0, -2.0, 0.5], 2, 48_000);
        assert_eq!((&file[..4], &file[8..16], file.len()), (&b"RIFF"[..], &b"WAVEfmt "[..], 78));
        assert_eq!(file[4..8], 70_u32.to_le_bytes());
        assert!(is_ours(&file) && !is_ours(&file[..52]));
        let samples: Vec<i16> =
            file[44..52].chunks(2).map(|it| i16::from_le_bytes([it[0], it[1]])).collect();
        assert_eq!(samples, [0, 32_767, -32_767, 16_384]);
    }

    #[test]
    fn writes_a_time_for_people() {
        assert_eq!(
            [0.0, 0.966, 64.25, 3600.0].map(time),
            ["0:00.00", "0:00.96", "1:04.25", "60:00.00"]
        );
    }
}
