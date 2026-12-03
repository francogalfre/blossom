use blossom_domain::request::Request;

use crate::preferences::Preferences;

pub(crate) fn as_the_preferences_allow(preferences: &Preferences, request: Request) -> Request {
    if preferences.shows_what_requests_would_do {
        request
    } else {
        request.without_content()
    }
}

#[cfg(test)]
mod tests {
    use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
    use blossom_domain::request::{
        Answer, ContentBody, Description, FileChange, OptionIdentifier, PermissionOption,
        PermissionOptionKind, PermissionRequest, Question, QuestionOption, QuestionRequest,
        RequestContent, RequestIdentifier, RequestKind,
    };
    use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus};
    use blossom_domain::time::EpochMilliseconds;

    use super::*;
    use crate::command::CommandSearch;
    use crate::diagnostic::{DiagnosticContext, diagnostic};
    use crate::event::Event;
    use crate::intent::Intent;
    use crate::mode::{CommandBar, Inbox, Peek, SessionDetail, ShownRequest};
    use crate::outcome::{Outcome, outcomes};
    use crate::preferences::PreferenceChange;
    use crate::reducer::reduce;
    use crate::state::NotchState;

    const SECRET: &str = "let token = \"hunter2\";";

    #[test]
    fn what_a_request_would_do_reaches_its_panel_and_its_row_in_the_inbox_and_nothing_else() {
        let asked = apply(Preferences::default(), [edit("edit", "first")]);

        let shown = ShownRequest::project(&asked).expect("the request panel opens by itself");
        let RequestKind::Permission(permission) = &shown.request.kind else {
            panic!("an edit is a permission");
        };
        assert!(format!("{:?}", permission.content).contains("hunter2"));
        assert!(format!("{:?}", Inbox::project(&asked)).contains("hunter2"));
        let elsewhere = format!(
            "{:?} {:?} {:?} {:?} {:?}",
            Peek::project(&asked),
            CommandBar::project(&asked, &CommandSearch::default()),
            SessionDetail::project(&asked, &SessionIdentifier("first".to_owned())),
            asked.toasts,
            shown.request.description(),
        );
        assert!(!elsewhere.contains("hunter2"), "{elsewhere}");
        assert!(!diagnostic(&asked, &context()).contains("hunter2"));
    }

    #[test]
    fn with_the_preference_off_what_a_request_would_do_is_dropped_when_it_arrives() {
        let preferences = Preferences {
            shows_what_requests_would_do: false,
            ..Preferences::default()
        };
        let asked = apply(preferences, [edit("edit", "first")]);

        assert_eq!(asked.requests.len(), 1);
        assert!(!format!("{:?}", asked.requests).contains("hunter2"));
    }

    #[test]
    fn turning_the_preference_off_drops_what_pending_requests_would_do() {
        let asked = apply(Preferences::default(), [edit("edit", "first")]);
        let turned_off = reduce(
            asked,
            Event::IntentReceived(Intent::ChangePreference(
                PreferenceChange::ShowsWhatRequestsWouldDo(false),
            )),
        );

        assert_eq!(turned_off.requests.len(), 1);
        assert!(!format!("{turned_off:?}").contains("hunter2"));
    }

    #[test]
    fn a_resolved_request_leaves_nothing_of_what_it_would_do() {
        let asked = apply(Preferences::default(), [edit("edit", "first")]);
        let resolved = reduce(
            asked,
            Event::IntentReceived(Intent::ResolveRequest {
                request_identifier: RequestIdentifier("edit".to_owned()),
                option_identifier: OptionIdentifier("allow".to_owned()),
            }),
        );

        assert!(resolved.requests.is_empty());
        assert!(!format!("{resolved:?}").contains("hunter2"));
    }

    #[test]
    fn a_note_goes_only_with_an_option_that_takes_one() {
        let asked = apply(Preferences::default(), [edit("edit", "first")]);
        let noted = |option: &str, note: &str| {
            Event::IntentReceived(Intent::ResolveRequestWithNote {
                request_identifier: RequestIdentifier("edit".to_owned()),
                option_identifier: OptionIdentifier(option.to_owned()),
                note: note.to_owned(),
            })
        };

        for ignored in [
            noted("allow", "Go on"),
            noted("reject", " "),
            noted("reject", &"x".repeat(8193)),
        ] {
            let unchanged = reduce(asked.clone(), ignored.clone());
            assert_eq!(unchanged, asked);
            assert!(outcomes(&asked.requests, &ignored, &unchanged).is_empty());
        }

        let note = noted("reject", "Keep the tests in Rust");
        let rejected = reduce(asked.clone(), note.clone());
        assert!(rejected.requests.is_empty());
        assert_eq!(rejected.tap_count, asked.tap_count);
        assert_eq!(
            outcomes(&asked.requests, &note, &rejected),
            [(
                RequestIdentifier("edit".to_owned()),
                Outcome::Noted {
                    option_identifier: OptionIdentifier("reject".to_owned()),
                    note: "Keep the tests in Rust".to_owned(),
                }
            )]
        );
    }

    #[test]
    fn questions_are_answered_together_each_by_an_option_or_by_text_where_it_takes_text() {
        let asked = apply(
            Preferences::default(),
            [Event::RequestRaised(questions("both", "first"))],
        );
        let answering = |answers: Vec<Answer>| {
            Event::IntentReceived(Intent::AnswerQuestions {
                request_identifier: RequestIdentifier("both".to_owned()),
                answers,
            })
        };
        let chosen = Answer::Chosen(OptionIdentifier("2".to_owned()));
        let typed = Answer::Typed("users".to_owned());

        for ignored in [
            answering(vec![chosen.clone()]),
            answering(vec![typed.clone(), typed.clone()]),
            answering(vec![
                chosen.clone(),
                Answer::Chosen(OptionIdentifier("1".to_owned())),
            ]),
            Event::IntentReceived(Intent::ResolveRequest {
                request_identifier: RequestIdentifier("both".to_owned()),
                option_identifier: OptionIdentifier("2".to_owned()),
            }),
        ] {
            let unchanged = reduce(asked.clone(), ignored.clone());
            assert_eq!(unchanged, asked);
        }

        let answer = answering(vec![chosen.clone(), typed.clone()]);
        let answered = reduce(asked.clone(), answer.clone());
        assert!(answered.requests.is_empty());
        assert_eq!(
            outcomes(&asked.requests, &answer, &answered),
            [(
                RequestIdentifier("both".to_owned()),
                Outcome::Answered(vec![chosen, typed])
            )]
        );
    }

    #[test]
    fn a_jump_changes_nothing_in_the_state() {
        let asked = apply(Preferences::default(), [edit("edit", "first")]);
        let jumped = reduce(
            asked.clone(),
            Event::IntentReceived(Intent::JumpToTerminal(SessionIdentifier(
                "first".to_owned(),
            ))),
        );

        assert_eq!(jumped, asked);
    }

    fn apply(preferences: Preferences, events: impl IntoIterator<Item = Event>) -> NotchState {
        let started = NotchState {
            preferences,
            ..NotchState::default()
        };
        [
            Event::AgentAnnounced(agent()),
            Event::SessionStarted(session("first")),
        ]
        .into_iter()
        .chain(events)
        .fold(started, reduce)
    }

    fn edit(identifier: &str, session_identifier: &str) -> Event {
        let options = vec![
            option("allow", PermissionOptionKind::AllowOnce, false),
            option("reject", PermissionOptionKind::RejectOnce, true),
        ];
        let permission = PermissionRequest::new(Description::read("Edit main.rs"), options)
            .expect("two options of their own")
            .with_content(RequestContent::read(ContentBody::Changes(vec![
                FileChange {
                    file_name: "main.rs".to_owned(),
                    before: Some("let token = None;".to_owned()),
                    after: SECRET.to_owned(),
                },
            ])));
        Event::RequestRaised(Request {
            identifier: RequestIdentifier(identifier.to_owned()),
            asked_at: EpochMilliseconds(0),
            session_identifier: SessionIdentifier(session_identifier.to_owned()),
            kind: RequestKind::Permission(permission),
        })
    }

    fn questions(identifier: &str, session_identifier: &str) -> Request {
        let options = ["Postgres", "SQLite"]
            .into_iter()
            .enumerate()
            .map(|(index, name)| QuestionOption {
                identifier: OptionIdentifier((index + 1).to_string()),
                name: name.to_owned(),
            })
            .collect();
        let choice =
            Question::new("Which database?".to_owned(), options, false).expect("two options");
        let text = Question::new("Which table?".to_owned(), Vec::new(), true)
            .expect("a question that takes text");
        Request {
            identifier: RequestIdentifier(identifier.to_owned()),
            asked_at: EpochMilliseconds(0),
            session_identifier: SessionIdentifier(session_identifier.to_owned()),
            kind: RequestKind::Question(
                QuestionRequest::new("Two things".to_owned(), vec![choice, text])
                    .expect("two questions"),
            ),
        }
    }

    fn option(identifier: &str, kind: PermissionOptionKind, takes_note: bool) -> PermissionOption {
        PermissionOption {
            identifier: OptionIdentifier(identifier.to_owned()),
            name: identifier.to_owned(),
            kind,
            takes_note,
        }
    }

    fn agent() -> AgentIdentity {
        let color = Color {
            red: 0,
            green: 0,
            blue: 0,
        };
        AgentIdentity {
            identifier: AgentIdentifier("aurora".to_owned()),
            display_name: "Aurora".to_owned(),
            appearance: AgentAppearance {
                background: color,
                foreground: color,
            },
            logo: None,
        }
    }

    fn session(identifier: &str) -> Session {
        Session {
            identifier: SessionIdentifier(identifier.to_owned()),
            agent_identifier: AgentIdentifier("aurora".to_owned()),
            status: SessionStatus::Working,
            title: None,
            branch: None,
            project: None,
            reason: None,
            since: EpochMilliseconds(0),
            turn_began: EpochMilliseconds(0),
            activity: None,
            stages: Vec::new(),
            web_address: None,
            terminal: None,
            context: Vec::new(),
            given_title: None,
            running_subagents: 0,
            changes: None,
            steps: Vec::new(),
            output: Output::default(),
        }
    }

    fn context() -> DiagnosticContext {
        DiagnosticContext {
            identity: "Blossom".to_owned(),
            version: "0.1.0".to_owned(),
            commit: "072a809bf13f".to_owned(),
            system_version: "26.3.0".to_owned(),
            model: "Mac15,6".to_owned(),
        }
    }
}
