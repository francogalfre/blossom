const STEPS_IN_ONE_UNIT: f64 = 10.0;

pub(super) fn drawing(data: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut number = String::new();
    let mut previous = ' ';
    for character in data.chars() {
        let continues_the_number = character.is_ascii_digit()
            || (character == '.' && !number.contains('.') && !number.contains(['e', 'E']))
            || ((character == '-' || character == '+') && matches!(previous, 'e' | 'E'))
            || (matches!(character, 'e' | 'E') && !number.is_empty());
        let starts_a_number =
            character.is_ascii_digit() || character == '.' || character == '-' || character == '+';
        if continues_the_number && !number.is_empty() {
            number.push(character);
        } else {
            push_rounded(&mut number, &mut tokens);
            if starts_a_number {
                number.push(character);
            } else if character == 'Z' {
                tokens.push("z".to_owned());
            } else if character.is_ascii_alphabetic() {
                tokens.push(character.to_string());
            }
        }
        previous = character;
    }
    push_rounded(&mut number, &mut tokens);
    tokens
}

fn push_rounded(number: &mut String, tokens: &mut Vec<String>) {
    if number.is_empty() {
        return;
    }
    let rounded = number
        .parse::<f64>()
        .map(|value| (value * STEPS_IN_ONE_UNIT).round() / STEPS_IN_ONE_UNIT)
        .map(|value| if value == 0.0 { 0.0 } else { value });
    tokens.push(rounded.map_or_else(|_| number.clone(), |value| value.to_string()));
    number.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_shape_written_with_other_spacing_and_noise_draws_the_same() {
        let shape = drawing("M2 2h20v20H2z");

        for same in [
            "M 2,2 h 20 v 20 H 2 Z",
            "M2.00 2h20.0v20H2z",
            "M2.004 1.998h+20v20H2z",
        ] {
            assert_eq!(drawing(same), shape, "{same:?}");
        }
        assert_ne!(drawing("M3 2h20v20H2z"), shape);
    }

    #[test]
    fn numbers_written_together_are_read_apart() {
        assert_eq!(drawing("M1-2.5.5e1"), ["M", "1", "-2.5", "5"]);
    }
}
