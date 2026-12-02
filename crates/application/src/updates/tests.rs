use super::*;
use crate::event::Event;
use crate::intent::Intent;
use crate::preferences::PreferenceChange;
use crate::reducer::reduce;
use crate::signal::Signal;

const KEY: &str = "pGzNIi4ZxSbJ0Ri0aRgVY+Rq0gGO0mi8T7a4NXTXZHk=";

fn installed() -> UpdateConditions {
    UpdateConditions {
        is_release_build: true,
        public_key: KEY.to_owned(),
        is_translocated: false,
        is_on_read_only_volume: false,
        can_write_the_folder: true,
    }
}

fn reported(conditions: UpdateConditions) -> NotchState {
    reduce(
        NotchState::default(),
        Event::SignalReceived(Signal::UpdateConditionsReported(conditions)),
    )
}

#[test]
fn nothing_is_checked_before_the_app_says_where_it_runs() {
    assert_eq!(Updates::of(&NotchState::default()), None);
}

#[test]
fn an_app_installed_where_it_can_be_replaced_follows_the_preference() {
    let state = reported(installed());
    assert_eq!(
        Updates::of(&state),
        Some(Updates::Allowed {
            checks_automatically: false
        })
    );

    let checking = reduce(
        state,
        Event::IntentReceived(Intent::ChangePreference(
            PreferenceChange::ChecksForUpdates(true),
        )),
    );
    assert_eq!(
        Updates::of(&checking),
        Some(Updates::Allowed {
            checks_automatically: true
        })
    );
}

#[test]
fn each_place_that_cannot_be_replaced_turns_updates_off_with_its_reason() {
    let places = [
        (
            UpdateConditions {
                is_translocated: true,
                is_on_read_only_volume: true,
                ..installed()
            },
            UpdateRefusal::Translocated,
        ),
        (
            UpdateConditions {
                is_on_read_only_volume: true,
                ..installed()
            },
            UpdateRefusal::ReadOnlyVolume,
        ),
        (
            UpdateConditions {
                can_write_the_folder: false,
                ..installed()
            },
            UpdateRefusal::UnwritableFolder,
        ),
    ];

    for (conditions, refusal) in places {
        let state = reduce(
            reported(conditions),
            Event::IntentReceived(Intent::ChangePreference(
                PreferenceChange::ChecksForUpdates(true),
            )),
        );
        assert_eq!(Updates::of(&state), Some(Updates::Refused(refusal)));
    }
}

#[test]
fn a_development_build_and_a_build_without_the_key_never_check() {
    let development = UpdateConditions {
        is_release_build: false,
        ..installed()
    };
    let without_key = UpdateConditions {
        public_key: UPDATE_KEY_MARKER.to_owned(),
        ..installed()
    };

    assert_eq!(
        Updates::of(&reported(development)),
        Some(Updates::Refused(UpdateRefusal::DevelopmentBuild))
    );
    assert_eq!(
        Updates::of(&reported(without_key)),
        Some(Updates::Refused(UpdateRefusal::NoKey))
    );
}
