use super::super::Secret;

const AUTHORIZATION: &str = "authorization";
const API_KEY: &str = "x-api-key";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialKind {
    Bearer,
    Token,
    Authorization,
    ApiKey,
}

impl CredentialKind {
    pub fn header(self, secret: &Secret) -> (String, String) {
        let value = secret.exposed();
        match self {
            Self::Bearer => (AUTHORIZATION.to_owned(), format!("Bearer {value}")),
            Self::Token => (AUTHORIZATION.to_owned(), format!("token {value}")),
            Self::Authorization => (AUTHORIZATION.to_owned(), value.to_owned()),
            Self::ApiKey => (API_KEY.to_owned(), value.to_owned()),
        }
    }
}
