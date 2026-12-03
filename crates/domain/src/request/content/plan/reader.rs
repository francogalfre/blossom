use super::inline::spans_of;
use super::table;
use super::{BlockKind, ItemMarker, PlanBlock};

const MOST_HEADING_LEVEL: usize = 6;
const LEAST_FENCE: usize = 3;
const LONGEST_ORDINAL: usize = 9;

pub fn blocks_of(markdown: &str) -> Vec<PlanBlock> {
    let lines: Vec<(bool, &str)> = markdown.lines().map(unquoted).collect();
    let mut reader = Reader::default();
    let mut index = 0;
    while index < lines.len() {
        index = reader.read(&lines, index);
    }
    reader.flush();
    reader.close_fence();
    reader.blocks
}

#[derive(Default)]
struct Reader {
    blocks: Vec<PlanBlock>,
    open: Option<(BlockKind, String, bool)>,
    fence: Option<Fence>,
    item_indents: Vec<usize>,
}

struct Fence {
    character: char,
    length: usize,
    indent: usize,
    lines: Vec<String>,
    is_quoted: bool,
}

impl Reader {
    fn read(&mut self, lines: &[(bool, &str)], index: usize) -> usize {
        let (is_quoted, line) = lines[index];
        let indent = indentation_of(line);
        let content = line.trim_start();
        if let Some(fence) = &mut self.fence {
            if closes(fence, content) {
                self.close_fence();
            } else {
                fence.lines.push(without_indent(line, fence.indent));
            }
            return index + 1;
        }
        if content.trim().is_empty() {
            self.flush();
            return index + 1;
        }
        if let Some((character, length)) = opening_fence(content) {
            self.start_block();
            self.fence = Some(Fence {
                character,
                length,
                indent,
                lines: Vec::new(),
                is_quoted,
            });
            return index + 1;
        }
        if let Some((level, text)) = heading_of(content) {
            self.start_block();
            self.push(
                BlockKind::Heading {
                    level,
                    spans: spans_of(text),
                },
                is_quoted,
            );
            return index + 1;
        }
        if is_rule(content) {
            self.start_block();
            self.push(BlockKind::Rule, is_quoted);
            return index + 1;
        }
        if let Some(next) = self.table_at(lines, index) {
            return next;
        }
        if let Some((marker, text)) = item_of(content) {
            self.flush();
            let depth = self.depth_of(indent);
            let kind = BlockKind::Item {
                depth,
                marker,
                spans: Vec::new(),
            };
            self.open = Some((kind, text.trim().to_owned(), is_quoted));
            return index + 1;
        }
        match &mut self.open {
            Some((_, text, _)) => {
                text.push(' ');
                text.push_str(content.trim());
            }
            None => {
                self.item_indents.clear();
                self.open = Some((
                    BlockKind::Paragraph(Vec::new()),
                    content.trim().to_owned(),
                    is_quoted,
                ));
            }
        }
        index + 1
    }

    fn table_at(&mut self, lines: &[(bool, &str)], index: usize) -> Option<usize> {
        let (is_quoted, header) = lines[index];
        let separator = lines.get(index + 1)?;
        let is_table =
            header.contains('|') && separator.0 == is_quoted && table::is_separator(separator.1);
        if !is_table {
            return None;
        }
        self.start_block();
        let width = table::width_of(header);
        let mut rows = vec![table::row_of(header, width)];
        let mut next = index + 2;
        while let Some((row_is_quoted, row)) = lines.get(next) {
            if *row_is_quoted != is_quoted || row.trim().is_empty() || !row.contains('|') {
                break;
            }
            rows.push(table::row_of(row, width));
            next += 1;
        }
        self.push(BlockKind::Table(rows), is_quoted);
        Some(next)
    }

    fn depth_of(&mut self, indent: usize) -> usize {
        while self.item_indents.last().is_some_and(|last| *last > indent) {
            self.item_indents.pop();
        }
        if self.item_indents.last() != Some(&indent) {
            self.item_indents.push(indent);
        }
        self.item_indents.len() - 1
    }

    fn start_block(&mut self) {
        self.flush();
        self.item_indents.clear();
    }

    fn flush(&mut self) {
        let Some((kind, text, is_quoted)) = self.open.take() else {
            return;
        };
        let spans = spans_of(&text);
        let kind = match kind {
            BlockKind::Item { depth, marker, .. } => BlockKind::Item {
                depth,
                marker,
                spans,
            },
            _ => BlockKind::Paragraph(spans),
        };
        self.push(kind, is_quoted);
    }

