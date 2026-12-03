use blossom_application::worktree::WorktreeName;

#[derive(uniffi::Record)]
pub struct WorktreeNaming {
    pub name: String,
    pub branch: String,
}

#[uniffi::export]
pub fn worktree_naming(prompt: String, typed: String) -> Option<WorktreeNaming> {
    let name = if typed.trim().is_empty() {
        Some(WorktreeName::proposed(&prompt))
    } else {
        WorktreeName::of(&typed)
    };
    name.map(|name| WorktreeNaming {
        name: name.text().to_owned(),
        branch: name.branch(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(prompt: &str, typed: &str) -> Option<(String, String)> {
        worktree_naming(prompt.to_owned(), typed.to_owned())
            .map(|naming| (naming.name, naming.branch))
    }

    #[test]
    fn the_name_shown_is_the_one_typed_made_plain_or_the_one_the_prompt_proposes() {
        assert_eq!(
            named("Fix the tests", "   "),
            Some((
                "fix-the-tests".to_owned(),
                "blossom/fix-the-tests".to_owned()
            ))
        );
        assert_eq!(
            named("Fix the tests", "--Release Notes").map(|(name, _)| name),
            Some("release-notes".to_owned())
        );
        assert_eq!(named("", "日本"), None);
    }
}
