use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::request::{
    Answer, ContentBody, Description, FileChange, OptionIdentifier, PermissionOption,
    PermissionOptionKind, PermissionRequest, Question, QuestionOption, QuestionRequest, Request,
    RequestContent, RequestIdentifier, RequestKind,
};
use blossom_domain::session::{Output, Session, SessionIdentifier, SessionStatus};
use blossom_domain::time::EpochMilliseconds;

use super::{answers_in_place, items};
use crate::command::Command;
use crate::event::Event;
use crate::intent::Intent;
use crate::mode::{InboxMatter, Mode, Panel};
use crate::preferences::PreferenceChange;
use crate::reducer::reduce;
use crate::state::{InboxSubject, NotchState, PanelForm};

const MINUTE: u64 = 60_000;

#[test]
fn what_needs_you_comes_in_the_order_of_attention_and_the_latest_first() {
    let state = apply([
        started("tests", "aurora", 0),
        started("lint", "aurora", 0),
        started("deploy", "nimbus", 0),
        started("docs", "borealis", 0),
        started("idle", "borealis", 0),
        updated("lint", SessionStatus::Completed, 2 * MINUTE),
        updated("deploy", SessionStatus::Failed, MINUTE),
        updated("docs", SessionStatus::Waiting, 3 * MINUTE),
        raised(permission("run", "tests", 4 * MINUTE)),
    ]);

    assert_eq!(
        subjects(&state),
        [
            request_subject("run"),
            session_subject("docs"),
            session_subject("deploy"),
            session_subject("lint"),
        ]
    );
}

#[test]
fn one_thing_waiting_opens_the_request_panel_and_two_open_the_inbox_by_themselves() {
    let one = apply([
        started("tests", "aurora", 0),
        raised(permission("run", "tests", 0)),
    ]);
    assert_eq!(one.panel, Some(PanelForm::Request));

    let two = apply([
        started("tests", "aurora", 0),
        started("lint", "aurora", 0),
        updated("lint", SessionStatus::Completed, MINUTE),
        raised(permission("run", "tests", 2 * MINUTE)),
    ]);
    let Mode::Panel(Panel::Inbox(inbox)) = Mode::from(&two) else {
        panic!("two things waiting open the inbox: {:?}", Mode::from(&two));
    };
    assert!(inbox.has_opened_by_itself);
    assert_eq!(two.inbox_selection, Some(request_subject("run")));
    assert!(inbox.rows[0].is_selected);
}

#[test]
fn the_ear_brings_back_the_inbox_where_it_brought_back_a_request() {
    let put_off = apply([
        started("tests", "aurora", 0),
        started("lint", "aurora", 0),
        updated("lint", SessionStatus::Completed, MINUTE),
        raised(permission("run", "tests", 2 * MINUTE)),
        intent(Intent::StepBack),
    ]);
    assert_eq!(put_off.panel, None);
    assert_eq!(put_off.requests.len(), 1);

    let engaged = after(put_off, [intent(Intent::EngagePointer)]);
    assert_eq!(engaged.panel, Some(PanelForm::Inbox));
    assert!(!engaged.has_panel_opened_by_itself);
}

#[test]
fn a_finished_session_is_seen_once_its_detail_opens_and_comes_back_with_its_next_turn() {
    let finished = apply([
        started("lint", "aurora", 0),
        updated("lint", SessionStatus::Completed, MINUTE),
        intent(Intent::ToggleCommandBar),
    ]);
    assert_eq!(subjects(&finished), [session_subject("lint")]);

    let seen = after(
        finished,
        [intent(Intent::RunCommand(Command::OpenSession(
            identifier("lint"),
        )))],
    );
    assert_eq!(seen.panel, Some(PanelForm::Detail(identifier("lint"))));
    assert!(subjects(&seen).is_empty());

    let next_turn = after(
        seen,
        [
            updated("lint", SessionStatus::Working, 2 * MINUTE),
            updated("lint", SessionStatus::Completed, 3 * MINUTE),
        ],
    );
    assert_eq!(subjects(&next_turn), [session_subject("lint")]);
}

