//! Which lines of a program can be folded away.

use std::ops::Range;

use super::{Part, line_at, pairs, starts};

/// The lines that can be folded: the one that stays, and the last one that goes. What is in
/// brackets can be, and so can a comment of some lines. The line that closes a bracket stays.
pub fn folds(text: &str, parts: &[(Range<usize>, Part)]) -> Vec<[usize; 2]> {
    let starts = starts(text);
    let line = |at: usize| line_at(&starts, at);
    let mut all: Vec<[usize; 2]> = pairs(text, parts)
        .iter()
        .map(|it| [line(it.open), line(it.close).saturating_sub(1)])
        .collect();
    let comments = parts.iter().filter(|it| it.1 == Part::Comment).map(|it| &it.0);
    all.extend(comments.filter_map(|it| {
        let first = line(it.start);
        // One that begins behind some code is about that line, and stays.
        let is_own = text[starts[first]..it.start].trim().is_empty();
        is_own.then(|| [first, line(it.end)])
    }));
    all.retain(|[first, last]| last > first);
    // There is one for a line, which is the one that hides the most.
    all.sort_unstable_by_key(|[first, last]| (*first, std::cmp::Reverse(*last)));
    all.dedup_by_key(|it| it[0]);
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::parts;

    #[test]
    fn what_is_in_brackets_can_be_folded() {
        let text = "// one\n// two\nclass A { // x\n  b() {\n    c({\n      d: 1,\n    });\n  }\n}\nlet e = [1,\n 2];\nf();";
        assert_eq!(folds(text, &parts(text)), [[0, 1], [2, 7], [3, 6], [4, 5]]);
        assert_eq!(folds("{\n  \"a\": [\n    1\n  ]\n}", &[]), [[0, 3], [1, 2]]);
        assert!(folds("{ a }", &[]).is_empty());
    }
}
