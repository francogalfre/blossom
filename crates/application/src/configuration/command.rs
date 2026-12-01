#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterCommand {
    pub program: String,
    pub arguments: Vec<String>,
}

impl AdapterCommand {
    pub fn parse(line: &str) -> Option<Self> {
        let mut words = words(line).into_iter();
        let program = words.next().filter(|program| !program.is_empty())?;
        Some(Self {
            program,
            arguments: words.collect(),
        })
    }

    pub fn line(&self) -> String {
        std::iter::once(&self.program)
            .chain(&self.arguments)
            .map(|word| quoted(word))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quote: Option<char> = None;
    for character in line.chars() {
        match quote {
            Some(open) if character == open => quote = None,
            Some(_) => word.get_or_insert_default().push(character),
            None if character == '"' || character == '\'' => {
                quote = Some(character);
                word.get_or_insert_default();
            }
            None if character.is_whitespace() => words.extend(word.take()),
            None => word.get_or_insert_default().push(character),
        }
    }
    words.extend(word);
    words
}

fn quoted(word: &str) -> String {
    let is_read_apart = |character: char| character.is_whitespace() || "\"'".contains(character);
    let needs_quotes = word.is_empty() || word.contains(is_read_apart);
    match (needs_quotes, word.contains('"')) {
        (false, _) => word.to_owned(),
        (true, false) => format!("\"{word}\""),
        (true, true) => format!("'{word}'"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_a_program_and_its_arguments() {
        assert_eq!(
            AdapterCommand::parse("  bun run   source/main.ts "),
            Some(command("bun", &["run", "source/main.ts"]))
        );
    }

    #[test]
    fn quotes_keep_the_spaces_of_one_word() {
        assert_eq!(
            AdapterCommand::parse(r#""/Users/you/My Tools/bun" run 'my adapter.ts' """#),
            Some(command(
                "/Users/you/My Tools/bun",
                &["run", "my adapter.ts", ""]
            ))
        );
    }

    #[test]
    fn a_quote_that_is_never_closed_takes_the_rest_of_the_line() {
        assert_eq!(
            AdapterCommand::parse(r#"bun "run it"#),
            Some(command("bun", &["run it"]))
        );
    }

    #[test]
    fn a_line_without_a_program_is_no_command() {
        assert_eq!(AdapterCommand::parse(""), None);
        assert_eq!(AdapterCommand::parse("  \t "), None);
        assert_eq!(AdapterCommand::parse("'' run"), None);
    }

    #[test]
    fn the_line_of_a_command_reads_back_unless_a_word_has_both_kinds_of_quote() {
        for command in [
            command("bun", &["run", "source/main.ts"]),
            command("/Users/you/My Tools/bun", &["my adapter.ts", ""]),
            command("say", &[r#"a "quoted" word"#, "it's"]),
            command("run", &[r#"--configuration={"port":1}"#]),
        ] {
            assert_eq!(AdapterCommand::parse(&command.line()), Some(command));
        }
        assert_eq!(
            command("/My Tools/bun", &["run"]).line(),
            r#""/My Tools/bun" run"#
        );
    }

    fn command(program: &str, arguments: &[&str]) -> AdapterCommand {
        AdapterCommand {
            program: program.to_owned(),
            arguments: arguments.iter().map(|&word| word.to_owned()).collect(),
        }
    }
}
