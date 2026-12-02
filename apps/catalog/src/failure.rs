use blossom_application::catalog::CatalogFailure;

pub(crate) fn said(failure: &CatalogFailure) -> String {
    match failure {
        CatalogFailure::Unconfigured => "Blossom trusts no key yet: the public key in crates/infrastructure/src/catalog/keys.rs is still the marker".to_owned(),
        CatalogFailure::Unpublished => "nothing is published at its address yet".to_owned(),
        CatalogFailure::Unreachable(detail) => format!("it could not be reached: {detail}"),
        CatalogFailure::Answered(status) => format!("it answered with the status {status}"),
        CatalogFailure::TooLarge => "it is larger than Blossom reads".to_owned(),
        CatalogFailure::Unsigned => "its signature is not one of a key Blossom trusts".to_owned(),
        CatalogFailure::Malformed(detail) => detail.clone(),
        CatalogFailure::Older { accepted, served } => {
            format!("its sequence is {served}, lower than {accepted}")
        }
        CatalogFailure::Rewritten(sequence) => {
            format!("its sequence is {sequence}, the one accepted, with other bytes")
        }
        CatalogFailure::Altered => "a module is not the one the index names".to_owned(),
    }
}
