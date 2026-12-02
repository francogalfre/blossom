use super::Span;
use super::inline::spans_of;

pub fn is_separator(line: &str) -> bool {
    let cells = cells_of(line);
    !cells.is_empty()
        && cells.iter().all(|cell| {
            let dashes = cell.trim_start_matches(':').trim_end_matches(':');
            !dashes.is_empty() && dashes.chars().all(|character| character == '-')
        })
}

pub fn row_of(line: &str, width: usize) -> Vec<Vec<Span>> {
    let mut cells: Vec<Vec<Span>> = cells_of(line).iter().map(|cell| spans_of(cell)).collect();
    cells.resize(width, Vec::new());
    cells
}

pub fn width_of(line: &str) -> usize {
    cells_of(line).len()
}

fn cells_of(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    let trimmed = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let trimmed = match trimmed.strip_suffix('|') {
        Some(inner) if !inner.ends_with('\\') => inner,
        _ => trimmed,
    };
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut characters = trimmed.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '\\' if characters.peek() == Some(&'|') => {
                cell.push('|');
                characters.next();
            }
            '|' => cells.push(std::mem::take(&mut cell)),
            _ => cell.push(character),
        }
    }
    cells.push(cell);
    cells
        .into_iter()
        .map(|cell| cell.trim().to_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_separator_has_only_dashes_and_colons_in_its_cells() {
        assert!(is_separator("|---|:---:|--:|"));
        assert!(is_separator("--- | ---"));
        assert!(!is_separator("| a | b |"));
        assert!(!is_separator("| |"));
    }

    #[test]
    fn a_row_has_as_many_cells_as_the_header() {
        let row = row_of(r"| a \| b | c | d |", 2);

        assert_eq!(row.len(), 2);
        assert_eq!(row[0], spans_of("a | b"));
        assert_eq!(row_of("| a |", 3)[2], Vec::new());
    }
}