#[test]
fn a_finished_session_is_forgotten_half_an_hour_after_it_finished_and_one_that_waits_is_not() {
    let state = apply([
        started("lint", "aurora", 0),
        started("docs", "borealis", 0),
        updated("lint", SessionStatus::Completed, MINUTE),
        updated("docs", SessionStatus::Waiting, MINUTE),
    ]);
    assert_eq!(subjects(&state).len(), 2);

    let later = after(state, [started("other", "aurora", 31 * MINUTE)]);
    assert_eq!(subjects(&later), [session_subject("docs")]);
}

#[test]
fn later_takes_a_request_out_of_the_inbox_until_its_session_asks_again_or_changes() {
    let state = inbox_of_two();
    let later = after(state, [intent(Intent::PutAside(request_subject("run")))]);

    assert_eq!(subjects(&later), [session_subject("lint")]);
    assert_eq!(later.requests.len(), 1, "the request stays pending");
    assert_eq!(later.inbox_selection, Some(session_subject("lint")));

    let asked_again = after(
        later.clone(),
        [raised(permission("again", "tests", 3 * MINUTE))],
    );
    assert_eq!(
        subjects(&asked_again),
        [
            request_subject("again"),
            request_subject("run"),
            session_subject("lint")
        ]
    );

    let changed = after(
        later,
        [updated("tests", SessionStatus::Waiting, 3 * MINUTE)],
    );
    assert!(subjects(&changed).contains(&request_subject("run")));
}

#[test]
fn later_names_the_selected_row_and_a_row_that_is_not_selected_stays() {
    let state = inbox_of_two();

    let missed = after(
        state.clone(),
        [intent(Intent::PutAside(session_subject("lint")))],
    );
    assert_eq!(subjects(&missed), subjects(&state));

    let closed = after(state, [intent(Intent::StepBack)]);
    let ignored = after(closed, [intent(Intent::PutAside(request_subject("run")))]);
    assert!(ignored.put_aside.is_empty());
}

#[test]
fn the_selection_follows_its_row_when_a_new_one_arrives_above_it() {
    let state = after(inbox_of_two(), [intent(Intent::SelectNextRow)]);
    assert_eq!(state.inbox_selection, Some(session_subject("lint")));

    let arrived = after(
        state,
        [
            started("docs", "borealis", 0),
            raised(permission("edit", "docs", 3 * MINUTE)),
        ],
    );
    assert_eq!(subjects(&arrived)[0], request_subject("edit"));
    assert_eq!(arrived.inbox_selection, Some(session_subject("lint")));

    let moved = after(arrived, [intent(Intent::SelectNextRow)]);
    assert_eq!(moved.inbox_selection, Some(session_subject("lint")));
    let first = after(
        moved,
        [
            intent(Intent::SelectPreviousRow),
            intent(Intent::SelectPreviousRow),
            intent(Intent::SelectPreviousRow),
        ],
    );
    assert_eq!(first.inbox_selection, Some(request_subject("edit")));
}

#[test]
fn a_selected_row_that_leaves_gives_the_selection_to_the_first() {
    let state = after(inbox_of_two(), [intent(Intent::SelectNextRow)]);
    let answered = after(state, [updated("lint", SessionStatus::Working, 3 * MINUTE)]);

    assert_eq!(answered.panel, Some(PanelForm::Inbox));
    assert_eq!(answered.inbox_selection, Some(request_subject("run")));
}

#[test]
fn return_opens_a_request_in_its_panel_and_answering_it_comes_back_to_the_inbox() {
    let state = after(
        inbox_of_two(),
        [
            started("docs", "borealis", 0),
            raised(permission("edit", "docs", 3 * MINUTE)),
            intent(Intent::ChooseSelectedRow),
        ],
    );
    let Mode::Panel(Panel::Request(shown)) = Mode::from(&state) else {
        panic!("return opens the request panel: {:?}", Mode::from(&state));
    };
    assert_eq!(
        shown.request.identifier,
        RequestIdentifier("run".to_owned())
    );
    assert!(shown.returns_to_the_inbox);
    assert!(!shown.has_opened_by_itself);

    let answered = after(state, [resolve("run", "allow")]);
    assert_eq!(answered.panel, Some(PanelForm::Inbox));
    assert!(!answered.has_panel_opened_by_itself);

    let put_off = after(
        answered,
        [intent(Intent::ChooseSelectedRow), intent(Intent::StepBack)],
    );
    assert_eq!(put_off.panel, Some(PanelForm::Inbox));
}

