use blossom_domain::logo::Logo;
use blossom_protocol::logo;

pub(crate) fn drawable(logo: logo::Logo) -> Option<Logo> {
    match logo {
        logo::Logo::Catalog(name) => Logo::from_catalog(&name),
        logo::Logo::Path(data) => Logo::from_path(&data),
    }
}
