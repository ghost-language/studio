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

#[cfg(test)]
mod tests {
    use super::*;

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
