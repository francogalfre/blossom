#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Kept,
    Removed,
    Added,
}

pub fn steps(before: &[&str], after: &[&str]) -> Vec<Step> {
    let prefix = before
        .iter()
        .zip(after)
        .take_while(|(old, new)| old == new)
        .count();
    let suffix = before[prefix..]
        .iter()
        .rev()
        .zip(after[prefix..].iter().rev())
        .take_while(|(old, new)| old == new)
        .count();
    let middle_before = &before[prefix..before.len() - suffix];
    let middle_after = &after[prefix..after.len() - suffix];

    let mut steps = vec![Step::Kept; prefix];
    steps.extend(middle(middle_before, middle_after));
    steps.extend(std::iter::repeat_n(Step::Kept, suffix));
    steps
}

fn middle(before: &[&str], after: &[&str]) -> Vec<Step> {
    let width = after.len() + 1;
    let mut common = vec![0_usize; (before.len() + 1) * width];
    for old in (0..before.len()).rev() {
        for new in (0..after.len()).rev() {
            common[old * width + new] = if before[old] == after[new] {
                common[(old + 1) * width + new + 1] + 1
            } else {
                common[(old + 1) * width + new].max(common[old * width + new + 1])
            };
        }
    }

    let mut steps = Vec::with_capacity(before.len() + after.len());
    let (mut old, mut new) = (0, 0);
    while old < before.len() || new < after.len() {
        if old < before.len() && new < after.len() && before[old] == after[new] {
            steps.push(Step::Kept);
            old += 1;
            new += 1;
        } else if new == after.len()
            || (old < before.len()
                && common[(old + 1) * width + new] >= common[old * width + new + 1])
        {
            steps.push(Step::Removed);
            old += 1;
        } else {
            steps.push(Step::Added);
            new += 1;
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_lines_are_kept_and_the_others_removed_before_they_are_added() {
        assert_eq!(
            steps(&["a", "b", "c"], &["a", "x", "c"]),
            [Step::Kept, Step::Removed, Step::Added, Step::Kept]
        );
    }

    #[test]
    fn the_longest_run_in_common_is_kept() {
        assert_eq!(
            steps(&["a", "b", "c", "d"], &["b", "c", "d", "e"]),
            [
                Step::Removed,
                Step::Kept,
                Step::Kept,
                Step::Kept,
                Step::Added
            ]
        );
    }

    #[test]
    fn nothing_before_is_all_added_and_nothing_after_is_all_removed() {
        assert_eq!(steps(&[], &["a", "b"]), [Step::Added, Step::Added]);
        assert_eq!(steps(&["a", "b"], &[]), [Step::Removed, Step::Removed]);
    }
}