#[test]
fn return_on_a_finished_row_opens_its_detail_and_marks_it_seen() {
    let state = after(
        inbox_of_two(),
        [
            intent(Intent::SelectNextRow),
            intent(Intent::ChooseSelectedRow),
        ],
    );

    assert_eq!(state.panel, Some(PanelForm::Detail(identifier("lint"))));
    assert!(!subjects(&state).contains(&session_subject("lint")));
}

#[test]
fn the_waiting_row_and_the_command_bar_open_the_inbox_and_tab_still_shows_the_next_request() {
    let two_requests = apply([
        started("tests", "aurora", 0),
        raised(permission("run", "tests", MINUTE)),
        started("docs", "borealis", 0),
        raised(permission("edit", "docs", 2 * MINUTE)),
    ]);
    assert_eq!(two_requests.panel, Some(PanelForm::Request));

    let next = after(
        two_requests.clone(),
        [intent(Intent::ShowNextRequest(RequestIdentifier(
            "run".to_owned(),
        )))],
    );
    assert_eq!(next.panel, Some(PanelForm::Request));
    assert_eq!(
        next.shown_request,
        Some(RequestIdentifier("edit".to_owned()))
    );

    let listed = after(two_requests.clone(), [intent(Intent::OpenInbox)]);
    assert_eq!(listed.panel, Some(PanelForm::Inbox));
    assert!(!listed.has_panel_opened_by_itself);

    let bar = after(
        two_requests,
        [
            intent(Intent::ToggleCommandBar),
            intent(Intent::RunCommand(Command::OpenInbox)),
        ],
    );
    assert_eq!(bar.panel, Some(PanelForm::Inbox));
    assert!(bar.has_panel_opened_from_the_command_bar);
}

#[test]
fn a_request_that_arrives_under_the_inbox_joins_it_and_waits_for_nothing() {
    let state = after(
        inbox_of_two(),
        [
            started("docs", "borealis", 0),
            raised(permission("edit", "docs", 3 * MINUTE)),
        ],
    );

    assert_eq!(state.panel, Some(PanelForm::Inbox));
    assert!(state.waiting_requests.is_empty());
    let closed = after(state, [intent(Intent::StepBack)]);
    assert_eq!(closed.panel, None);
}

#[test]
fn the_inbox_closes_when_nothing_is_left_in_it() {
    let state = after(
        inbox_of_two(),
        [
            resolve("run", "allow"),
            updated("lint", SessionStatus::Working, 3 * MINUTE),
        ],
    );

    assert_eq!(state.panel, None);
}

#[test]
fn only_a_short_permission_of_two_or_three_options_and_a_single_choice_answer_in_place() {
    assert!(answers_in_place(&permission("run", "tests", 0)));
    assert!(answers_in_place(&with_content(ContentBody::Command(
        "bun run test".to_owned()
    ))));
    assert!(!answers_in_place(&with_content(ContentBody::Command(
        "x".repeat(201)
    ))));
    assert!(!answers_in_place(&with_content(ContentBody::Command(
        "a\nb\nc\nd\ne".to_owned()
    ))));
    assert!(!answers_in_place(&with_content(ContentBody::Plan(
        "## Plan".to_owned()
    ))));
    assert!(!answers_in_place(&with_content(ContentBody::Changes(
        vec![FileChange {
            file_name: "main.rs".to_owned(),
            before: None,
            after: "fn main() {}".to_owned(),
        }]
    ))));
    assert!(!answers_in_place(&with_options(vec![
        option("allow", PermissionOptionKind::AllowOnce, false),
        option("reject", PermissionOptionKind::RejectOnce, true),
    ])));
    assert!(!answers_in_place(&with_options(vec![
        option("allow", PermissionOptionKind::AllowOnce, false),
        option("always", PermissionOptionKind::AllowAlways, false),
        option("reject", PermissionOptionKind::RejectOnce, false),
        option("never", PermissionOptionKind::RejectAlways, false),
    ])));
    assert!(!answers_in_place(&Request {
        kind: RequestKind::Permission(PermissionRequest {
            description: Description::read(&"x".repeat(8193)),
            ..permission_of(&permission("run", "tests", 0))
        }),
        ..permission("run", "tests", 0)
    }));

    assert!(answers_in_place(&question(vec![asked(false)])));
    assert!(!answers_in_place(&question(vec![asked(true)])));
    assert!(!answers_in_place(&question(vec![
        asked(false),
        asked(false)
    ])));
}

