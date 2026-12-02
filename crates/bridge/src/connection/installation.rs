use blossom_application::connection;

#[derive(uniffi::Enum)]
pub enum Installation {
    Looking,
    Found,
    Missing,
}

impl From<connection::Installation> for Installation {
    fn from(installation: connection::Installation) -> Self {
        match installation {
            connection::Installation::Looking => Self::Looking,
            connection::Installation::Found => Self::Found,
            connection::Installation::Missing => Self::Missing,
        }
    }
}
