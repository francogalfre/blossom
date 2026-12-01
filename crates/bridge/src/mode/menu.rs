use blossom_application::mode;

#[derive(uniffi::Record)]
pub struct EarMenu {
    pub dismissible_count: u32,
    pub hides_until_needed: bool,
}

impl From<mode::Menu> for EarMenu {
    fn from(menu: mode::Menu) -> Self {
        Self {
            dismissible_count: u32::try_from(menu.dismissible_count).unwrap_or(u32::MAX),
            hides_until_needed: menu.hides_until_needed,
        }
    }
}