#[test]
fn the_inbox_carries_what_a_request_would_do_only_while_the_preference_allows() {
    let command = Request {
        kind: RequestKind::Permission(PermissionRequest {
            content: RequestContent::read(ContentBody::Command("rm -rf build".to_owned())),
            ..permission_of(&permission("run", "tests", 0))
        }),
        ..permission("run", "tests", MINUTE)
    };
    let shown = apply([
        started("tests", "aurora", 0),
        started("lint", "aurora", 0),
        updated("lint", SessionStatus::Completed, MINUTE),
        raised(command),
    ]);
    let content = |state: &NotchState| {
        let Some(Panel::Inbox(inbox)) = Panel::open(state) else {
            panic!("the inbox is open");
        };
        let InboxMatter::Request { request, .. } = &inbox.rows[0].matter else {
            panic!("the request comes first");
        };
        let RequestKind::Permission(permission) = &request.kind else {
            panic!("a permission");
        };
        permission.content.clone()
    };
    assert!(format!("{:?}", content(&shown)).contains("rm -rf build"));

    let turned_off = after(
        shown,
        [intent(Intent::ChangePreference(
            PreferenceChange::ShowsWhatRequestsWouldDo(false),
        ))],
    );
    assert_eq!(content(&turned_off), None);
}

#[test]
fn a_question_answered_in_place_leaves_the_inbox() {
    let state = apply([
        started("tests", "aurora", 0),
        started("lint", "aurora", 0),
        updated("lint", SessionStatus::Completed, MINUTE),
        raised(Request {
            asked_at: EpochMilliseconds(2 * MINUTE),
            ..question(vec![asked(false)])
        }),
    ]);
    assert_eq!(state.panel, Some(PanelForm::Inbox));

    let answered = after(
        state,
        [intent(Intent::AnswerQuestions {
            request_identifier: RequestIdentifier("database".to_owned()),
            answers: vec![Answer::Chosen(OptionIdentifier("sqlite".to_owned()))],
        })],
    );

    assert!(answered.requests.is_empty());
    assert_eq!(subjects(&answered), [session_subject("lint")]);
    assert_eq!(answered.panel, None, "what is left asks nothing");
}

fn inbox_of_two() -> NotchState {
    let state = apply([
        started("tests", "aurora", 0),
        started("lint", "aurora", 0),
        updated("lint", SessionStatus::Completed, MINUTE),
        raised(permission("run", "tests", 2 * MINUTE)),
    ]);
    assert_eq!(state.panel, Some(PanelForm::Inbox));
    assert_eq!(state.inbox_selection, Some(request_subject("run")));
    state
}

fn subjects(state: &NotchState) -> Vec<InboxSubject> {
    items(state).into_iter().map(|item| item.subject).collect()
}

fn apply(events: impl IntoIterator<Item = Event>) -> NotchState {
    let announced = ["aurora", "borealis", "nimbus"].map(|name| Event::AgentAnnounced(agent(name)));
    after(NotchState::default(), announced.into_iter().chain(events))
}

fn after(state: NotchState, events: impl IntoIterator<Item = Event>) -> NotchState {
    events.into_iter().fold(state, reduce)
}

fn intent(intent: Intent) -> Event {
    Event::IntentReceived(intent)
}

