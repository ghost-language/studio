//! Finds things by what is typed of their names.

/// How well something fits what is typed, the lower the better, or nothing if it doesn't.
/// It fits if every word of what is typed is in its name or in what else there is to know of
/// it, such as the folder it is in. A path is as good as its words.
pub fn rank(typed: &str, name: &str, more: &str) -> Option<u8> {
    let (typed, name) = (typed.trim().to_lowercase(), name.to_lowercase());
    let whole = format!("{} {name}", more.to_lowercase());
    if !typed.split([' ', '/']).all(|word| whole.contains(word)) {
        return None;
    }
    let starts = |at: usize| name[..at].chars().next_back().is_none_or(|it| !it.is_alphanumeric());
    Some(if name.starts_with(&typed) {
        0
    } else if name.match_indices(&typed).any(|(at, _)| starts(at)) {
        1
    } else if name.contains(&typed) {
        2
    } else {
        3
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_what_begins_so_before_what_only_has_it() {
        let file = |typed, name| rank(typed, name, "resources/art");
        assert_eq!(file("her", "hero.png"), Some(0));
        assert_eq!(file("HER", "red-hero.png"), Some(1));
        assert_eq!(file("ero", "hero.png"), Some(2));
        assert_eq!(file("hero art", "hero.png"), Some(3));
        assert_eq!(file("art/hero.png", "hero.png"), Some(3));
        assert_eq!(file("sound/hero.png", "hero.png"), None);
        assert_eq!(file("boss", "hero.png"), None);
        assert_eq!(file("  ", "hero.png"), Some(0));
        assert_eq!(file("é", "café.gs"), Some(2));
    }
}
