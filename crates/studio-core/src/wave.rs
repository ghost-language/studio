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
    fn writes_a_time_for_people() {
        assert_eq!(
            [0.0, 0.966, 64.25, 3600.0].map(time),
            ["0:00.00", "0:00.96", "1:04.25", "60:00.00"]
        );
    }
}