    fn close_fence(&mut self) {
        if let Some(fence) = self.fence.take() {
            self.push(BlockKind::Code(fence.lines.join("\n")), fence.is_quoted);
        }
    }

    fn push(&mut self, kind: BlockKind, is_quoted: bool) {
        self.blocks.push(PlanBlock { kind, is_quoted });
    }
}

fn unquoted(line: &str) -> (bool, &str) {
    let mut rest = line;
    let mut is_quoted = false;
    while indentation_of(rest) < 4
        && let Some(inner) = rest.trim_start().strip_prefix('>')
    {
        is_quoted = true;
        rest = inner.strip_prefix(' ').unwrap_or(inner);
    }
    (is_quoted, rest)
}

fn indentation_of(line: &str) -> usize {
    line.chars()
        .take_while(|character| *character == ' ' || *character == '\t')
        .map(|character| if character == '\t' { 4 } else { 1 })
        .sum()
}

fn without_indent(line: &str, indent: usize) -> String {
    let removable = line
        .char_indices()
        .take_while(|(position, character)| *position < indent && *character == ' ')
        .count();
    line[removable..].to_owned()
}

fn opening_fence(content: &str) -> Option<(char, usize)> {
    let character = content
        .chars()
        .next()
        .filter(|first| *first == '`' || *first == '~')?;
    let length = content
        .chars()
        .take_while(|found| *found == character)
        .count();
    let information = &content[length..];
    let is_fence = length >= LEAST_FENCE && (character == '~' || !information.contains('`'));
    is_fence.then_some((character, length))
}

fn closes(fence: &Fence, content: &str) -> bool {
    let length = content
        .chars()
        .take_while(|found| *found == fence.character)
        .count();
    length >= fence.length && content[length..].trim().is_empty()
}

fn heading_of(content: &str) -> Option<(usize, &str)> {
    let level = content
        .chars()
        .take_while(|character| *character == '#')
        .count();
    let rest = &content[level..];
    let is_heading = (1..=MOST_HEADING_LEVEL).contains(&level)
        && (rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t'));
    if !is_heading {
        return None;
    }
    let text = rest.trim();
    let closed = text.trim_end_matches('#');
    let text = if closed.is_empty() || closed.ends_with(' ') {
        closed.trim_end()
    } else {
        text
    };
    Some((level, text))
}

fn is_rule(content: &str) -> bool {
    let marks: Vec<char> = content
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    marks.len() >= LEAST_FENCE
        && matches!(marks[0], '-' | '*' | '_')
        && marks.iter().all(|mark| *mark == marks[0])
}

fn item_of(content: &str) -> Option<(ItemMarker, &str)> {
    let (marker, rest) = bullet_of(content).or_else(|| ordinal_of(content))?;
    if marker != ItemMarker::Bullet {
        return Some((marker, rest));
    }
    let task = [("[ ]", false), ("[x]", true), ("[X]", true)]
        .into_iter()
        .find_map(|(box_text, is_done)| {
            let after = rest.strip_prefix(box_text)?;
            (after.is_empty() || after.starts_with(' ')).then_some((is_done, after))
        });
    Some(match task {
        Some((is_done, after)) => (ItemMarker::Task { is_done }, after),
        None => (marker, rest),
    })
}

fn bullet_of(content: &str) -> Option<(ItemMarker, &str)> {
    let rest = content
        .strip_prefix('-')
        .or_else(|| content.strip_prefix('*'))
        .or_else(|| content.strip_prefix('+'))?;
    marked(ItemMarker::Bullet, rest)
}

fn ordinal_of(content: &str) -> Option<(ItemMarker, &str)> {
    let digits = content.chars().take_while(char::is_ascii_digit).count();
    if !(1..=LONGEST_ORDINAL).contains(&digits) {
        return None;
    }
    let rest = content[digits..]
        .strip_prefix('.')
        .or_else(|| content[digits..].strip_prefix(')'))?;
    let number = content[..digits].parse().ok()?;
    marked(ItemMarker::Ordered(number), rest)
}

fn marked(marker: ItemMarker, rest: &str) -> Option<(ItemMarker, &str)> {
    if rest.is_empty() {
        return Some((marker, rest));
    }
    let text = rest.strip_prefix(' ').or_else(|| rest.strip_prefix('\t'))?;
    Some((marker, text))
}
