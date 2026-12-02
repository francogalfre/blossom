mod conditions;
mod refusal;

pub use conditions::UpdateConditions;
pub use refusal::UpdateRefusal;

use blossom_application::updates;

#[derive(uniffi::Enum)]
pub enum Updates {
    Allowed { checks_automatically: bool },
    Refused { refusal: UpdateRefusal },
}

impl From<updates::Updates> for Updates {
    fn from(updates: updates::Updates) -> Self {
        match updates {
            updates::Updates::Allowed {
                checks_automatically,
            } => Self::Allowed {
                checks_automatically,
            },
            updates::Updates::Refused(refusal) => Self::Refused {
                refusal: refusal.into(),
            },
        }
    }
}
