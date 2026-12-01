use blossom_domain::logo;

#[derive(uniffi::Enum)]
pub enum Logo {
    Catalog { name: String },
    Path { data: String },
}

impl From<logo::Logo> for Logo {
    fn from(logo: logo::Logo) -> Self {
        match logo {
            logo::Logo::Catalog(name) => Self::Catalog { name },
            logo::Logo::Path(data) => Self::Path { data },
        }
    }
}
