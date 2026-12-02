use serde_json::json;

use super::*;

#[test]
fn a_property_may_carry_its_question_and_take_text() {
    let form: ElicitationForm = serde_json::from_value(json!({
        "properties": {
            "answer1": {
                "type": "string",
                "title": "Which database should I use?",
                "oneOf": [{ "const": "1", "title": "Postgres" }],
                "takesText": true
            },
            "answer2": { "type": "string", "title": "What should the table be called?" }
        }
    }))
    .unwrap();

    let choice = form.properties["answer1"].as_ref().unwrap();
    let text = form.properties["answer2"].as_ref().unwrap();
    assert_eq!(
        choice.title.as_deref(),
        Some("Which database should I use?")
    );
    assert!(choice.takes_text);
    assert_eq!(
        (&text.titled, &text.untitled, text.takes_text),
        (&None, &None, false)
    );
}
