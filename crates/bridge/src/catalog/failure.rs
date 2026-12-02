use blossom_application::catalog;

#[derive(uniffi::Enum)]
pub enum CatalogFailure {
    Unconfigured,
    Unpublished,
    Unreachable { detail: String },
    Answered { status: u16 },
    TooLarge,
    Unsigned,
    Malformed { detail: String },
    Older { accepted: u64, served: u64 },
    Rewritten { sequence: u64 },
    Altered,
}

impl From<catalog::CatalogFailure> for CatalogFailure {
    fn from(failure: catalog::CatalogFailure) -> Self {
        match failure {
            catalog::CatalogFailure::Unconfigured => Self::Unconfigured,
            catalog::CatalogFailure::Unpublished => Self::Unpublished,
            catalog::CatalogFailure::Unreachable(detail) => Self::Unreachable { detail },
            catalog::CatalogFailure::Answered(status) => Self::Answered { status },
            catalog::CatalogFailure::TooLarge => Self::TooLarge,
            catalog::CatalogFailure::Unsigned => Self::Unsigned,
            catalog::CatalogFailure::Malformed(detail) => Self::Malformed { detail },
            catalog::CatalogFailure::Older { accepted, served } => Self::Older { accepted, served },
            catalog::CatalogFailure::Rewritten(sequence) => Self::Rewritten { sequence },
            catalog::CatalogFailure::Altered => Self::Altered,
        }
    }
}
