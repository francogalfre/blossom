use blossom_domain::agent::Color;

#[derive(uniffi::Record)]
pub struct TileColor {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl From<Color> for TileColor {
    fn from(color: Color) -> Self {
        Self {
            red: color.red,
            green: color.green,
            blue: color.blue,
        }
    }
}
