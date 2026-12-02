use blossom_plugin::{Link, MAXIMUM_TEXT_LENGTH, Row, text};

use crate::age;
use crate::answer::Node;
use crate::checks::Checks;
use crate::review::Review;
use crate::scope;

pub(crate) const PAGES: &str = "github.com";
const TITLE_LENGTH: usize = 72;
const CUT: &str = "...";

pub(crate) struct Pull {
    repository: Option<String>,
    number: u64,
    title: String,
    pub(crate) updated_seconds: Option<u64>,
    is_draft: bool,
    pub(crate) checks: Option<Checks>,
    review: Option<Review>,
}

impl Pull {
    pub(crate) fn of(node: Node) -> Option<Self> {
        let number = node.number.filter(|number| *number > 0)?;
        let title = shortened(&text::line(&node.title?, MAXIMUM_TEXT_LENGTH)?);
        Some(Self {
            repository: node
                .repository
                .map(|repository| repository.name_with_owner)
                .filter(|name| scope::is_repository(name)),
            number,
            title,
            updated_seconds: node.updated_at.as_deref().and_then(age::seconds_of),
            is_draft: node.is_draft.unwrap_or_default(),
            checks: node
                .status_check_rollup
                .and_then(|rollup| Checks::of(&rollup.state)),
            review: node.review_decision.as_deref().and_then(Review::of),
        })
    }

    pub(crate) fn row(&self, now_seconds: Option<u64>) -> Row {
        let place = match &self.repository {
            Some(repository) => format!("{repository} #{}", self.number),
            None => format!("#{}", self.number),
        };
        let age = self
            .updated_seconds
            .zip(now_seconds)
            .and_then(|(updated, now)| age::phrase(updated, now));
        let subtitle = match age {
            Some(age) => fitted([
                format!("{place}, {age}"),
                place,
                format!("#{}", self.number),
            ]),
            None => fitted([place, format!("#{}", self.number)]),
        };
        let mut words: Vec<&str> = Vec::new();
        if self.is_draft {
            words.push("draft");
        }
        words.extend(self.checks.map(Checks::words));
        words.extend(self.review.map(Review::words));
        Row {
            title: self.title.clone(),
            subtitle,
            value: capitalized(&words.join(", ")),
            status: self.checks.map(Checks::status),
        }
    }

    pub(crate) fn link(&self) -> Option<Link> {
        let repository = self.repository.as_ref()?;
        Some(Link {
            label: fitted([
                format!("{repository} #{}", self.number),
                format!("#{} on GitHub", self.number),
            ])?,
            url: format!("https://{PAGES}/{repository}/pull/{}", self.number),
        })
    }
}

fn shortened(title: &str) -> String {
    if title.len() <= TITLE_LENGTH {
        return title.to_owned();
    }
    let kept = title[..TITLE_LENGTH - CUT.len()].trim_end();
    format!("{kept}{CUT}")
}

fn capitalized(words: &str) -> Option<String> {
    let mut characters = words.chars();
    let first = characters.next()?;
    Some(first.to_ascii_uppercase().to_string() + characters.as_str())
}

fn fitted<const COUNT: usize>(candidates: [String; COUNT]) -> Option<String> {
    candidates
        .into_iter()
        .find(|candidate| candidate.len() <= MAXIMUM_TEXT_LENGTH)
}
