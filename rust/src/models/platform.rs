use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum Platform {
    #[default]
    #[serde(rename = "Windows")]
    Windows,
    #[serde(rename = "DOS")]
    Dos,
    #[serde(rename = "Linux")]
    Linux,
    #[serde(rename = "MacOS")]
    MacOs,
    #[serde(rename = "IOS")]
    Ios,
    #[serde(rename = "AppleBandaiPippin")]
    AppleBandaiPippin,
    #[serde(rename = "AppleII")]
    AppleIi,
    #[serde(rename = "Android")]
    Android,
    #[serde(rename = "Xbox")]
    Xbox,
    #[serde(rename = "Xbox360")]
    Xbox360,
    #[serde(rename = "XboxOne")]
    XboxOne,
    #[serde(rename = "XboxSeriesXS")]
    XboxSeriesXs,
    #[serde(rename = "Playstation")]
    Playstation,
    #[serde(rename = "Playstation2")]
    Playstation2,
    #[serde(rename = "Playstation3")]
    Playstation3,
    #[serde(rename = "Playstation4")]
    Playstation4,
    #[serde(rename = "Playstation5")]
    Playstation5,
    #[serde(rename = "PlaystationPortable")]
    PlaystationPortable,
    #[serde(rename = "PlaystationVita")]
    PlaystationVita,
    #[serde(rename = "GameBoy")]
    GameBoy,
    #[serde(rename = "GameBoyAdvance")]
    GameBoyAdvance,
    #[serde(rename = "GameBoyColor")]
    GameBoyColor,
    #[serde(rename = "NES")]
    Nes,
    #[serde(rename = "SNES")]
    Snes,
    #[serde(rename = "N64")]
    N64,
    #[serde(rename = "ThreeDS")]
    ThreeDs,
    #[serde(rename = "New3DS")]
    New3Ds,
    #[serde(rename = "DS")]
    Ds,
    #[serde(rename = "VirtualBoy")]
    VirtualBoy,
    #[serde(rename = "GameCube")]
    GameCube,
    #[serde(rename = "Wii")]
    Wii,
    #[serde(rename = "WiiU")]
    WiiU,
    #[serde(rename = "Switch")]
    Switch,
    #[serde(rename = "Switch2")]
    Switch2,
    #[serde(rename = "Dreamcast")]
    Dreamcast,
    #[serde(rename = "GameGear")]
    GameGear,
    #[serde(rename = "MasterSystem")]
    MasterSystem,
    #[serde(rename = "MegaDrive")]
    MegaDrive,
    #[serde(rename = "Pico")]
    Pico,
    #[serde(rename = "Saturn")]
    Saturn,
    #[serde(rename = "SG1000")]
    Sg1000,
    #[serde(rename = "Atari2600")]
    Atari2600,
    #[serde(rename = "Atari5200")]
    Atari5200,
    #[serde(rename = "Atari7800")]
    Atari7800,
    #[serde(rename = "AtariJaguar")]
    AtariJaguar,
    #[serde(rename = "AtariLynx")]
    AtariLynx,
    #[serde(rename = "AtariST")]
    AtariSt,
    #[serde(rename = "AmstradCPC")]
    AmstradCpc,
    #[serde(rename = "BandaiWonderSwan")]
    BandaiWonderSwan,
    #[serde(rename = "BandaiWonderSwanColor")]
    BandaiWonderSwanColor,
    #[serde(rename = "Commodore64")]
    Commodore64,
    #[serde(rename = "Commodore128")]
    Commodore128,
    #[serde(rename = "CommodoreAmiga")]
    CommodoreAmiga,
    #[serde(rename = "AmigaCD32")]
    AmigaCd32,
    #[serde(rename = "CommodorePlus4")]
    CommodorePlus4,
    #[serde(rename = "CommodoreVIC20")]
    CommodoreVic20,
}

impl std::fmt::Display for Platform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Windows => "Windows",
            Self::Dos => "DOS",
            Self::Linux => "Linux",
            Self::MacOs => "MacOS",
            Self::Ios => "IOS",
            Self::AppleBandaiPippin => "AppleBandaiPippin",
            Self::AppleIi => "AppleII",
            Self::Android => "Android",
            Self::Xbox => "Xbox",
            Self::Xbox360 => "Xbox360",
            Self::XboxOne => "XboxOne",
            Self::XboxSeriesXs => "XboxSeriesXS",
            Self::Playstation => "Playstation",
            Self::Playstation2 => "Playstation2",
            Self::Playstation3 => "Playstation3",
            Self::Playstation4 => "Playstation4",
            Self::Playstation5 => "Playstation5",
            Self::PlaystationPortable => "PlaystationPortable",
            Self::PlaystationVita => "PlaystationVita",
            Self::GameBoy => "GameBoy",
            Self::GameBoyAdvance => "GameBoyAdvance",
            Self::GameBoyColor => "GameBoyColor",
            Self::Nes => "NES",
            Self::Snes => "SNES",
            Self::N64 => "N64",
            Self::ThreeDs => "ThreeDS",
            Self::New3Ds => "New3DS",
            Self::Ds => "DS",
            Self::VirtualBoy => "VirtualBoy",
            Self::GameCube => "GameCube",
            Self::Wii => "Wii",
            Self::WiiU => "WiiU",
            Self::Switch => "Switch",
            Self::Switch2 => "Switch2",
            Self::Dreamcast => "Dreamcast",
            Self::GameGear => "GameGear",
            Self::MasterSystem => "MasterSystem",
            Self::MegaDrive => "MegaDrive",
            Self::Pico => "Pico",
            Self::Saturn => "Saturn",
            Self::Sg1000 => "SG1000",
            Self::Atari2600 => "Atari2600",
            Self::Atari5200 => "Atari5200",
            Self::Atari7800 => "Atari7800",
            Self::AtariJaguar => "AtariJaguar",
            Self::AtariLynx => "AtariLynx",
            Self::AtariSt => "AtariST",
            Self::AmstradCpc => "AmstradCPC",
            Self::BandaiWonderSwan => "BandaiWonderSwan",
            Self::BandaiWonderSwanColor => "BandaiWonderSwanColor",
            Self::Commodore64 => "Commodore64",
            Self::Commodore128 => "Commodore128",
            Self::CommodoreAmiga => "CommodoreAmiga",
            Self::AmigaCd32 => "AmigaCD32",
            Self::CommodorePlus4 => "CommodorePlus4",
            Self::CommodoreVic20 => "CommodoreVIC20",
        })
    }
}
