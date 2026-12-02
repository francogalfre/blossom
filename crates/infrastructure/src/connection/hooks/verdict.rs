use blossom_application::connection::Hooks;

#[derive(Default)]
pub(super) struct Verdict {
    has_ours: bool,
    is_outdated: bool,
    is_missing_some: bool,
}

impl Verdict {
    pub(super) fn weigh<Entry: PartialEq>(&mut self, ours: &[Entry], expected: &[Entry]) {
        self.has_ours |= !ours.is_empty();
        if ours == expected {
            return;
        }
        let mut rest = expected.iter();
        if ours
            .iter()
            .all(|entry| rest.any(|candidate| candidate == entry))
        {
            self.is_missing_some = true;
        } else {
            self.is_outdated = true;
        }
    }

    pub(super) fn lacks_a_setting(&mut self) {
        self.is_missing_some = true;
    }

    pub(super) fn finds_strays(&mut self) {
        self.has_ours = true;
        self.is_outdated = true;
    }

    pub(super) fn hooks(&self) -> Hooks {
        match (self.has_ours, self.is_outdated, self.is_missing_some) {
            (false, _, _) => Hooks::Absent,
            (true, true, _) => Hooks::Outdated,
            (true, false, true) => Hooks::Partial,
            (true, false, false) => Hooks::Complete,
        }
    }
}
