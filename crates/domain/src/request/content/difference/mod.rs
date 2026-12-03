mod line;
mod matching;

pub use line::ChangedLine;
use matching::Step;

pub const CONTEXT_LINES: usize = 3;
const LEAST_FOLDED_LINES: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    pub lines: Vec<ChangedLine>,
    pub added_count: usize,
    pub removed_count: usize,
}

impl Difference {
    pub fn between(before: Option<&str>, after: &str) -> Self {
        let before_lines: Vec<&str> = before
            .map(|text| text.lines().collect())
            .unwrap_or_default();
        let after_lines: Vec<&str> = after.lines().collect();
        let steps = matching::steps(&before_lines, &after_lines);

        let (mut old, mut new) = (0, 0);
        let mut changed = Vec::with_capacity(steps.len());
        for step in &steps {
            changed.push(match step {
                Step::Kept => {
                    old += 1;
                    new += 1;
                    ChangedLine::Kept(after_lines[new - 1].to_owned())
                }
                Step::Removed => {
                    old += 1;
                    ChangedLine::Removed(before_lines[old - 1].to_owned())
                }
                Step::Added => {
                    new += 1;
                    ChangedLine::Added(after_lines[new - 1].to_owned())
                }
            });
        }

        Self {
            added_count: steps.iter().filter(|step| **step == Step::Added).count(),
            removed_count: steps.iter().filter(|step| **step == Step::Removed).count(),
            lines: folded(changed, &steps),
        }
    }
}

fn folded(lines: Vec<ChangedLine>, steps: &[Step]) -> Vec<ChangedLine> {
    let is_near_a_change = |index: usize| {
        let first = index.saturating_sub(CONTEXT_LINES);
        let last = (index + CONTEXT_LINES).min(steps.len() - 1);
        steps[first..=last].iter().any(|step| *step != Step::Kept)
    };
    let mut kept = Vec::with_capacity(lines.len());
    let mut hidden = Vec::new();
    for (index, line) in lines.into_iter().enumerate() {
        if steps[index] == Step::Kept && !is_near_a_change(index) {
            hidden.push(line);
            continue;
        }
        fold_into(&mut kept, &mut hidden);
        kept.push(line);
    }
    fold_into(&mut kept, &mut hidden);
    kept
}

fn fold_into(kept: &mut Vec<ChangedLine>, hidden: &mut Vec<ChangedLine>) {
    if hidden.len() >= LEAST_FOLDED_LINES {
        kept.push(ChangedLine::Folded(hidden.len()));
        hidden.clear();
    } else {
        kept.append(hidden);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_file_is_all_added() {
        let difference = Difference::between(None, "one\ntwo\n");

        assert_eq!(
            difference.lines,
            [
                ChangedLine::Added("one".to_owned()),
                ChangedLine::Added("two".to_owned())
            ]
        );
        assert_eq!((difference.added_count, difference.removed_count), (2, 0));
    }

    #[test]
    fn a_change_keeps_three_lines_around_it_and_folds_the_rest() {
        let before: Vec<String> = (1..=20).map(|line| format!("line {line}")).collect();
        let mut after = before.clone();
        after[9] = "changed".to_owned();

        let difference = Difference::between(Some(&before.join("\n")), &after.join("\n"));

        let kept = |line: usize| ChangedLine::Kept(format!("line {line}"));
        assert_eq!(
            difference.lines,
            [
                ChangedLine::Folded(6),
                kept(7),
                kept(8),
                kept(9),
                ChangedLine::Removed("line 10".to_owned()),
                ChangedLine::Added("changed".to_owned()),
                kept(11),
                kept(12),
                kept(13),
                ChangedLine::Folded(7),
            ]
        );
        assert_eq!((difference.added_count, difference.removed_count), (1, 1));
    }

    #[test]
    fn one_line_between_two_contexts_is_shown_and_not_folded() {
        let before: Vec<String> = (1..=9).map(|line| format!("line {line}")).collect();
        let mut after = before.clone();
        after[0] = "first".to_owned();
        after[8] = "last".to_owned();

        let difference = Difference::between(Some(&before.join("\n")), &after.join("\n"));

        assert!(
            !difference
                .lines
                .iter()
                .any(|line| matches!(line, ChangedLine::Folded(_)))
        );
        assert_eq!(difference.lines.len(), 11);
    }

    #[test]
    fn the_same_text_is_one_fold() {
        let difference = Difference::between(Some("a\nb\nc"), "a\nb\nc");

        assert_eq!(difference.lines, [ChangedLine::Folded(3)]);
        assert_eq!((difference.added_count, difference.removed_count), (0, 0));
    }
}
