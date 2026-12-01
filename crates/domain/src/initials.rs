const MAXIMUM_INITIAL_COUNT: usize = 2;

pub fn of(display_name: &str) -> String {
    display_name
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(MAXIMUM_INITIAL_COUNT)
        .flat_map(char::to_uppercase)
        .collect()
}
