//! What has to be known of a page of Markdown beside what its parser tells.

/// A picture in a table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pictured {
    /// What is written in place of it where it can't be shown.
    pub words: String,
    /// Where it is.
    pub link: String,
    /// How many cells its row has.
    pub columns: usize,
}

/// The pictures that are in tables. Those outside of one aren't here.
pub fn pictures_in_tables(page: &str) -> Vec<Pictured> {
    let rows = page.lines().map(str::trim).filter(|line| line.starts_with('|'));
    rows.flat_map(|row| {
        let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
        let columns = cells.len();
        cells.into_iter().filter_map(move |cell| {
            let (words, link) = cell.strip_prefix("![")?.strip_suffix(')')?.split_once("](")?;
            // A title can follow the link.
            let link = link.split_whitespace().next()?.to_owned();
            Some(Pictured { words: words.to_owned(), link, columns })
        })
    })
    .collect()
}

/// A heading of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    /// Where its line begins, in bytes.
    pub at: usize,
    /// How many others it can be in: 0 for the title of the page.
    pub depth: usize,
    /// What it says, without the marks around it.
    pub words: String,
}

/// The headings of a page, in order. A line in some code that looks like one isn't.
pub fn headings(page: &str) -> Vec<Heading> {
    let (mut found, mut at, mut fence) = (Vec::new(), 0, None);
    for line in page.split_inclusive('\n') {
        let (from, words) = (at, line.trim());
        at += line.len();
        let mark = ["```", "~~~"].into_iter().find(|it| words.starts_with(it));
        match (fence, mark) {
            (None, Some(mark)) => fence = Some(mark),
            (Some(open), Some(mark)) if open == mark => fence = None,
            _ => {}
        }
        if fence.is_some() || line.starts_with("    ") {
            continue;
        }
        let rest = words.trim_start_matches('#');
        let depth = words.len() - rest.len();
        if (1..=6).contains(&depth) && rest.starts_with(' ') {
            let words = rest.trim().trim_end_matches('#').trim().replace(['`', '*'], "");
            found.push(Heading { at: from, depth: depth - 1, words });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_headings_and_not_what_only_looks_like_one() {
        let page = "# The `game`\n\nIt.\n```sh\n# no\n```\n## How *it* goes ##\n#no\n    # no\n";
        let found = headings(page);
        let found: Vec<_> = found.iter().map(|it| (it.at, it.depth, &*it.words)).collect();
        assert_eq!(found, [(0, 0, "The game"), (33, 1, "How it goes")]);
        assert!(page[33..].starts_with("## How"));
    }

    #[test]
    fn finds_pictures_that_have_a_cell_of_a_table_to_themselves() {
        let page = "![Alone](alone.png)\n\n| | |\n| --- | --- |\n| ![One](a/1.png) | ![Two](2.png \"Two\") |\n| a ![Three](3.png) | |\n";
        let pictured = |words: &str, link: &str| Pictured {
            words: words.to_owned(),
            link: link.to_owned(),
            columns: 2,
        };
        assert_eq!(
            pictures_in_tables(page),
            [pictured("One", "a/1.png"), pictured("Two", "2.png")]
        );
    }
}