fn resolve(request_identifier: &str, option_identifier: &str) -> Event {
    intent(Intent::ResolveRequest {
        request_identifier: RequestIdentifier(request_identifier.to_owned()),
        option_identifier: OptionIdentifier(option_identifier.to_owned()),
    })
}

fn raised(request: Request) -> Event {
    Event::RequestRaised(request)
}

fn request_subject(identifier: &str) -> InboxSubject {
    InboxSubject::Request(RequestIdentifier(identifier.to_owned()))
}

fn session_subject(session_identifier: &str) -> InboxSubject {
    InboxSubject::Session(identifier(session_identifier))
}

fn identifier(session_identifier: &str) -> SessionIdentifier {
    SessionIdentifier(session_identifier.to_owned())
}

fn updated(session_identifier: &str, status: SessionStatus, at: u64) -> Event {
    Event::SessionUpdated {
        session_identifier: identifier(session_identifier),
        status,
        reason: None,
        at: EpochMilliseconds(at),
    }
}

fn started(session_identifier: &str, agent_identifier: &str, since: u64) -> Event {
    Event::SessionStarted(Session {
        identifier: identifier(session_identifier),
        agent_identifier: AgentIdentifier(agent_identifier.to_owned()),
        status: SessionStatus::Working,
        title: None,
        given_title: None,
        branch: None,
        project: None,
        reason: None,
        since: EpochMilliseconds(since),
        turn_began: EpochMilliseconds(since),
        activity: None,
        stages: Vec::new(),
        web_address: None,
        terminal: None,
        context: Vec::new(),
        running_subagents: 0,
        changes: None,
        steps: Vec::new(),
        output: Output::default(),
    })
}

fn permission(identifier: &str, session_identifier: &str, asked_at: u64) -> Request {
    Request {
        identifier: RequestIdentifier(identifier.to_owned()),
        session_identifier: SessionIdentifier(session_identifier.to_owned()),
        kind: RequestKind::Permission(PermissionRequest {
            description: Description::read("Run the tests"),
            options: vec![
                option("allow", PermissionOptionKind::AllowOnce, false),
                option("reject", PermissionOptionKind::RejectOnce, false),
            ],
            content: None,
        }),
        asked_at: EpochMilliseconds(asked_at),
    }
}

fn permission_of(request: &Request) -> PermissionRequest {
    let RequestKind::Permission(permission) = &request.kind else {
        panic!("a permission");
    };
    permission.clone()
}

fn with_content(body: ContentBody) -> Request {
    let request = permission("run", "tests", 0);
    Request {
        kind: RequestKind::Permission(PermissionRequest {
            content: RequestContent::read(body),
            ..permission_of(&request)
        }),
        ..request
    }
}

fn with_options(options: Vec<PermissionOption>) -> Request {
    let request = permission("run", "tests", 0);
    Request {
        kind: RequestKind::Permission(PermissionRequest {
            options,
            ..permission_of(&request)
        }),
        ..request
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

fn question(questions: Vec<Question>) -> Request {
    Request {
        identifier: RequestIdentifier("database".to_owned()),
        session_identifier: identifier("tests"),
        kind: RequestKind::Question(
            QuestionRequest::new("Which database should I use?".to_owned(), questions)
                .expect("one to four questions"),
        ),
        asked_at: EpochMilliseconds(0),
    }
}

fn asked(takes_text: bool) -> Question {
    Question::new(
        "Which database should I use?".to_owned(),
        vec![
            QuestionOption {
                identifier: OptionIdentifier("postgres".to_owned()),
                name: "Postgres".to_owned(),
            },
            QuestionOption {
                identifier: OptionIdentifier("sqlite".to_owned()),
                name: "SQLite".to_owned(),
            },
        ],
        takes_text,
    )
    .expect("a question with two options")
}

fn agent(identifier: &str) -> AgentIdentity {
    let color = Color {
        red: 0,
        green: 0,
        blue: 0,
    };
    AgentIdentity {
        identifier: AgentIdentifier(identifier.to_owned()),
        display_name: identifier.to_owned(),
        appearance: AgentAppearance {
            background: color,
            foreground: color,
        },
        logo: None,
    }
}
