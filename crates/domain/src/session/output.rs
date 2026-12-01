use std::iter::Peekable;
use std::str::Chars;

use crate::text::{hides_or_reorders, is_blank};

const KEPT_LINE_COUNT: usize = 12;
const LONGEST_LINE: usize = 240;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Output {
    lines: Vec<String>,
    unfinished: String,
    unfinished_length: usize,
    has_held_carriage_return: bool,
}

impl Output {
    pub fn print(&mut self, text: &str, is_cut: bool) {
        if text.is_empty() && !is_cut {
            return;
        }
        let mut characters = text.chars().peekable();
        if std::mem::take(&mut self.has_held_carriage_return)
            && (is_cut || characters.peek() != Some(&'\n'))
        {
            self.empty_the_unfinished_line();
        }
        if is_cut {
            self.finish_the_line();
            characters.by_ref().find(|character| *character == '\n');
        }
        while let Some(character) = characters.next() {
            match character {
                '\n' => self.finish_the_line(),
                '\r' => self.return_carriage(&mut characters),
                _ => self.add(character),
            }
        }
    }

    pub fn lines(&self) -> Vec<String> {
        let unfinished = Some(&self.unfinished).filter(|line| !is_blank(line));
        self.lines.iter().chain(unfinished).cloned().collect()
    }

    fn return_carriage(&mut self, characters: &mut Peekable<Chars>) {
        match characters.peek() {
            Some('\n') => {}
            Some(_) => self.empty_the_unfinished_line(),
            None => self.has_held_carriage_return = true,
        }
    }

    fn add(&mut self, character: char) {
        if hides_or_reorders(character) || self.unfinished_length == LONGEST_LINE {
            return;
        }
        self.unfinished.push(character);
        self.unfinished_length += 1;
    }

    fn finish_the_line(&mut self) {
        let line = std::mem::take(&mut self.unfinished);
        self.unfinished_length = 0;
        if is_blank(&line) {
            return;
        }
        self.lines.push(line.trim_end().to_owned());
        if self.lines.len() > KEPT_LINE_COUNT {
            self.lines.remove(0);
        }
    }

    fn empty_the_unfinished_line(&mut self) {
        self.unfinished.clear();
        self.unfinished_length = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_completed_by_a_second_text_is_one_line() {
        let output = printed(&["running 62 ", "tests\nok\n"]);

        assert_eq!(output.lines(), ["running 62 tests", "ok"]);
    }

    #[test]
    fn the_unfinished_line_is_drawn_last_and_a_blank_one_is_not() {
        assert_eq!(printed(&["one\ntwo"]).lines(), ["one", "two"]);
        assert_eq!(printed(&["one\n \u{200B}"]).lines(), ["one"]);
    }

    #[test]
    fn a_carriage_return_redraws_the_line_and_one_before_a_line_feed_ends_it() {
        assert_eq!(printed(&["10%\r50%\r100%\n"]).lines(), ["100%"]);
        assert_eq!(
            printed(&["first\r\nsecond\r\n"]).lines(),
            ["first", "second"]
        );
    }

    #[test]
    fn a_carriage_return_and_a_line_feed_split_across_two_texts_still_end_the_line() {
        assert_eq!(
            printed(&["first\r", "\nsecond\n"]).lines(),
            ["first", "second"]
        );
        assert_eq!(printed(&["10%\r", "50%"]).lines(), ["50%"]);
    }

    #[test]
    fn only_the_last_twelve_finished_lines_are_kept() {
        let text: String = (1..=20).map(|number| format!("line {number}\n")).collect();
        let lines = printed(&[&text, "tail"]).lines();

        assert_eq!(lines.len(), KEPT_LINE_COUNT + 1);
        assert_eq!(lines.first().map(String::as_str), Some("line 9"));
        assert_eq!(lines.last().map(String::as_str), Some("tail"));
    }

    #[test]
    fn blank_lines_are_dropped_and_indentation_stays() {
        let output = printed(&["fn main() {\n\n   \n    run();   \n}\n"]);

        assert_eq!(output.lines(), ["fn main() {", "    run();", "}"]);
    }

    #[test]
    fn a_line_keeps_its_first_two_hundred_and_forty_characters_without_a_mark() {
        let long = "é".repeat(LONGEST_LINE * 100);
        let lines = printed(&[&long, "more\nnext\n"]).lines();

        assert_eq!(lines, ["é".repeat(LONGEST_LINE), "next".to_owned()]);
    }

    #[test]
    fn what_hides_or_reorders_text_is_dropped_as_it_arrives() {
        let output = printed(&["safe\u{202E}txt.exe\u{2066}\n"]);

        assert_eq!(output.lines(), ["safetxt.exe"]);
    }

    #[test]
    fn a_cut_text_finishes_the_line_and_drops_its_own_first_half_line() {
        let mut output = printed(&["before"]);
        output.print("lf of a line\nwhole\npart", true);

        assert_eq!(output.lines(), ["before", "whole", "part"]);
    }

    #[test]
    fn an_empty_text_keeps_the_carriage_return_it_follows() {
        assert_eq!(printed(&["done\r", "", "\n"]).lines(), ["done"]);
    }

    #[test]
    fn a_carriage_return_held_before_a_cut_text_empties_the_line() {
        let mut output = printed(&["10%\r"]);
        output.print("\nwhole\n", true);

        assert_eq!(output.lines(), ["whole"]);
    }

    fn printed(texts: &[&str]) -> Output {
        let mut output = Output::default();
        for text in texts {
            output.print(text, false);
        }
        output
    }
}
