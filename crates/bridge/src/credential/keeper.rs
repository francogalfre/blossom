#[uniffi::export(with_foreign)]
pub trait CredentialKeeper: Send + Sync {
    fn read(&self, account: String) -> Option<String>;

    fn write(&self, account: String, secret: String) -> bool;

    fn delete(&self, account: String);
}
