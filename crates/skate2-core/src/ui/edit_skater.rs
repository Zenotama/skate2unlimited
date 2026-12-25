//! Native CaC menu definitions and retained selection state.
//! FrontEndState_CaC8267ccf8, gCACMenuList82fdf400 and gCACMenu82fe01b8.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EditSkaterMenu {
    Shops = 0,
    Slappys = 1,
    Accessories = 2,
    Skateboards = 3,
    Tattoos = 4,
    Piercings = 5,
    PartThumbnails = 6,
    TattooThumbnails = 7,
    GraphicThumbnails = 8,
    EditSkaterMain = 9,
    EditSkaterStyle = 10,
    BackAlleyPete = 11,
    Skin = 12,
    BodyShape = 13,
    Hair = 14,
    FacialHair = 15,
    FaceMod = 16,
    Eyes = 17,
    Brow = 18,
    Nose = 19,
    Jaw = 20,
    Mouth = 21,
    Chin = 22,
    Ethnicity = 23,
    WearStyles = 24,
    Filters = 25,
    BrandFilters = 26,
    /// PC port: with Skate 3 data linked (`crate::skate3`), Slappy's Merchandise first asks
    /// which game's clothing to show.
    MerchandisePools = 27,
    /// PC port: with Skate 3 data linked, the style menu's Skate 3 Physics row opens the Skate 3
    /// physics mode's posture and style.
    Skate3Physics = 28,
    /// PC port: with Skate 3's emo hair joined (`Skate3Data::clothing_for`), Back Alley Pete's
    /// Hair first asks which game's hair styles to show.
    HairPools = 29,
    Board = 30,
    Gestures = 31,
    CustomGraphics = 32,
    GraphicSlot = 33,
    LogoSources = 34,
    LogoLocation = 35,
    GraphicAdjust = 36,
    TattooSources = 37,
    TattooAdjust = 38,
    PiercingEars = 39,
    PiercingEyebrows = 40,
    PiercingNose = 41,
    PiercingMouth = 42,
    FaceDetails = 43,
    EarStretch = 44,
    Underwear = 45,
    Belts = 46,
    Buckles = 47,
    Outfits = 48,
    RowMaterials = 49,
    PiercingSources = 50,
    BeltSources = 51,
}

/// The menus, `EditSkaterMenu` values `0..MENU_COUNT`.
const MENU_COUNT: usize = EditSkaterMenu::BeltSources as usize + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum EditSkaterOption {
    BackAlleyPete = 0,
    SlappysMerch = 1,
    Accessories = 2,
    Skateboards = 3,
    Hats = 4,
    TShirts = 5,
    ButtonShirts = 6,
    Hoodies = 7,
    Jackets = 8,
    Sweaters = 9,
    Legs = 10,
    Shoes = 11,
    Socks = 12,
    Glasses = 13,
    Wrist = 14,
    Boards = 15,
    Trucks = 16,
    Wheels = 17,
    BoardGraphics = 18,
    Tattoos = 19,
    Piercings = 20,
    PiercingsDEBUG = 21,
    PiercingsLE = 22,
    PiercingsRE = 23,
    PiercingsLB = 24,
    PiercingsRB = 25,
    PiercingsLN = 26,
    PiercingsMN = 27,
    PiercingsRN = 28,
    PiercingsLip = 29,
    Necklaces = 30,
    Rings = 31,
    Finished = 32,
    EditSkaterStyle = 33,
    EditTrucks = 34,
    EditWheels = 35,
    EditGestureUp = 36,
    EditGestureRight = 37,
    EditGestureLeft = 38,
    EditGestureDown = 39,
    EditPosture = 40,
    EditStance = 41,
    Gender = 42,
    Skin = 43,
    BodyShape = 44,
    Hair = 45,
    FacialHair = 46,
    FaceMod = 47,
    SkinColourDarkness = 48,
    SkinTone = 49,
    BodyShapeSize = 50,
    HairStyle = 51,
    HairColour = 52,
    FacialHairStyle = 53,
    FacialHairColour = 54,
    Eyes = 55,
    Brow = 56,
    Nose = 57,
    Jaw = 58,
    Mouth = 59,
    Chin = 60,
    Ethnicity = 61,
    EyesColour = 62,
    EyesRotation = 63,
    EyesWidth = 64,
    EyesHeight = 65,
    BrowStyle = 66,
    BrowProfile = 67,
    BrowRotation = 68,
    BrowHeight = 69,
    NoseLength = 70,
    NoseWidth = 71,
    NoseHeight = 72,
    NoseCurve = 73,
    JawDefinition = 74,
    JawRoundness = 75,
    MouthWidth = 76,
    MouthHeight = 77,
    MouthFullness = 78,
    MouthSmile = 79,
    ChinFullness = 80,
    EthnicityPresets = 81,
    EthnicityAfrican = 82,
    EthnicityAsian = 83,
    EthnicityCaucasian = 84,
    PartUndo = 85,
    MorphingUndo = 86,
    WearStylesColour = 87,
    WearStylesStyle = 88,
    WearStylesGraphic = 89,
    WearStylesAccept = 90,
    FilterAll = 91,
    FilterNew = 92,
    FilterOwned = 93,
    FilterBrands = 94,
    FilterLocked = 95,
    FilterDLC = 96,
    /// PC port: the Merchandise Pools rows.
    Skate2Merchandise = 97,
    Skate3Merchandise = 98,
    Skate1Merchandise = 239,
    Skate2BetaMerchandise = 108,
    Skate3BetaMerchandise = 109,
    HatHairs = 110,
    Board = 111,
    BoardLength = 112,
    BoardWidth = 113,
    /// PC port: Skate 2 or Skate 3 gestures, with linked Skate 3 data.
    GestureSet = 99,
    /// PC port: Skate 3's skate style and posture (FrontEndState_CaC options 54 and 53), with
    /// linked Skate 3 data. They change the Skate 3 physics mode's animation.
    Skate3Style = 100,
    Skate3Posture = 101,
    /// PC port: the style menu's row into [`EditSkaterMenu::Skate3Physics`].
    Skate3Physics = 102,
    /// PC port: Skate 3's truck tightness and wheel hardness (FrontEndState_CaC options 47 and
    /// 48), which the Skate 3 physics mode rides on in place of Skate 2's.
    Skate3Trucks = 103,
    Skate3Wheels = 104,
    /// PC port: the Hair Pools rows.
    Skate2Hair = 105,
    Skate3Hair = 106,
    /// PC port: a shirt's or pants' colour filter, the wear styles menu's first row when Apply
    /// Color (Y, [`EditSkaterAction::ApplyColour`]) opens it on a part with no colour of its own;
    /// a deck's griptape colour, the menu's one row when Edit Griptape (Y on a deck) opens it.
    WearStylesFilter = 107,
    Gestures = 114,
    IdleAnimation = 115,
    FacialAnimation = 116,
    CustomGraphics = 117,
    Graphic1 = 118,
    Graphic2 = 119,
    Graphic3 = 120,
    Graphic4 = 121,
    Graphic5=202, Graphic6=203, Graphic7=204, Graphic8=205,
    GraphicAdd = 122,
    GraphicReplace = 123,
    GraphicDelete = 124,
    LogoStock = 125,
    LogoSkate3 = 126,
    LogoLocal = 127,
    LogoFront = 128,
    LogoBack = 129,
    LogoLeft = 130,
    LogoRight = 131,
    BodyShapeHeight = 132,
    BodyShapeWidth = 133,
    BodyShapeDepth = 134,
    BodyShapeHead = 135,
    FemaleModel = 136,
    BodyShapeThin = 137,
    RestoreBodyDefaults = 138,
    PiercingEars = 139,
    PiercingEyebrows = 140,
    PiercingNose = 141,
    PiercingMouth = 142,
    PiercingsLipBottomMiddle = 143,
    PiercingsBridge = 144,
    PiercingsSeptum = 145,
    PiercingsLipBottomLeft = 146,
    PiercingsLipBottomRight = 147,
    PiercingsLipTopLeft = 148,
    PiercingsLipTopRight = 149,
    Backpacks = 150,
    WalletChains = 151,
    Skate2NpcMerchandise = 152,
    MouthAccessories = 154,
    FaceDetails = 155,
    Freckles = 156,
    FaceScar = 157,
    Eyeliner = 158,
    FacePaint = 159,
    GripPattern = 160,
    PlyColour = 161,
    LeftHelix = 162,
    RightHelix = 163,
    LeftTragus = 164,
    RightTragus = 165,
    LeftSecondLobe = 166,
    RightSecondLobe = 167,
    BoltColour = 168,
    GaugeSize = 169,
    GaugeStyle = 170,
    Underwear = 171,
    UnderwearStyle = 172,
    WaistHeight = 173,
    LeftCuff = 174,
    RightCuff = 175,
    Belts = 176,
    BeltStyle = 177,
    Buckles = 178,
    BuckleMongo=206, BuckleUnlimited=207, BuckleTour=212, GesturePreset=213, GripArt=214, BeltCut=215,
    BuckleClassic = 179,
    BuckleDiy = 180,
    BuckleSkitch = 181,
    BuckleUninsurable = 182,
    Grips = 183,
    Studio = 185,
    Clothes = 186,
    Outfits = 187,
    SecondIris = 194,
    Brows = 195,
    Blush = 196,
    LipTint = 197,
    BoltHead = 198,
    WalkBank = 199,
    RunBank = 200,
    RestBank = 201,
    ProKickflip = 216,
    ProTre = 217,
    ProVarialHeel = 218,
    ProFsShuv = 219,
    ProManual = 220,
    ProNoseManual = 221,
    ProNoseBrake = 222,
    ProBsFeeble = 223,
    ProFsFeeble = 224,
    ProSmith = 225,
    ProTail = 226,
    ProBoard = 227,
    ProStale = 228,
    ProChrist = 229,
    ProRocket = 230,
    ProLanding = 231,
    OutfitSlot = 232,
    OutfitSave = 233,
    OutfitLoad = 234,
    RestoreDefaults = 237,
    WheelArt = 238,
    TruckArt = 184,
    HatArt = 240,
    ProStationary = 235,
    DeckShape = 236,
    Stubble = 241,
    RunMount = 242,
    AirMount = 243,
    DeckWear = 244,
    UndershirtTint = 245,
    Zipper = 246,
    LeftSleeve = 247,
    RightSleeve = 248,
    EyeShadow = 249,
    Moustache = 250,
    Goatee = 251,
    Sideburns = 252,
    ChainLayer = 253,
    ShirtFit = 254,
    SaintsRow1 = 153,
    SaintsRow2 = 256,
    RowWear0, RowWear1, RowWear2, RowWear3, RowWear4, RowWear5, RowWear6, RowWear7, RowWear8, RowWear9, RowWear10, RowWear11, RowWear12, RowWear13, RowWear14, RowWear15, RowWear16, RowWear17, RowWear18, RowWear19,
    RowPrimary, RowSecondary, RowTrim, RowMetal,
    HairLength = 255,
    FrontLeftWheel = 208,
    FrontRightWheel = 209,
    RearLeftWheel = 210,
    RearRightWheel = 211,

    ShapeShoulders = 188,
    ShapeLeftArm = 189,
    ShapeRightArm = 190,
    ShapeLeftThigh = 191,
    ShapeRightThigh = 192,
    ShapeMuscle = 193,

}

#[derive(Clone, Copy, Debug)]
pub struct OptionDefinition {
    pub title: &'static str,
    pub description: &'static str,
    pub submenu: Option<EditSkaterMenu>,
    pub kind: &'static str,
}

impl EditSkaterOption {
    pub(crate) fn graphic_slot(self) -> Option<usize> {
        match self {
            Self::Graphic1 => Some(0),
            Self::Graphic2 => Some(1),
            Self::Graphic3 => Some(2),
            Self::Graphic4 => Some(3),
            Self::Graphic5=>Some(4),Self::Graphic6=>Some(5),Self::Graphic7=>Some(6),Self::Graphic8=>Some(7),
            _ => None,
        }
    }
    /// Constructor8267ccf8 initializes these fields in option ordinal order.
    pub fn definition(self) -> OptionDefinition {
        use EditSkaterMenu as M;
        match self {
            Self::LogoStock | Self::LogoSkate3 | Self::LogoLocal => OptionDefinition {
                title: match self { Self::LogoStock => "#Skate 2", Self::LogoSkate3 => "#Skate 3", _ => "#Custom Graphics" },
                description: "#", submenu: None, kind: "option",
            },
            Self::LogoFront | Self::LogoBack | Self::LogoLeft | Self::LogoRight => OptionDefinition {
                title: match self { Self::LogoFront => "#Front", Self::LogoBack => "#Back", Self::LogoLeft => "#Left", _ => "#Right" },
                description: "#", submenu: None, kind: "option",
            },
            Self::CustomGraphics => OptionDefinition {
                title: "#Custom Graphics", description: "#Manage saved graphics.",
                submenu: Some(M::CustomGraphics), kind: "option",
            },
            Self::Graphic1 | Self::Graphic2 | Self::Graphic3 | Self::Graphic4 | Self::Graphic5 | Self::Graphic6 | Self::Graphic7 | Self::Graphic8 => OptionDefinition {
                title: ["#Graphic 1", "#Graphic 2", "#Graphic 3", "#Graphic 4","#Graphic 5","#Graphic 6","#Graphic 7","#Graphic 8"][self.graphic_slot().expect("graphic slot")],
                description: "#", submenu: None, kind: "option",
            },
            Self::GraphicAdd | Self::GraphicReplace | Self::GraphicDelete => OptionDefinition {
                title: match self { Self::GraphicAdd => "#Add New", Self::GraphicReplace => "#Replace", _ => "#Delete" },
                description: "#", submenu: None, kind: "option",
            },
            Self::Gestures => OptionDefinition {
                title: "#Gestures",
                description: "#Assign a gesture to each direction.",
                submenu: Some(M::Gestures),
                kind: "option",
            },
            Self::IdleAnimation => OptionDefinition {
                title: "#Idle Animation",
                description: "#Choose the standing idle in Edit Skater.",
                submenu: None,
                kind: "category",
            },
            Self::FacialAnimation => OptionDefinition {
                title: "#Facial Animation",
                description: "#Preview and choose the facial expressions used in gameplay.",
                submenu: None,
                kind: "category",
            },
            Self::GesturePreset => OptionDefinition {
                title:"#Gesture Preset", description:"#Assign four gestures at once. Edit individual directions below.",submenu:None,kind:"selector"
            },
            Self::GestureSet => OptionDefinition {
                title: "#Gesture Set",
                description: "#Choose the gesture set and assign each direction below.",
                submenu: None,
                kind: "selector",
            },
            Self::Skate3Physics => OptionDefinition {
                title: "#Skate 3 Physics",
                description: "#The skate style, posture, trucks and wheels of the Skate 3 physics mode.",
                submenu: Some(M::Skate3Physics),
                kind: "option",
            },
            // Skate 3's own descriptions, from the linked data.
            Self::Skate3Style => OptionDefinition {
                title: "#Style",
                description: "ID_CAC_EDIT_STYLE_DESC",
                submenu: None,
                kind: "selector",
            },
            Self::Skate3Posture => OptionDefinition {
                title: "#Posture",
                description: "ID_CAC_EDIT_POSTURE_DESC",
                submenu: None,
                kind: "selector",
            },
            Self::Skate3Trucks => OptionDefinition {
                title: "ID_CAC_LABEL_TRUCK_TIGHTNESS",
                description: "ID_CAC_LABEL_TRUCK_DESC",
                submenu: None,
                kind: "slider",
            },
            Self::Skate3Wheels => OptionDefinition {
                title: "ID_CAC_LABEL_WHEEL_STIFFNESS",
                description: "ID_CAC_LABEL_WHEEL_DESC",
                submenu: None,
                kind: "slider",
            },
            Self::BackAlleyPete => OptionDefinition {
                title: "ID_CAC_BACKALLEY_PETES_TITLE",
                description: "ID_CAC_BACKALLEY_PETES_DESC",
                submenu: Some(M::BackAlleyPete),
                kind: "option",
            },
            Self::SlappysMerch => OptionDefinition {
                title: "ID_CAC_SLAPPYS_MERCH_TITLE",
                description: "ID_CAC_SLAPPYS_MERCH_DESC",
                submenu: Some(M::Slappys),
                kind: "option",
            },
            Self::Accessories => OptionDefinition {
                title: "ID_CAC_ACCESSORIES_TITLE",
                description: "0",
                submenu: Some(M::Accessories),
                kind: "list",
            },
            Self::Skateboards => OptionDefinition {
                title: "ID_CAC_SKATEBOARDS_TITLE",
                description: "0",
                submenu: Some(M::Skateboards),
                kind: "list",
            },
            Self::Hats => OptionDefinition {
                title: "ID_CAC_HATS_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::TShirts => OptionDefinition {
                title: "ID_CAC_TSHIRTS_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::ButtonShirts => OptionDefinition {
                title: "ID_CAC_BUTTONSHIRTS_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Hoodies => OptionDefinition {
                title: "ID_CAC_HOODIES_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Jackets => OptionDefinition {
                title: "ID_CAC_JACKETS_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Sweaters => OptionDefinition {
                title: "ID_CAC_SWEATERS_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Legs => OptionDefinition {
                title: "ID_CAC_LEGS_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Shoes => OptionDefinition {
                title: "ID_CAC_SHOES_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Socks => OptionDefinition {
                title: "ID_CAC_SOCKS_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Glasses => OptionDefinition {
                title: "ID_CAC_GLASSES_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Wrist => OptionDefinition {
                title: "ID_CAC_WRIST_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Grips => OptionDefinition {
                title: "#Grips",
                description: "0",
                submenu: None,
                kind: "option",
            },
            Self::Boards => OptionDefinition {
                title: "ID_CAC_BOARDS_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Trucks => OptionDefinition {
                title: "ID_CAC_TRUCKS_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Wheels => OptionDefinition {
                title: "ID_CAC_WHEELS_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::BoardGraphics => OptionDefinition {
                title: "ID_CAC_BOARDGRAPHICS_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Tattoos => OptionDefinition {
                title: "ID_CAC_TATTOOS_TITLE",
                description: "0",
                submenu: Some(M::Tattoos),
                kind: "list",
            },
            Self::PiercingEars => OptionDefinition {
                title: "#Ears",
                description: "0",
                submenu: Some(M::PiercingEars),
                kind: "list",
            },
            Self::PiercingEyebrows => OptionDefinition {
                title: "#Eyebrows",
                description: "0",
                submenu: Some(M::PiercingEyebrows),
                kind: "list",
            },
            Self::PiercingNose => OptionDefinition {
                title: "#Nose",
                description: "0",
                submenu: Some(M::PiercingNose),
                kind: "list",
            },
            Self::PiercingMouth => OptionDefinition {
                title: "#Mouth",
                description: "0",
                submenu: Some(M::PiercingMouth),
                kind: "list",
            },
            Self::PiercingsLipBottomMiddle => OptionDefinition {
                title: "#Lip Bottom Middle",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::PiercingsBridge => OptionDefinition {
                title: "#Bridge",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::PiercingsSeptum => OptionDefinition {
                title: "#Septum",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::PiercingsLipBottomLeft => OptionDefinition {
                title: "#Lip Bottom Left",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::PiercingsLipBottomRight => OptionDefinition {
                title: "#Lip Bottom Right",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::PiercingsLipTopLeft => OptionDefinition {
                title: "#Lip Top Left",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::PiercingsLipTopRight => OptionDefinition {
                title: "#Lip Top Right",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Piercings => OptionDefinition {
                title: "ID_CAC_PIERCINGS_TITLE",
                description: "0",
                submenu: Some(M::Piercings),
                kind: "list",
            },
            Self::PiercingsDEBUG => OptionDefinition {
                title: "ID_CAC_PIERCINGS_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::LeftHelix | Self::RightHelix | Self::LeftTragus | Self::RightTragus
            | Self::LeftSecondLobe | Self::RightSecondLobe => OptionDefinition {
                title: match self {
                    Self::LeftHelix => "#Left Helix",
                    Self::RightHelix => "#Right Helix",
                    Self::LeftTragus => "#Left Tragus",
                    Self::RightTragus => "#Right Tragus",
                    Self::LeftSecondLobe => "#Left Second Lobe",
                    _ => "#Right Second Lobe",
                },
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::PiercingsLE => OptionDefinition {
                title: "ID_CAC_PIERCINGS_LEFTEAR_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::PiercingsRE => OptionDefinition {
                title: "ID_CAC_PIERCINGS_RIGHTEAR_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::PiercingsLB => OptionDefinition {
                title: "ID_CAC_PIERCINGS_LEFTBROW_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::PiercingsRB => OptionDefinition {
                title: "ID_CAC_PIERCINGS_RIGHTBROW_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::PiercingsLN => OptionDefinition {
                title: "ID_CAC_PIERCINGS_LEFTNOSE_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::PiercingsMN => OptionDefinition {
                title: "ID_CAC_PIERCINGS_MIDDLENOSE_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::PiercingsRN => OptionDefinition {
                title: "ID_CAC_PIERCINGS_RIGHTNOSE_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::PiercingsLip => OptionDefinition {
                title: "ID_CAC_PIERCINGS_LIP_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Necklaces => OptionDefinition {
                title: "ID_CAC_NECKLACES_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Backpacks => OptionDefinition {
                title: "#Backpacks",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::WalletChains => OptionDefinition {
                title: "#Wallet Chains",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Rings => OptionDefinition {
                title: "ID_CAC_RINGS_TITLE",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Finished => OptionDefinition {
                title: "ID_CAC_FINISHED_TITLE",
                description: "0",
                submenu: None,
                kind: "list",
            },
            Self::EditSkaterStyle => OptionDefinition {
                title: "ID_CAC_SKATE_STYLE_TITLE",
                description: "ID_CAC_SKATE_STYLE_DESC",
                submenu: Some(M::EditSkaterStyle),
                kind: "option",
            },
            Self::Board => OptionDefinition {
                title: "#Board",
                description: "#Adjust your trucks, wheels and board dimensions.",
                submenu: Some(M::Board),
                kind: "option",
            },
            Self::BoardLength => OptionDefinition {
                title: "#Board Length",
                description: "#Scale the board setup from nose to tail.",
                submenu: None,
                kind: "slider",
            },
            Self::BoardWidth => OptionDefinition {
                title: "#Board Width",
                description: "#Scale the board setup across the deck.",
                submenu: None,
                kind: "slider",
            },
            Self::EditTrucks => OptionDefinition {
                title: "ID_CAC_LABEL_TRUCK_TIGHTNESS",
                description: "ID_CAC_LABEL_TRUCK_DESC",
                submenu: None,
                kind: "slider",
            },
            Self::EditWheels => OptionDefinition {
                title: "ID_CAC_LABEL_WHEEL_STIFFNESS",
                description: "ID_CAC_LABEL_WHEEL_DESC",
                submenu: None,
                kind: "slider",
            },
            Self::EditGestureUp => OptionDefinition {
                title: "0",
                description: "ID_CAC_SKATE_GESTURE_DESC",
                submenu: None,
                kind: "category",
            },
            Self::EditGestureRight => OptionDefinition {
                title: "0",
                description: "ID_CAC_SKATE_GESTURE_DESC",
                submenu: None,
                kind: "category",
            },
            Self::EditGestureLeft => OptionDefinition {
                title: "0",
                description: "ID_CAC_SKATE_GESTURE_DESC",
                submenu: None,
                kind: "category",
            },
            Self::EditGestureDown => OptionDefinition {
                title: "0",
                description: "ID_CAC_SKATE_GESTURE_DESC",
                submenu: None,
                kind: "category",
            },
            Self::EditPosture => OptionDefinition {
                title: "ID_CAC_EDIT_POSTURE",
                description: "ID_CAC_EDIT_POSTURE_DESC",
                submenu: None,
                kind: "selector",
            },
            Self::EditStance => OptionDefinition {
                title: "ID_CAC_EDIT_STANCE",
                description: "ID_CAC_EDIT_STANCE_DESC",
                submenu: None,
                kind: "selector",
            },
            Self::Gender => OptionDefinition {
                title: "ID_CAC_CHOOSE_GENDER_TITLE",
                description: "0",
                submenu: None,
                kind: "list",
            },
            Self::FemaleModel => OptionDefinition {
                title: "#Female Model",
                description: "#Choose the female skater's body model.",
                submenu: None,
                kind: "selector",
            },
            Self::Skin => OptionDefinition {
                title: "ID_CAC_SKIN_TITLE",
                description: "0",
                submenu: Some(M::Skin),
                kind: "list",
            },
            Self::BodyShape => OptionDefinition {
                title: "ID_CAC_BODY_SHAPE_TITLE",
                description: "0",
                submenu: Some(M::BodyShape),
                kind: "list",
            },
            Self::HatHairs => OptionDefinition {
                title: "#Hat Hairs",
                description: "#Browse versions of hairstyles made to fit under hats.",
                submenu: None,
                kind: "selector",
            },
            Self::Hair => OptionDefinition {
                title: "ID_CAC_HAIR_TITLE",
                description: "0",
                submenu: Some(M::Hair),
                kind: "list",
            },
            Self::FacialHair => OptionDefinition {
                title: "ID_CAC_FACIAL_HAIR_TITLE",
                description: "0",
                submenu: Some(M::FacialHair),
                kind: "list",
            },
            Self::FaceDetails => OptionDefinition {
                title: "#Face Details",
                description: "#Customize skin details and makeup.",
                submenu: Some(M::FaceDetails),
                kind: "list",
            },
            Self::Freckles | Self::FaceScar | Self::Eyeliner | Self::FacePaint => OptionDefinition {
                title: match self {
                    Self::Freckles => "#Freckles",
                    Self::FaceScar => "#Scar",
                    Self::Eyeliner => "#Eyeliner",
                    _ => "#Face Paint",
                },
                description: "#Use left and right to adjust opacity. Select to pick a color.",
                submenu: None,
                kind: "selector",
            },
            Self::GripPattern => OptionDefinition {
                title: "#Grip Pattern",
                description: "#Choose a pattern or cutout for the top of the deck.",
                submenu: None,
                kind: "selector",
            },
            Self::PlyColour => OptionDefinition {
                title: "#Ply Color",
                description: "#Color the exposed wood on the edge and under the griptape.",
                submenu: None,
                kind: "selector",
            },
            Self::Underwear => OptionDefinition {
                title: "#Underwear",
                description: "#Choose the underwear shown by bottoms with a visible waistband.",
                submenu: Some(M::Underwear),
                kind: "list",
            },
            Self::Belts => OptionDefinition {
                title: "#Belts",
                description: "#Choose a strap and buckle for the skater's pants.",
                submenu: Some(M::Belts),
                kind: "list",
            },
            Self::BeltCut => OptionDefinition {
                title: "#Strap Style",
                description: "#Change the strap width, profile, loops and hardware.",
                submenu: None, kind: "selector",
            },
            Self::BeltStyle => OptionDefinition {
                title: "#Finish",
                description: "#Choose what to thread through the belt loops. Long tops can cover the belt.",
                submenu: None,
                kind: "selector",
            },
            Self::Buckles => OptionDefinition {
                title: "#Buckle",
                description: "#Choose a buckle for any strap.",
                submenu: Some(M::Buckles),
                kind: "option",
            },
            Self::BuckleTour | Self::BuckleMongo | Self::BuckleUnlimited | Self::BuckleClassic | Self::BuckleDiy | Self::BuckleSkitch | Self::BuckleUninsurable => {
                let (title, description) = match self {
                    Self::BuckleTour => ("#OCT / October", "#An October badge with inset lettering."),
                    Self::BuckleMongo => ("#MON / Taste the Mongo", "#A Taste the Mongo enamel badge."),
                    Self::BuckleUnlimited => ("#S2U / Unlimited", "#Enamel lettering on brushed metal."),
                    Self::BuckleClassic => ("#Classic Frame", "#A plain metal frame buckle."),
                    Self::BuckleDiy => ("#DIY", "#A hexagonal DIY plate."),
                    Self::BuckleSkitch => ("#Skitched Up", "#A Skitched Up badge."),
                    _ => ("#Uninsurable", "#An Uninsurable badge."),
                };
                OptionDefinition { title, description, submenu: None, kind: "list" }
            }
            Self::Studio => OptionDefinition {
                title: "#Backdrop", description: "#Switch between Pete's room and a plain studio.", submenu: None, kind: "selector",
            },
            Self::Clothes => OptionDefinition {
                title: "#Clothing", description: "#Browse tops, bottoms, headwear and shoes from all installed collections.", submenu: Some(M::Slappys), kind: "option",
            },
            Self::Outfits => OptionDefinition {
                title: "#Skater Slots", description: "#Save or load a whole skater, including the model and board.", submenu: Some(M::Outfits), kind: "option",
            },
            Self::UnderwearStyle => OptionDefinition {
                title: "#Style",
                description: "#Choose one pair to wear on its own or under bottoms.",
                submenu: None,
                kind: "selector",
            },
            Self::LeftCuff | Self::RightCuff => OptionDefinition {
                title: if self == Self::LeftCuff { "#Left Cuff" } else { "#Right Cuff" },
                description: "#Roll up this pant leg to show the skin or sock underneath.",
                submenu: None,
                kind: "selector",
            },
            Self::WaistHeight => OptionDefinition {
                title: "#Waist Height",
                description: "#Lower the bottoms or raise them back to their original height.",
                submenu: None,
                kind: "morph",
            },
            Self::GaugeSize => OptionDefinition {
                title: "#Size",
                description: "#Adjust the size of the jewelry.",
                submenu: None,
                kind: "morph",
            },
            Self::GaugeStyle => OptionDefinition {
                title: "#Jewelry",
                description: "#Choose a solid plug or an open tunnel.",
                submenu: None,
                kind: "selector",
            },
            Self::SecondIris => OptionDefinition {title:"#Second Eye",description:"#Override one iris. Off uses the same color for both eyes.",submenu:None,kind:"selector"},
            Self::Brows => OptionDefinition {title:"#Brow Tint",description:"#Tint the brows.",submenu:None,kind:"selector"},
            Self::Blush => OptionDefinition {title:"#Blush",description:"#Add color across both cheeks.",submenu:None,kind:"selector"},
            Self::LipTint => OptionDefinition {title:"#Lip Tint",description:"#Apply a lip color.",submenu:None,kind:"selector"},
            Self::FrontLeftWheel => OptionDefinition {title:"#Front Left Wheel",description:"#Pick a wheel color or restore the original finish.",submenu:None,kind:"selector"},
            Self::FrontRightWheel => OptionDefinition {title:"#Front Right Wheel",description:"#Pick a wheel color or restore the original finish.",submenu:None,kind:"selector"},
            Self::RearLeftWheel => OptionDefinition {title:"#Rear Left Wheel",description:"#Pick a wheel color or restore the original finish.",submenu:None,kind:"selector"},
            Self::RearRightWheel => OptionDefinition {title:"#Rear Right Wheel",description:"#Pick a wheel color or restore the original finish.",submenu:None,kind:"selector"},
            Self::WheelArt => OptionDefinition {title:"#Wheel Artwork",description:"#Wrap a gallery graphic around the wheel faces and tread.",submenu:None,kind:"selector"},
            Self::TruckArt => OptionDefinition {title:"#Truck Artwork",description:"#Wrap a gallery graphic around both trucks and baseplates.",submenu:None,kind:"selector"},
            Self::SaintsRow1 => OptionDefinition {title:"#Saints Row 1",description:"0",submenu:Some(M::Hair),kind:"option"},
            Self::SaintsRow2 => OptionDefinition {title:"#Saints Row 2",description:"0",submenu:Some(M::Hair),kind:"option"},
            Self::RowWear0 => OptionDefinition {title:"#Pimp Hat",description:"#Browse with left and right. Press A for Materials.",submenu:None,kind:"selector"},
            Self::RowWear1 => OptionDefinition {title:"#Pimp Coat",description:"#Browse with left and right. Press A for Materials.",submenu:None,kind:"selector"},
            Self::RowWear2 => OptionDefinition {title:"#Lobe L",description:"0",submenu:None,kind:"selector"},
            Self::RowWear3 => OptionDefinition {title:"#Lobe R",description:"0",submenu:None,kind:"selector"},
            Self::RowWear4 => OptionDefinition {title:"#Mid Ear L",description:"0",submenu:None,kind:"selector"},
            Self::RowWear5 => OptionDefinition {title:"#Mid Ear R",description:"0",submenu:None,kind:"selector"},
            Self::RowWear6 => OptionDefinition {title:"#Top Ear L",description:"0",submenu:None,kind:"selector"},
            Self::RowWear7 => OptionDefinition {title:"#Top Ear R",description:"0",submenu:None,kind:"selector"},
            Self::RowWear8 => OptionDefinition {title:"#Brow L",description:"0",submenu:None,kind:"selector"},
            Self::RowWear9 => OptionDefinition {title:"#Brow R",description:"0",submenu:None,kind:"selector"},
            Self::RowWear10 => OptionDefinition {title:"#Nostril L",description:"0",submenu:None,kind:"selector"},
            Self::RowWear11 => OptionDefinition {title:"#Septum",description:"0",submenu:None,kind:"selector"},
            Self::RowWear12 => OptionDefinition {title:"#Nostril R",description:"0",submenu:None,kind:"selector"},
            Self::RowWear13 => OptionDefinition {title:"#Lower Lip L",description:"0",submenu:None,kind:"selector"},
            Self::RowWear14 => OptionDefinition {title:"#Lower Lip R",description:"0",submenu:None,kind:"selector"},
            Self::RowWear15 => OptionDefinition {title:"#Upper Lip L",description:"0",submenu:None,kind:"selector"},
            Self::RowWear16 => OptionDefinition {title:"#Upper Lip R",description:"0",submenu:None,kind:"selector"},
            Self::RowWear17 => OptionDefinition {title:"#Labret",description:"0",submenu:None,kind:"selector"},
            Self::RowWear18 => OptionDefinition {title:"#Bridge",description:"0",submenu:None,kind:"selector"},
            Self::RowWear19 => OptionDefinition {title:"#Belt",description:"#Choose a belt and press A to customize.",submenu:None,kind:"selector"},
            Self::RowPrimary => OptionDefinition {title:"#Primary",description:"0",submenu:None,kind:"selector"},
            Self::RowSecondary => OptionDefinition {title:"#Secondary",description:"0",submenu:None,kind:"selector"},
            Self::RowTrim => OptionDefinition {title:"#Accent",description:"0",submenu:None,kind:"selector"},
            Self::RowMetal => OptionDefinition {title:"#Metal Finish",description:"0",submenu:None,kind:"selector"},
            Self::HairLength => OptionDefinition {title:"#Hair Length",description:"#Adjust the length of the imported hair.",submenu:None,kind:"selector"},
            Self::HatArt => OptionDefinition {title:"#Hat Artwork",description:"#Print a gallery graphic on the front of the hat.",submenu:None,kind:"selector"},
            Self::GripArt => OptionDefinition {title:"#Grip Artwork",description:"#Print a custom graphic or cut its silhouette through the tape.",submenu:None,kind:"selector"},
            Self::BoltHead => OptionDefinition {title:"#Bolt Heads",description:"#Select the finish on the mounting hardware.",submenu:None,kind:"selector"},
            Self::WalkBank => OptionDefinition {title:"#Walking",description:"#Choose an easy, standard or brisk walking stride.",submenu:None,kind:"selector"},
            Self::RunBank => OptionDefinition {title:"#Running",description:"#Blend toward a jog, standard run or sprint.",submenu:None,kind:"selector"},
            Self::ProKickflip => OptionDefinition {title:"#Kickflip",description:"#Choose a retail kickflip animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::ProTre => OptionDefinition {title:"#360 Flip",description:"#Choose a retail 360 flip animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::ProVarialHeel => OptionDefinition {title:"#Varial Heelflip",description:"#Choose a retail varial heelflip animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::ProFsShuv => OptionDefinition {title:"#FS Pop Shuvit",description:"#Choose a retail fs pop shuvit animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::ProManual => OptionDefinition {title:"#Manual",description:"#Choose a retail manual animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::ProNoseManual => OptionDefinition {title:"#Nose Manual",description:"#Choose a retail nose manual animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::ProNoseBrake => OptionDefinition {title:"#Nose Brake",description:"#Choose a retail nose brake animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::ProBsFeeble => OptionDefinition {title:"#BS Feeble",description:"#Choose a retail bs feeble animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::ProFsFeeble => OptionDefinition {title:"#FS Feeble",description:"#Choose a retail fs feeble animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::ProSmith => OptionDefinition {title:"#BS Smith",description:"#Choose a retail bs smith animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::ProTail => OptionDefinition {title:"#BS Tailslide",description:"#Choose a retail bs tailslide animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::ProBoard => OptionDefinition {title:"#BS Board",description:"#Choose a retail bs boardslide animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::ProStale => OptionDefinition {title:"#Stalefish",description:"#Choose a retail stalefish animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::ProChrist => OptionDefinition {title:"#Christ Air",description:"#Choose a retail christ air animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::ProRocket => OptionDefinition {title:"#Rocket Air",description:"#Choose a retail rocket air animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::RunMount => OptionDefinition {title:"#Running Mount", description:"#Choose the retail or October running mount for both feet.",submenu:None,kind:"selector"},
            Self::AirMount => OptionDefinition {title:"#Air Mount", description:"#Choose the retail or October airborne board mount.",submenu:None,kind:"selector"},
            Self::ProStationary => OptionDefinition {title:"#Stationary Idle", description:"#Click the left stick while stopped or coasting to play this idle.",submenu:None,kind:"selector"},
            Self::DeckShape => OptionDefinition {title:"#Deck Shape",description:"#Change the deck outline. Truck positions and physics stay as set.",submenu:None,kind:"selector"},
            Self::DeckWear => OptionDefinition { title:"#Board Wear",description:"#Choose a fixed finish or let wear build up while skating.",submenu:None,kind:"selector" },
            Self::UndershirtTint => OptionDefinition {
                title: "#Shirt Tint", description: "#Adjust the color of the inner shirt independently of your outer layer.",
                submenu: None, kind: "selector",
            },
            Self::ShirtFit => OptionDefinition {title:"#Fitment",description:"#Change the shirt hem. Fully raise a supported waistband to unlock Tucked.",submenu:None,kind:"selector"},
            Self::ChainLayer => OptionDefinition {title:"#Chain Layer",description:"#Wear the chain outside your coat or tuck it underneath. Open the coat to show it.",submenu:None,kind:"selector"},
            Self::Zipper => OptionDefinition {title:"#Zipper",description:"#Close an open jacket or zip hoodie from the hem up.",submenu:None,kind:"selector"},
            Self::LeftSleeve => OptionDefinition {title:"#Left Sleeve",description:"#Roll the left sleeve toward the elbow.",submenu:None,kind:"selector"},
            Self::RightSleeve => OptionDefinition {title:"#Right Sleeve",description:"#Roll the right sleeve toward the elbow.",submenu:None,kind:"selector"},
            Self::EyeShadow => OptionDefinition {title:"#Eye Shadow",description:"#Adjust the shade along the upper eyelids.",submenu:None,kind:"selector"},
            Self::Moustache => OptionDefinition {title:"#Moustache",description:"#Set the colour and density above the upper lip.",submenu:None,kind:"selector"},
            Self::Goatee => OptionDefinition {title:"#Goatee",description:"#Set chin hair colour and density.",submenu:None,kind:"selector"},
            Self::Sideburns => OptionDefinition {title:"#Sideburns",description:"#Blend sideburns down the sides of the face.",submenu:None,kind:"selector"},
            Self::Stubble => OptionDefinition {title:"#Stubble",description:"#Set the shade and density of stubble along the chin and jaw.",submenu:None,kind:"selector"},
            Self::ProLanding => OptionDefinition {title:"#Hard Landing",description:"#Choose a retail hard landing animation for your skater in Skate 2 physics.",submenu:None,kind:"selector"},
            Self::RestBank => OptionDefinition {title:"#Standing",description:"#Change the pace of the standing idle.",submenu:None,kind:"selector"},
            Self::BoltColour => OptionDefinition {
                title: "#Bolt Color",
                description: "#Color the eight bolts that hold the trucks to the deck.",
                submenu: None,
                kind: "selector",
            },
            Self::FaceMod => OptionDefinition {
                title: "ID_CAC_FACE_MODIFICATION_TITLE",
                description: "0",
                submenu: Some(M::FaceMod),
                kind: "list",
            },
            Self::SkinColourDarkness => OptionDefinition {
                title: "ID_CAC_SKIN_COLOUR_TITLE",
                description: "0",
                submenu: None,
                kind: "color",
            },
            Self::SkinTone => OptionDefinition {
                title: "ID_CAC_SKIN_TONE",
                description: "0",
                submenu: None,
                kind: "selector",
            },
            Self::BodyShapeSize => OptionDefinition {
                title: "ID_CAC_BODY_SHAPE_SIZE",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::BodyShapeThin => OptionDefinition {
                title: "#Slimness",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::BodyShapeHeight => OptionDefinition {
                title: "#Height",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::BodyShapeWidth => OptionDefinition {
                title: "#Body Width",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::BodyShapeDepth => OptionDefinition {
                title: "#Body Depth",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::ShapeShoulders => OptionDefinition {title:"#Shoulder Width",description:"0",submenu:None,kind:"morph"},
            Self::ShapeLeftArm => OptionDefinition {title:"#Left Arm Length",description:"0",submenu:None,kind:"morph"},
            Self::ShapeRightArm => OptionDefinition {title:"#Right Arm Length",description:"0",submenu:None,kind:"morph"},
            Self::ShapeLeftThigh => OptionDefinition {title:"#Left Thigh Size",description:"0",submenu:None,kind:"morph"},
            Self::ShapeRightThigh => OptionDefinition {title:"#Right Thigh Size",description:"0",submenu:None,kind:"morph"},
            Self::ShapeMuscle => OptionDefinition {title:"#Muscle Mass",description:"0",submenu:None,kind:"morph"},
            Self::BodyShapeHead => OptionDefinition {
                title: "#Head Size",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::HairStyle => OptionDefinition {
                title: "ID_CAC_HAIR_STYLE",
                description: "0",
                submenu: None,
                kind: "selector",
            },
            Self::HairColour => OptionDefinition {
                title: "ID_CAC_HAIR_COLOUR",
                description: "0",
                submenu: None,
                kind: "color",
            },
            Self::FacialHairStyle => OptionDefinition {
                title: "ID_CAC_FACIAL_HAIR_STYLE",
                description: "0",
                submenu: None,
                kind: "selector",
            },
            Self::FacialHairColour => OptionDefinition {
                title: "ID_CAC_FACIAL_HAIR_COLOUR",
                description: "0",
                submenu: None,
                kind: "color",
            },
            Self::Eyes => OptionDefinition {
                title: "ID_CAC_EYES_TITLE",
                description: "0",
                submenu: Some(M::Eyes),
                kind: "list",
            },
            Self::Brow => OptionDefinition {
                title: "ID_CAC_BROW_TITLE",
                description: "0",
                submenu: Some(M::Brow),
                kind: "list",
            },
            Self::Nose => OptionDefinition {
                title: "ID_CAC_NOSE_TITLE",
                description: "0",
                submenu: Some(M::Nose),
                kind: "list",
            },
            Self::Jaw => OptionDefinition {
                title: "ID_CAC_JAW_TITLE",
                description: "0",
                submenu: Some(M::Jaw),
                kind: "list",
            },
            Self::Mouth => OptionDefinition {
                title: "ID_CAC_MOUTH_TITLE",
                description: "0",
                submenu: Some(M::Mouth),
                kind: "list",
            },
            Self::Chin => OptionDefinition {
                title: "ID_CAC_CHIN_TITLE",
                description: "0",
                submenu: Some(M::Chin),
                kind: "list",
            },
            Self::Ethnicity => OptionDefinition {
                title: "ID_CAC_PRESETS_TITLE",
                description: "0",
                submenu: Some(M::Ethnicity),
                kind: "list",
            },
            Self::EyesColour => OptionDefinition {
                title: "ID_CAC_EYES_COLOUR",
                description: "0",
                submenu: None,
                kind: "color",
            },
            Self::EyesRotation => OptionDefinition {
                title: "ID_CAC_EYES_ROTATION",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::EyesWidth => OptionDefinition {
                title: "ID_CAC_EYES_WIDTH",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::EyesHeight => OptionDefinition {
                title: "ID_CAC_EYES_HEIGHT",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::BrowStyle => OptionDefinition {
                title: "ID_CAC_BROW_STYLE",
                description: "0",
                submenu: None,
                kind: "selector",
            },
            Self::BrowProfile => OptionDefinition {
                title: "ID_CAC_BROW_PROFILE",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::BrowRotation => OptionDefinition {
                title: "ID_CAC_BROW_ROTATION",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::BrowHeight => OptionDefinition {
                title: "ID_CAC_BROW_HEIGHT",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::NoseLength => OptionDefinition {
                title: "ID_CAC_NOSE_LENGTH",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::NoseWidth => OptionDefinition {
                title: "ID_CAC_NOSE_WIDTH",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::NoseHeight => OptionDefinition {
                title: "ID_CAC_NOSE_HEIGHT",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::NoseCurve => OptionDefinition {
                title: "ID_CAC_NOSE_CURVE",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::JawDefinition => OptionDefinition {
                title: "ID_CAC_JAW_DEFINITION",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::JawRoundness => OptionDefinition {
                title: "ID_CAC_JAW_ROUNDNESS",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::MouthWidth => OptionDefinition {
                title: "ID_CAC_MOUTH_WIDTH",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::MouthHeight => OptionDefinition {
                title: "ID_CAC_MOUTH_HEIGHT",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::MouthFullness => OptionDefinition {
                title: "ID_CAC_MOUTH_FULLNESS",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::MouthSmile => OptionDefinition {
                title: "ID_CAC_MOUTH_SMILE",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::ChinFullness => OptionDefinition {
                title: "ID_CAC_CHIN_LENGTH",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::EthnicityPresets => OptionDefinition {
                title: "0",
                description: "0",
                submenu: None,
                kind: "category",
            },
            Self::EthnicityAfrican => OptionDefinition {
                title: "ID_CAC_ETHNICITY_AFRICAN",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::EthnicityAsian => OptionDefinition {
                title: "ID_CAC_ETHNICITY_ASIAN",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::EthnicityCaucasian => OptionDefinition {
                title: "ID_CAC_ETHNICITY_CAUCASIAN",
                description: "0",
                submenu: None,
                kind: "morph",
            },
            Self::OutfitSlot => OptionDefinition { title:"#Skater Slot", description:"#Browse to preview. Load Skater keeps the change. Back restores your current look.", submenu:None, kind:"selector" },
            Self::OutfitSave => OptionDefinition { title:"#Save Current", description:"#Save the equipped selection, ignoring the preview. Press twice to replace a saved slot.", submenu:None, kind:"option" },
            Self::RestoreDefaults => OptionDefinition { title:"#Restore Defaults", description:"#Press twice to start fresh with the current gender. Saved slots and owned items are kept.", submenu:None, kind:"option" },
            Self::OutfitLoad => OptionDefinition { title:"#Load Skater", description:"#Restore this model, appearance, style and board. Missing or locked items cancel the load.", submenu:None, kind:"option" },
            Self::PartUndo => OptionDefinition {
                title: "ID_CAC_MORPHING_UNDO",
                description: "0",
                submenu: None,
                kind: "option",
            },
            Self::RestoreBodyDefaults => OptionDefinition {
                title: "#Restore Defaults",
                description: "0",
                submenu: None,
                kind: "option",
            },
            Self::MorphingUndo => OptionDefinition {
                title: "ID_CAC_MORPHING_UNDO",
                description: "0",
                submenu: None,
                kind: "option",
            },
            Self::WearStylesColour => OptionDefinition {
                title: "ID_CAC_WEARSTYLES_COLOUR",
                description: "0",
                submenu: None,
                kind: "color",
            },
            Self::WearStylesStyle => OptionDefinition {
                title: "ID_CAC_WEARSTYLES_STYLE",
                description: "0",
                submenu: None,
                kind: "category",
            },
            Self::WearStylesGraphic => OptionDefinition {
                title: "ID_CAC_WEARSTYLES_GRAPHIC",
                description: "0",
                submenu: Some(M::GraphicThumbnails),
                kind: "option",
            },
            Self::WearStylesAccept => OptionDefinition {
                title: "ID_CAC_WEARSTYLES_ACCEPT",
                description: "0",
                submenu: None,
                kind: "option",
            },
            Self::WearStylesFilter => OptionDefinition {
                title: "ID_CAC_WEARSTYLES_COLOUR",
                description: "0",
                submenu: None,
                kind: "color",
            },
            Self::FilterAll => OptionDefinition {
                title: "ID_CAC_FILTER_ALL",
                description: "0",
                submenu: None,
                kind: "list",
            },
            Self::FilterNew => OptionDefinition {
                title: "ID_CAC_FILTER_NEW",
                description: "0",
                submenu: None,
                kind: "list",
            },
            Self::FilterOwned => OptionDefinition {
                title: "ID_CAC_FILTER_OWNED",
                description: "0",
                submenu: None,
                kind: "list",
            },
            Self::FilterBrands => OptionDefinition {
                title: "ID_CAC_FILTER_BRANDS",
                description: "0",
                submenu: Some(M::BrandFilters),
                kind: "list",
            },
            Self::FilterLocked => OptionDefinition {
                title: "ID_CAC_FILTER_LOCKED",
                description: "0",
                submenu: None,
                kind: "list",
            },
            Self::FilterDLC => OptionDefinition {
                title: "ID_CAC_FILTER_DLC",
                description: "0",
                submenu: None,
                kind: "list",
            },
            Self::Skate2Merchandise => OptionDefinition {
                title: "#Skate 2",
                description: "ID_CAC_SLAPPYS_MERCH_DESC",
                submenu: Some(M::Slappys),
                kind: "option",
            },
            Self::Skate3Merchandise => OptionDefinition {
                title: "#Skate 3",
                description: "ID_CAC_SLAPPYS_MERCH_DESC",
                submenu: Some(M::Slappys),
                kind: "option",
            },
            Self::MouthAccessories => OptionDefinition {
                title: "#Mouth Accessories",
                description: "0",
                submenu: Some(M::PartThumbnails),
                kind: "list",
            },
            Self::Skate2NpcMerchandise => OptionDefinition {
                title: "#Skate 2 NPC",
                description: "0",
                submenu: Some(M::Slappys),
                kind: "option",
            },
            Self::Skate1Merchandise => OptionDefinition {
                title: "#Skate 1",
                description: "#Browse imported Skate 1 tops, bottoms and shoes.",
                submenu: Some(M::Slappys),
                kind: "option",
            },
            Self::Skate2BetaMerchandise => OptionDefinition {
                title: "#Skate 2 Beta",
                description: "ID_CAC_SLAPPYS_MERCH_DESC",
                submenu: Some(M::Slappys),
                kind: "option",
            },
            Self::Skate3BetaMerchandise => OptionDefinition {
                title: "#Skate 3 Beta",
                description: "ID_CAC_SLAPPYS_MERCH_DESC",
                submenu: Some(M::Slappys),
                kind: "option",
            },
            Self::Skate2Hair => OptionDefinition {
                title: "#Skate 2",
                description: "0",
                submenu: Some(M::Hair),
                kind: "option",
            },
            Self::Skate3Hair => OptionDefinition {
                title: "#Skate 3",
                description: "0",
                submenu: Some(M::Hair),
                kind: "option",
            },
        }
    }
}

impl EditSkaterOption {
    pub(crate) fn material_channel(self)->Option<usize> {
        (self as usize).checked_sub(Self::RowPrimary as usize).filter(|&v|v<4)
    }
    pub(crate) fn row_wear(self) -> Option<usize> {
        (self as usize).checked_sub(Self::RowWear0 as usize).filter(|&i| i < crate::stilwater::WEAR.len())
    }
}

impl EditSkaterMenu {
    pub const fn is_tattoo_menu(self) -> bool {
        matches!(self, Self::Tattoos | Self::TattooSources | Self::TattooThumbnails | Self::TattooAdjust)
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Shops => "ID_CAC_SHOPS_TITLE",
            Self::Slappys => "ID_CAC_MAINMENU_TITLE",
            Self::Accessories => "ID_CAC_ACCESSORIES_TITLE",
            Self::Skateboards => "ID_CAC_SKATEBOARDS_TITLE",
            Self::Tattoos => "ID_CAC_TATTOOS_TITLE",
            Self::Piercings => "ID_CAC_PIERCINGS_TITLE",
            Self::PiercingEars => "#Ears",
            Self::PiercingEyebrows => "#Eyebrows",
            Self::PiercingNose => "#Nose",
            Self::PiercingMouth => "#Mouth",
            Self::PartThumbnails => "ID_CAC_THUMBNAILS_TITLE",
            Self::TattooThumbnails => "ID_CAC_THUMBNAILS_TITLE",
            Self::GraphicThumbnails => "ID_CAC_THUMBNAILS_TITLE",
            Self::EditSkaterMain => "ID_CAC_EDITSKATER_TITLE",
            Self::EditSkaterStyle => "ID_CAC_SKATE_STYLE_TITLE",
            Self::Gestures => "#Gestures",
            Self::CustomGraphics | Self::GraphicSlot => "#Custom Graphics",
            Self::LogoSources => "#Add Logo",
            Self::LogoLocation => "#Graphic Location",
            Self::GraphicAdjust => "#Graphic Adjust",
            Self::TattooAdjust => "#Tattoo Adjust",
            Self::TattooSources => "ID_CAC_TATTOOS_TITLE",
            Self::BackAlleyPete => "ID_CAC_BODY_MODIFICATION_TITLE",
            Self::Skin => "ID_CAC_SKIN_TITLE",
            Self::BodyShape => "ID_CAC_BODY_SHAPE_TITLE",
            Self::Hair => "ID_CAC_HAIR_TITLE",
            Self::FacialHair => "ID_CAC_FACIAL_HAIR_TITLE",
            Self::FaceMod => "ID_CAC_FACE_MODIFICATION_TITLE",
            Self::FaceDetails => "#Face Details",
            Self::EarStretch => "#Stretched Ear",
            Self::Underwear => "#Underwear",
            Self::Belts => "#Belts",
            Self::PiercingSources => "ID_CAC_PIERCINGS_TITLE",
            Self::BeltSources => "#Belts",
            Self::RowMaterials => "#Materials",
            Self::Outfits => "#Skater Slots",
            Self::Buckles => "#Belt Buckles",
            Self::Eyes => "ID_CAC_EYES_TITLE",
            Self::Brow => "ID_CAC_BROW_TITLE",
            Self::Nose => "ID_CAC_NOSE_TITLE",
            Self::Jaw => "ID_CAC_JAW_TITLE",
            Self::Mouth => "ID_CAC_MOUTH_TITLE",
            Self::Chin => "ID_CAC_CHIN_TITLE",
            Self::Ethnicity => "ID_CAC_PRESETS_TITLE",
            Self::WearStyles => "ID_CAC_WEAR_STYLES_TITLE",
            Self::Filters => "ID_CAC_FILTERS_TITLE",
            Self::BrandFilters => "ID_CAC_BRAND_FILTERS_TITLE",
            Self::MerchandisePools => "ID_CAC_SLAPPYS_MERCH_TITLE",
            Self::Skate3Physics => "#Skate 3 Physics",
            Self::Board => "#Board",
            Self::HairPools => "ID_CAC_HAIR_TITLE",
        }
    }
    pub const fn movie_mode(self) -> &'static str {
        match self {
            Self::Shops => "list",
            Self::Slappys => "list",
            Self::Accessories => "list",
            Self::Skateboards => "list",
            Self::Tattoos | Self::TattooSources | Self::TattooAdjust => "list",
            Self::Piercings | Self::PiercingEars | Self::PiercingEyebrows | Self::PiercingNose | Self::PiercingMouth => "list",
            Self::PartThumbnails => "thumbs",
            Self::TattooThumbnails => "thumbs",
            Self::GraphicThumbnails => "thumbs",
            Self::EditSkaterMain | Self::Outfits | Self::RowMaterials => "morph",
            Self::EditSkaterStyle => "morph",
            Self::Gestures => "style",
            Self::BackAlleyPete => "list",
            Self::Skin => "morph",
            Self::BodyShape => "morph",
            Self::Hair => "morph",
            Self::FacialHair => "morph",
            Self::FaceMod => "list",
            Self::FaceDetails | Self::EarStretch | Self::Underwear | Self::Belts => "morph",
            Self::Buckles => "list",
            Self::Eyes => "morph",
            Self::Brow => "morph",
            Self::Nose => "morph",
            Self::Jaw => "morph",
            Self::Mouth => "morph",
            Self::Chin => "morph",
            Self::Ethnicity => "morph",
            Self::WearStyles => "morph",
            Self::Filters => "list",
            Self::BrandFilters => "list",
            Self::MerchandisePools => "list",
            Self::Skate3Physics | Self::Board => "morph",
            Self::CustomGraphics | Self::GraphicSlot | Self::LogoSources | Self::LogoLocation | Self::GraphicAdjust => "list",
            Self::PiercingSources | Self::BeltSources | Self::HairPools => "list",
        }
    }
    pub const fn banner(self) -> &'static str {
        match self {
            Self::Shops => "none",
            Self::Slappys => "slappys",
            Self::Accessories => "slappys",
            Self::Skateboards => "slappys",
            Self::Tattoos | Self::TattooSources | Self::TattooAdjust => "petes",
            Self::Piercings | Self::PiercingEars | Self::PiercingEyebrows | Self::PiercingNose | Self::PiercingMouth => "slappys",
            Self::PartThumbnails => "slappys",
            Self::TattooThumbnails => "petes",
            Self::GraphicThumbnails => "slappys",
            Self::EditSkaterMain | Self::Outfits | Self::RowMaterials => "none",
            Self::EditSkaterStyle => "none",
            Self::BackAlleyPete => "petes",
            Self::Skin => "petes",
            Self::BodyShape => "petes",
            Self::Hair => "petes",
            Self::FacialHair => "petes",
            Self::FaceMod | Self::FaceDetails => "petes",
            Self::Eyes => "petes",
            Self::Brow => "petes",
            Self::Nose => "petes",
            Self::Jaw => "petes",
            Self::Mouth => "petes",
            Self::Chin => "petes",
            Self::Ethnicity => "petes",
            Self::WearStyles | Self::EarStretch | Self::Underwear | Self::Belts | Self::Buckles => "slappys",
            Self::Filters => "slappys",
            Self::BrandFilters => "slappys",
            Self::MerchandisePools => "slappys",
            Self::Skate3Physics | Self::Board | Self::Gestures => "none",
            Self::CustomGraphics | Self::GraphicSlot | Self::LogoSources | Self::LogoLocation | Self::GraphicAdjust => "slappys",
            Self::BeltSources => "slappys",
            Self::PiercingSources | Self::HairPools => "petes",
        }
    }
    pub const fn initial_options(self) -> &'static [EditSkaterOption] {
        use EditSkaterOption as O;
        match self {
            Self::Shops => &[O::SlappysMerch, O::BackAlleyPete],
            Self::Slappys => &[
                O::Hats,
                O::TShirts,
                O::ButtonShirts,
                O::Hoodies,
                O::Jackets,
                O::Sweaters,
                O::Legs,
                O::Underwear,
                O::Shoes,
                O::Socks,
                O::Accessories,
            ],
            Self::Accessories => &[O::Tattoos, O::Glasses, O::Wrist, O::Necklaces, O::Rings, O::Belts],
            Self::Skateboards => &[O::Skate2Merchandise],
            Self::Tattoos | Self::TattooSources | Self::TattooAdjust => &[],
            Self::Piercings => &[
                O::PiercingsLE,
                O::PiercingsRE,
                O::PiercingsLB,
                O::PiercingsRB,
                O::PiercingsLN,
                O::PiercingsMN,
                O::PiercingsRN,
                O::PiercingsLip,
            ],
            Self::PiercingEars => &[
                O::PiercingsLE, O::PiercingsRE,

                O::LeftHelix, O::RightHelix,
                O::LeftTragus, O::RightTragus,
            ],
            Self::PiercingEyebrows => &[
                O::PiercingsLB,
                O::PiercingsRB,
            ],
            Self::PiercingNose => &[
                O::PiercingsLN,
                O::PiercingsRN,
                O::PiercingsBridge,
                O::PiercingsSeptum,
            ],
            Self::PiercingMouth => &[
                O::PiercingsLipBottomMiddle,
                O::PiercingsLipBottomLeft,
                O::PiercingsLipBottomRight,
                O::PiercingsLipTopLeft,
                O::PiercingsLipTopRight,
            ],
            Self::PartThumbnails => &[],
            Self::TattooThumbnails => &[],
            Self::GraphicThumbnails => &[],
            Self::EditSkaterMain => &[
                O::BackAlleyPete, O::Clothes, O::Board,
                O::EditSkaterStyle, O::CustomGraphics, O::SlappysMerch, O::Studio, O::Outfits,
            ],
            Self::RowMaterials => &[],
            Self::Outfits => &[O::OutfitSlot, O::OutfitSave, O::OutfitLoad, O::RestoreDefaults],
            Self::CustomGraphics => &[O::Graphic1, O::Graphic2, O::Graphic3, O::Graphic4,O::Graphic5,O::Graphic6,O::Graphic7,O::Graphic8],
            Self::GraphicSlot | Self::GraphicAdjust => &[],
            Self::LogoSources => &[O::LogoStock, O::LogoSkate3, O::LogoLocal],
            Self::LogoLocation => &[O::LogoFront, O::LogoBack, O::LogoLeft, O::LogoRight],
            Self::EditSkaterStyle => &[O::Gestures, O::EditPosture, O::EditStance],
            Self::Gestures => &[O::GesturePreset, O::EditGestureUp, O::EditGestureRight, O::EditGestureLeft, O::EditGestureDown],
            Self::BackAlleyPete => &[
                O::Gender,
                O::Skin,
                O::BodyShape,
                O::Hair,
                O::FacialHair,
                O::FaceMod,
            ],
            Self::Skin => &[O::SkinColourDarkness, O::PartUndo],
            Self::BodyShape => &[
                O::BodyShapeSize, O::BodyShapeHeight, O::BodyShapeWidth, O::BodyShapeDepth,
                O::BodyShapeHead, O::ShapeShoulders, O::ShapeLeftArm, O::ShapeRightArm, O::ShapeLeftThigh, O::ShapeRightThigh, O::ShapeMuscle, O::MorphingUndo, O::RestoreBodyDefaults,
            ],
            Self::Hair => &[O::HairStyle, O::HatHairs, O::HairColour, O::PartUndo],
            Self::FacialHair => &[O::FacialHairStyle, O::PartUndo],
            Self::FaceMod => &[O::Eyes, O::Brow, O::Nose, O::Jaw, O::Mouth, O::Chin],
            Self::FaceDetails => &[O::Freckles, O::Eyeliner, O::FacePaint, O::SecondIris, O::Brows, O::Blush, O::LipTint, O::Stubble, O::Moustache, O::Goatee, O::Sideburns, O::EyeShadow, O::PartUndo],
            Self::EarStretch => &[O::GaugeSize, O::GaugeStyle],
            Self::Underwear => &[O::UnderwearStyle],
            Self::Belts => &[O::BeltCut, O::BeltStyle],
            Self::Buckles => &[O::BuckleClassic],
            Self::Eyes => &[
                O::EyesColour,
                O::EyesRotation,
                O::EyesWidth,
                O::EyesHeight,
                O::PartUndo,
            ],
            Self::Brow => &[
                O::BrowStyle,
                O::BrowProfile,
                O::BrowRotation,
                O::BrowHeight,
                O::PartUndo,
            ],
            Self::Nose => &[
                O::NoseLength,
                O::NoseWidth,
                O::NoseHeight,
                O::NoseCurve,
                O::PartUndo,
            ],
            Self::Jaw => &[O::JawDefinition, O::JawRoundness, O::PartUndo],
            Self::Mouth => &[O::MouthWidth, O::MouthFullness, O::MouthSmile, O::PartUndo],
            Self::Chin => &[O::ChinFullness, O::PartUndo],
            Self::Ethnicity => &[O::EthnicityPresets, O::PartUndo],
            Self::WearStyles => &[O::WearStylesColour, O::WearStylesStyle],
            Self::Filters => &[],
            Self::BrandFilters => &[],
            Self::MerchandisePools => &[O::Skate2Merchandise, O::Skate3Merchandise],
            Self::Board => &[O::Boards, O::Grips, O::Trucks, O::Wheels, O::DeckShape, O::DeckWear, O::EditTrucks, O::EditWheels, O::BoardLength, O::BoardWidth],
            Self::Skate3Physics => &[O::Skate3Posture, O::Skate3Style, O::Skate3Trucks, O::Skate3Wheels],
            Self::PiercingSources => &[O::Skate2Hair, O::SaintsRow1, O::SaintsRow2],
            Self::BeltSources => &[O::Skate2Hair, O::SaintsRow2],
            Self::HairPools => &[O::Skate2Hair, O::Skate3Hair],
        }
    }
}

/// Temporary PC override, deliberately separate from saved ownership.
/// Native lock/receipt checks remain the default policy when this is false.
#[derive(Clone, Copy, Debug, Default)]
pub struct EditSkaterPolicy {
    pub unlock_all_clothing: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct EditSkaterInput {
    pub start: bool,
    pub back: bool,
    pub select: bool,
    /// `AptMisc` (X).
    pub misc: bool,
    /// PC port: `AptOption` (Y), a shirt's or pants' Apply Color.
    pub option: bool,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub morph_axis: f32,
    pub morph_axis_secondary: f32,
    /// PC port: the colour picker's controls (`ui::colour_picker`): `ManualLStickY` (the left
    /// stick up, `morph_axis` being its right), `ManualRStickX` and `ManualRStickY`, the triggers'
    /// travel (`GP_LTrigger`, `GP_RTrigger`) and the D-pad alone (`AptDUp`, `AptDDown`,
    /// `AptDLeft`, `AptDRight`).
    pub left_stick_y: f32,
    pub right_stick: [f32; 2],
    pub triggers: [f32; 2],
    pub bumpers: [bool; 2],
    pub dpad: [bool; 4],
}

/// Commands target the existing character/room owners. No duplicate CACRecord.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditSkaterAction {
    SelectDynamicRow(usize),
    EnterMenu(EditSkaterMenu),
    LoadParts(EditSkaterOption),
    PreviewPart(usize),
    SelectPart(usize),
    ClearPreview,
    AdjustOption {
        option: EditSkaterOption,
        forward: bool,
    },
    ActivateOption(EditSkaterOption),
    /// PC port: Y (Apply Color) on a row of a shirt or pants list: its part is worn as
    /// [`Self::SelectPart`] wears it, and its wear styles menu opens on its colour.
    ApplyColour(usize),
    Finish,
    /// `PushState(20)`: the receipt (`FrontEndState_Receipt`) in mode 0.
    OpenReceipt,
}

/// `FrontEndState_CaC::eCACState`, which `SetScreenState` (`0x82684b40`) sets on entering
/// Slappy's (1), Back Alley Pete's (11) or the Edit Skater menu (9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacState {
    Slappys,
    BackAlleyPetes,
    EditSkater,
}

#[derive(Clone, Debug)]
pub struct EditSkaterController {
    pub visible: bool,
    pub busy: bool,
    stack: Vec<EditSkaterMenu>,
    indices: [usize; MENU_COUNT],
    windows: [usize; MENU_COUNT],
    options: [Vec<EditSkaterOption>; MENU_COUNT],
    part_count: usize,
    dynamic_count: usize,
    pub category: Option<EditSkaterOption>,
    preview_pending: Option<usize>,
    preview_elapsed: u32,
    /// `FE_SOUND_*` globals this input played: createskater's and its menu_picker's
    /// `Audio.PlaySound`, and `FrontEndState_CaC` `GlobalFEPlaySound`.
    sounds: Vec<&'static str>,
    /// `mCACState`.
    pub cac_state: Option<CacState>,
    /// `mSubState` `eNewCareerSubState`: the new career's skater.
    pub new_career: bool,
    /// The receipt list holds a part.
    pub receipt_pending: bool,
    /// PC port: Skate 3 data is linked, so Merchandise opens [`EditSkaterMenu::MerchandisePools`].
    pub skate3_merchandise: bool,
    /// PC port: the Merchandise Pools row last chosen: Slappy's lists Skate 3's clothing.
    pub skate3_pool: bool,
    pub skate1_merchandise: bool,
    pub skate2_beta_merchandise: bool,
    pub skate1_pool: bool,
    pub skate2_beta_pool: bool,
    pub skate2_npc_merchandise: bool,
    pub skate2_npc_pool: bool,
    pub skate3_beta_merchandise: bool,
    pub skate3_beta_pool: bool,
    /// PC port: Skate 3 data is linked, so the style menu ends with the Gesture Set, Style and
    /// Posture rows.
    pub skate3_gestures: bool,
    /// PC port: Skate 3's emo hair joined Back Alley Pete's, so Hair opens
    /// [`EditSkaterMenu::HairPools`].
    pub skate3_hair: bool,
    /// PC port: the Hair Pools row last chosen: the hair style selector steps through Skate 3's.
    pub skate3_hair_pool: bool,
    pub saints_pool: u8,
    pub beard_pool: bool,
    pub material_site: usize,
}
impl Default for EditSkaterController {
    fn default() -> Self {
        Self {
            visible: false,
            busy: false,
            stack: Vec::new(),
            indices: [0; MENU_COUNT],
            windows: [0; MENU_COUNT],
            options: std::array::from_fn(|_| Vec::new()),
            part_count: 0,
            dynamic_count: 0,
            category: None,
            preview_pending: None,
            preview_elapsed: 0,
            sounds: Vec::new(),
            cac_state: None,
            new_career: false,
            receipt_pending: false,
            skate3_merchandise: false,
            skate3_pool: false,
            skate1_merchandise: false,
            skate2_beta_merchandise: false,
            skate1_pool: false,
            skate2_beta_pool: false,
            skate2_npc_merchandise: false,
            skate2_npc_pool: false,
            skate3_beta_merchandise: false,
            skate3_beta_pool: false,
            skate3_gestures: false,
            skate3_hair: false,
            skate3_hair_pool: false,
            saints_pool: 0,
            beard_pool: false,
            material_site: 0,
        }
    }
}

/// The options `FrontEndState_CaC::ReceiveInput` 0x8268d818 adjusts on AptLeft and AptRight,
/// sounding core_nav_left or core_nav_right. Colour rows adjust only in a type 3 (morph) menu.
fn native_adjust(menu: EditSkaterMenu, option: EditSkaterOption) -> bool {
    if crate::unlimited_animations::trick_styles::row(option).is_some() {return true;}
    use EditSkaterOption as O;
    matches!(
        option,
        O::EditTrucks
            | O::RowWear19 | O::RowPrimary | O::RowSecondary | O::RowTrim | O::RowMetal
            | O::GesturePreset | O::GestureSet | O::HairLength
            | O::RowWear0 | O::RowWear1 | O::RowWear2 | O::RowWear3 | O::RowWear4 | O::RowWear5 | O::RowWear6 | O::RowWear7 | O::RowWear8 | O::RowWear9 | O::RowWear10 | O::RowWear11 | O::RowWear12 | O::RowWear13 | O::RowWear14 | O::RowWear15 | O::RowWear16 | O::RowWear17 | O::RowWear18
            | O::IdleAnimation
            | O::FacialAnimation
            | O::Skate3Style
            | O::Skate3Posture
            | O::Skate3Trucks
            | O::Skate3Wheels
            | O::EditWheels
            | O::EditGestureUp
            | O::EditGestureRight
            | O::EditGestureLeft
            | O::EditGestureDown
            | O::EditPosture
            | O::EditStance
            | O::SkinTone
            | O::HairStyle
            | O::HatHairs
            | O::FemaleModel
            | O::BoardLength
            | O::BoardWidth
            | O::FacialHairStyle
            | O::BrowStyle
            | O::EthnicityPresets
            | O::WearStylesStyle
            | O::Freckles | O::FaceScar | O::Eyeliner | O::FacePaint
            | O::GripPattern | O::PlyColour | O::BoltColour | O::GaugeStyle | O::GaugeSize
            | O::SecondIris | O::Brows | O::Blush | O::LipTint | O::GripArt | O::WheelArt | O::TruckArt | O::HatArt | O::BoltHead | O::FrontLeftWheel | O::FrontRightWheel | O::RearLeftWheel | O::RearRightWheel | O::WalkBank | O::RunBank | O::RestBank
            | O::DeckWear | O::UndershirtTint
            | O::ShirtFit | O::ChainLayer | O::Zipper | O::LeftSleeve | O::RightSleeve | O::EyeShadow | O::Moustache | O::Goatee | O::Sideburns
            | O::RunMount | O::AirMount | O::DeckShape | O::Stubble
            | O::Studio | O::OutfitSlot | O::WaistHeight | O::UnderwearStyle | O::LeftCuff | O::RightCuff | O::BeltStyle | O::BeltCut
    ) || option.body_scale().is_some() || menu.movie_mode() == "morph" && option.definition().kind == "color"
}
impl EditSkaterController {
    /// OnEnter82659a08 resets all menu indices; OnLoaded8268ae20 opens Back Alley Pete's
    /// for the new career's skater, else menu9.
    pub fn open(&mut self, new_career: bool) -> EditSkaterAction {
        *self = Self::default();
        self.visible = true;
        self.new_career = new_career;
        self.push(if new_career { EditSkaterMenu::BackAlleyPete } else { EditSkaterMenu::EditSkaterMain })
    }
    pub fn close(&mut self) {
        self.visible = false;
        self.preview_pending = None;
    }
    /// OnMenuHilight826806f8 arms the timer; OnUpdate82670400 tests strictly >.
    pub fn advance_preview(&mut self, elapsed_ms: u32, delay_ms: u32) -> Option<EditSkaterAction> {
        if !self.visible || self.busy || self.menu() != EditSkaterMenu::PartThumbnails {
            return None;
        }
        let row = self.preview_pending?;
        self.preview_elapsed = self.preview_elapsed.wrapping_add(elapsed_ms);
        if self.preview_elapsed > delay_ms {
            self.preview_pending = None;
            self.preview_elapsed = 0;
            Some(EditSkaterAction::PreviewPart(row))
        } else {
            None
        }
    }
    pub fn menu(&self) -> EditSkaterMenu {
        self.stack
            .last()
            .copied()
            .unwrap_or(EditSkaterMenu::EditSkaterMain)
    }
    pub fn selected(&self) -> usize {
        self.indices[self.menu() as usize]
    }
    pub fn window_start(&self) -> usize {
        self.windows[self.menu() as usize]
    }
    pub fn options(&self) -> &[EditSkaterOption] {
        &self.options[self.menu() as usize]
    }
    pub(crate) fn finish_graphic(&mut self) -> EditSkaterAction {
        while matches!(self.menu(), EditSkaterMenu::GraphicAdjust | EditSkaterMenu::GraphicThumbnails
            | EditSkaterMenu::LogoSources | EditSkaterMenu::LogoLocation) && self.stack.len() > 1
        {
            self.stack.pop();
        }
        self.enter_state(self.menu());
        EditSkaterAction::EnterMenu(self.menu())
    }

    pub(crate) fn finish_tattoo(&mut self) -> EditSkaterAction {
        while matches!(self.menu(), EditSkaterMenu::TattooAdjust | EditSkaterMenu::TattooThumbnails | EditSkaterMenu::TattooSources)
            && self.stack.len() > 1
        {
            self.stack.pop();
        }
        self.enter_state(self.menu());
        EditSkaterAction::EnterMenu(self.menu())
    }

    pub(crate) fn pooled_grid(&self) -> bool {
        self.stack.contains(&EditSkaterMenu::Slappys) || self.stack.contains(&EditSkaterMenu::Accessories)
    }
    pub(crate) fn turn_scope(&self) -> &[EditSkaterMenu] {
        let end = self.stack.iter().position(|menu| matches!(menu, EditSkaterMenu::PartThumbnails | EditSkaterMenu::TattooThumbnails))
            .map_or(self.stack.len(), |index| index + 1);
        &self.stack[..end]
    }

    pub fn selected_option(&self) -> Option<EditSkaterOption> {
        self.options().get(self.selected()).copied()
    }
    // Derive the catalogue from the current parent, so Back, Continue and
    // returning from Materials cannot leak another shop's source selection.
    pub(crate) fn row_source(&self) -> u8 {
        use EditSkaterMenu as M;
        use EditSkaterOption as O;
        for &menu in self.stack.iter().rev().skip(1) {
            if matches!(menu, M::MerchandisePools | M::BeltSources | M::PiercingSources) {
                let i = menu as usize;
                return match self.options[i].get(self.indices[i]) {
                    Some(O::SaintsRow1) => 1,
                    Some(O::SaintsRow2) => 2,
                    _ => 0,
                };
            }
        }
        0
    }

    pub fn push(&mut self, menu: EditSkaterMenu) -> EditSkaterAction {
        // SetScreenState(9) empties the menu stack before it lists the menu.
        if menu == EditSkaterMenu::EditSkaterMain {
            self.stack.clear();
        }
        self.stack.push(menu);
        if matches!(menu, EditSkaterMenu::Outfits | EditSkaterMenu::RowMaterials) {
            self.indices[menu as usize] = 0;
        }
        self.options[menu as usize] = menu.initial_options().to_vec();
        if menu == EditSkaterMenu::MerchandisePools {
            let options = &mut self.options[menu as usize];
            options.retain(|option| *option != EditSkaterOption::Skate3Merchandise || self.skate3_merchandise);
            if self.skate2_beta_merchandise {
                options.insert(1, EditSkaterOption::Skate2BetaMerchandise);
            }
            if self.skate2_npc_merchandise {
                options.insert(1 + usize::from(self.skate2_beta_merchandise), EditSkaterOption::Skate2NpcMerchandise);
            }
            if self.skate1_merchandise {
                options.push(EditSkaterOption::Skate1Merchandise);
            }
            if self.skate3_beta_merchandise {
                options.push(EditSkaterOption::Skate3BetaMerchandise);
            }
        }
        if menu == EditSkaterMenu::Skateboards {
            use EditSkaterOption as O;
            let mut sources = vec![O::Skate2Merchandise];
            if self.skate2_beta_merchandise {
                sources.push(O::Skate2BetaMerchandise);
            }
            if self.skate3_merchandise {
                sources.push(O::Skate3Merchandise);
            }
            self.set_options(sources);
        }
        if menu == EditSkaterMenu::Slappys && self.skate1_pool {
            use EditSkaterOption as O;
            self.set_options(vec![O::TShirts, O::ButtonShirts, O::Hoodies, O::Jackets, O::Sweaters, O::Legs, O::Shoes]);
        }
        if menu == EditSkaterMenu::Slappys && self.skate2_beta_pool {
            use EditSkaterOption as O;
            self.set_options(vec![
                O::TShirts, O::ButtonShirts, O::Hoodies, O::Jackets, O::Sweaters,
                O::Legs, O::Underwear, O::Shoes, O::Hats,
            ]);
        }
        if menu == EditSkaterMenu::Slappys && self.skate3_beta_pool {
            self.set_options(vec![EditSkaterOption::TShirts]);
        }
        if menu == EditSkaterMenu::Slappys && self.skate2_npc_pool {
            use EditSkaterOption as O;
            self.set_options(vec![
                O::Backpacks, O::Piercings, O::Rings, O::Wrist, O::Necklaces, O::Glasses,
                O::WalletChains,
            ]);
        }
        if menu == EditSkaterMenu::Piercings && self.stack.contains(&EditSkaterMenu::BackAlleyPete) {
            use EditSkaterOption as O;
            self.set_options(vec![O::PiercingEars, O::PiercingEyebrows, O::PiercingNose, O::PiercingMouth]);
        }
        if self.skate2_npc_pool {
            match menu {
                EditSkaterMenu::Piercings => self.set_options(vec![EditSkaterOption::PiercingEyebrows]),
                EditSkaterMenu::PiercingEyebrows => self.set_options(vec![EditSkaterOption::PiercingsLB]),
                _ => {}
            }
        }
        if menu == EditSkaterMenu::EditSkaterStyle {
            let options = &mut self.options[menu as usize];
            if crate::unlimited_animations::installed() {
                options.extend([EditSkaterOption::IdleAnimation, EditSkaterOption::FacialAnimation, EditSkaterOption::RestBank, EditSkaterOption::WalkBank, EditSkaterOption::RunBank]);
            }
            options.extend(crate::unlimited_animations::trick_styles::ROWS);
            if crate::unlimited_animations::installed() {
                options.extend([EditSkaterOption::RunMount,EditSkaterOption::AirMount]);
            }
            if self.skate3_gestures {
                options.push(EditSkaterOption::Skate3Physics);
            }
        }
        if let Some(pack) = crate::stilwater::pack() {
            use EditSkaterOption as O;
            use EditSkaterMenu as M;
            let source = self.row_source();
            let rows = &mut self.options[menu as usize];
            if menu == M::HairPools {
                if self.beard_pool || !self.skate3_hair { rows.retain(|r| *r != O::Skate3Hair); }
                rows.extend([O::SaintsRow1, O::SaintsRow2]);
                self.indices[menu as usize] = 0;
            }
            if menu == M::Hair && self.saints_pool == 1 {
                rows.insert(1, O::HairLength);
            }
            if !pack.wear.is_empty() {
                match menu {
                    M::MerchandisePools => {
                        rows.push(O::SaintsRow1);
                        if pack.wear.len() > 19 { rows.push(O::SaintsRow2); }
                    }
                    M::Slappys if source == 1 => *rows = vec![O::RowWear0, O::RowWear1],
                    M::Slappys if source == 2 => *rows = vec![O::Belts],
                    M::Belts if source == 2 => *rows = vec![O::RowWear19],
                    M::Piercings if source != 0 => *rows = vec![
                        O::PiercingEars, O::PiercingEyebrows, O::PiercingNose, O::PiercingMouth,
                    ],
                    M::PiercingEars if source != 0 => *rows = vec![
                        O::RowWear2, O::RowWear3, O::RowWear4, O::RowWear5, O::RowWear6, O::RowWear7,
                    ],
                    M::PiercingEyebrows if source != 0 => *rows = vec![O::RowWear8, O::RowWear9],
                    M::PiercingNose if source != 0 => *rows = vec![
                        O::RowWear10, O::RowWear11, O::RowWear12, O::RowWear18,
                    ],
                    M::PiercingMouth if source != 0 => *rows = vec![
                        O::RowWear13, O::RowWear14, O::RowWear15, O::RowWear16, O::RowWear17,
                    ],
                    _ => {}
                }
                rows.retain(|o| o.row_wear().is_none_or(|i| {
                    pack.wear.get(i).is_some_and(|items| items.iter().any(|m|
                        crate::stilwater::wear_label(i, source, m).is_some()))
                }));
            }
        }
        if menu == EditSkaterMenu::Gestures && (self.skate3_gestures || crate::stilwater::pack().is_some()) {
            self.options[menu as usize].insert(0, EditSkaterOption::GestureSet);
        }
        self.indices[menu as usize] = self.indices[menu as usize].min(self.options[menu as usize].len().saturating_sub(1));
        if menu == EditSkaterMenu::EditSkaterMain && self.new_career {
            // SetScreenState82684eb0..826850cc: mSubState==1 rebuilds
            // menu9 with options33/34/35, omitting Pete's0 and Merchandise1.
            // This is the final creation step, after visiting both shops.
            self.options[menu as usize] = vec![
                EditSkaterOption::EditSkaterStyle,
                EditSkaterOption::Board,
            ];
        }
        self.enter_state(menu);
        EditSkaterAction::EnterMenu(menu)
    }
    /// `SetScreenState`'s `mCACState` for the menus that set it.
    fn enter_state(&mut self, menu: EditSkaterMenu) {
        self.cac_state = match menu {
            EditSkaterMenu::Slappys => Some(CacState::Slappys),
            EditSkaterMenu::BackAlleyPete => Some(CacState::BackAlleyPetes),
            EditSkaterMenu::EditSkaterMain => Some(CacState::EditSkater),
            _ => self.cac_state,
        };
    }
    /// Native SetScreenState builds gender/record-dependent menus at entry.
    pub fn set_options(&mut self, options: Vec<EditSkaterOption>) {
        let m = self.menu() as usize;
        self.indices[m] = self.indices[m].min(options.len().saturating_sub(1));
        self.options[m] = options;
    }
    pub(crate) fn select_option(&mut self, option: EditSkaterOption) {
        if let Some(index) = self.options().iter().position(|&row| row == option) {
            self.indices[self.menu() as usize] = index;
        }
    }

    pub fn set_dynamic_count(&mut self, count: usize) {
        self.dynamic_count = count;
        let m = self.menu() as usize;
        self.indices[m] = self.indices[m].min(count.saturating_sub(1));
    }
    pub(crate) fn select_dynamic_row(&mut self, index: usize) {
        self.indices[self.menu() as usize] = index.min(self.dynamic_count.saturating_sub(1));
    }

    /// Part identifiers stay in the backend catalog; UI retains only row ordinals.
    pub fn set_part_count(&mut self, count: usize, worn_index: Option<usize>) {
        self.part_count = count;
        let m = self.menu() as usize;
        self.indices[m] = worn_index
            .unwrap_or(self.indices[m])
            .min(count.saturating_sub(1));
        self.windows[m] = (self.indices[m] / 4).saturating_sub(3) * 4;
        self.preview_pending = (count > 0).then_some(self.indices[m]);
        self.preview_elapsed = 0;
    }
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }
    pub fn update(&mut self, input: EditSkaterInput) -> Vec<EditSkaterAction> {
        let mut out = Vec::new();
        if !self.visible || self.busy {
            return out;
        }
        let menu = self.menu();
        if input.back {
            // ReceiveInput8268d818 sounds core_b_button before PopScreenState, the receipt
            // (Slappy's with a part on it) or Finish; the new career's root ignores B.
            if self.stack.len() > 1 {
                self.sounds.push("FE_SOUND_CORE_B_BUTTON");
                if matches!(menu, EditSkaterMenu::Slappys | EditSkaterMenu::Board) && self.receipt_pending {
                    out.push(EditSkaterAction::OpenReceipt);
                    return out;
                }
                self.stack.pop();
                self.enter_state(self.menu());
                if matches!(menu, EditSkaterMenu::PartThumbnails | EditSkaterMenu::Outfits) {
                    out.push(EditSkaterAction::ClearPreview);
                }
                out.push(EditSkaterAction::EnterMenu(self.menu()));
            } else if !self.new_career {
                self.sounds.push("FE_SOUND_CORE_B_BUTTON");
                out.push(EditSkaterAction::Finish);
            }
            return out;
        }
        if input.start {
            if crate::unlimited_tattoos::installed() && menu.is_tattoo_menu() && self.stack.len() > 1 {
                return self.update(EditSkaterInput { back: true, ..Default::default() });
            }
            // ReceiveInput8268d818 by mCACState, each sounding cas_finish: Back Alley Pete's
            // moves on to Slappy's (new career) or the Edit Skater menu; Slappy's opens the
            // receipt for a part on it, else the Edit Skater menu; the Edit Skater menu
            // leaves its style menu, else finishes.
            let Some(state) = self.cac_state else { return out };
            self.sounds.push("FE_SOUND_CAS_FINISH");
            match state {
                CacState::BackAlleyPetes => {
                    let next = if self.new_career { EditSkaterMenu::Slappys } else { EditSkaterMenu::EditSkaterMain };
                    out.push(self.push(next));
                }
                CacState::Slappys if self.receipt_pending => out.push(EditSkaterAction::OpenReceipt),
                CacState::Slappys => {
                    out.push(self.push(EditSkaterMenu::EditSkaterMain));
                    out.push(EditSkaterAction::ClearPreview);
                }
                CacState::EditSkater if self.stack.contains(&EditSkaterMenu::Board) && self.receipt_pending => out.push(EditSkaterAction::OpenReceipt),
                CacState::EditSkater if matches!(menu, EditSkaterMenu::EditSkaterStyle | EditSkaterMenu::Board | EditSkaterMenu::Gestures | EditSkaterMenu::Skate3Physics | EditSkaterMenu::CustomGraphics | EditSkaterMenu::GraphicSlot) && self.stack.len() > 1 => {
                    self.stack.pop();
                    self.enter_state(self.menu());
                    out.push(EditSkaterAction::EnterMenu(self.menu()));
                }
                CacState::EditSkater => out.push(EditSkaterAction::Finish),
            }
            return out;
        }
        let m = menu as usize;
        let before = self.indices[m];
        if menu.movie_mode() == "thumbs" {
            let n = self.part_count;
            if n == 0 {
                return out;
            }
            // createskater OnThumb*0xec2f..0xefd0: an expanded 4x4 window. UpdateInput
            // state 1 sounds every direction, moved or not.
            if input.up {
                self.sounds.push("FE_SOUND_CORE_NAV_UP");
                if self.indices[m] / 4 > 0 {
                    self.indices[m] -= 4;
                }
            }
            if input.down {
                self.sounds.push("FE_SOUND_CORE_NAV_DOWN");
                if self.indices[m] / 4 < (n - 1) / 4 {
                    self.indices[m] = (self.indices[m] + 4).min(n - 1);
                }
            }
            if input.left {
                self.sounds.push("FE_SOUND_CORE_NAV_LEFT");
                if self.indices[m] % 4 != 0 {
                    self.indices[m] -= 1;
                }
            }
            if input.right {
                self.sounds.push("FE_SOUND_CORE_NAV_RIGHT");
                if self.indices[m] % 4 != 3 && self.indices[m] + 1 < n {
                    self.indices[m] += 1;
                }
            }
            if self.indices[m] < self.windows[m] {
                self.windows[m] -= 4;
            }
            if self.indices[m] > self.windows[m] + 15 {
                self.windows[m] += 4;
            }
            if before != self.indices[m] {
                self.preview_pending = Some(self.indices[m]);
                self.preview_elapsed = 0;
            }
            if input.select {
                // CAC_OnThumbnailSelect -> OnThumbnailSelect8268aee0: the stamp paths sound
                // core_a_button; a part's sound follows the shop's verdict on it.
                if menu != EditSkaterMenu::PartThumbnails {
                    self.sounds.push("FE_SOUND_CORE_A_BUTTON");
                }
                out.push(EditSkaterAction::SelectPart(self.indices[m]));
            } else if input.option
                && menu == EditSkaterMenu::PartThumbnails
                && self.category.is_some_and(colour_filter_category)
            {
                // PC port: Apply Color; its sound follows the shop's verdict, as A's does.
                out.push(EditSkaterAction::ApplyColour(self.indices[m]));
            }
        } else {
            let n = if matches!(menu, EditSkaterMenu::Tattoos | EditSkaterMenu::TattooSources) {
                self.dynamic_count
            } else {
                self.options[m].len()
            };
            // UpdateInput states 2 and 3 (style, morph) sound Up, Down and A before
            // PrevValue, NextValue and Game.OnMenuSelect; state 0 hands them to menu_picker.
            let list = menu.movie_mode() == "list";
            if !list {
                if input.up {
                    self.sounds.push("FE_SOUND_CORE_NAV_UP");
                }
                if input.down {
                    self.sounds.push("FE_SOUND_CORE_NAV_DOWN");
                }
                if input.select {
                    self.sounds.push("FE_SOUND_CORE_A_BUTTON");
                }
            }
            if n == 0 {
                return out;
            }
            // menu_picker Prev/NextValue (wrapping, disabled items selectable) sound only a
            // value that changed; OnMenuSelect sounds A.
            if input.up {
                let previous = self.indices[m];
                self.indices[m] = (self.indices[m] + n - 1) % n;
                if list && self.indices[m] != previous {
                    self.sounds.push("FE_SOUND_CORE_NAV_UP");
                }
            }
            if input.down {
                let previous = self.indices[m];
                self.indices[m] = (self.indices[m] + 1) % n;
                if list && self.indices[m] != previous {
                    self.sounds.push("FE_SOUND_CORE_NAV_DOWN");
                }
            }
            if list && input.select {
                self.sounds.push("FE_SOUND_CORE_A_BUTTON");
            }
            if matches!(menu, EditSkaterMenu::Tattoos | EditSkaterMenu::TattooSources) {
                if input.select {
                    out.push(EditSkaterAction::SelectDynamicRow(self.indices[m]));
                }
                return out;
            }
            if let Some(option) = self.selected_option() {
                for forward in [input.left.then_some(false), input.right.then_some(true)]
                    .into_iter()
                    .flatten()
                {
                    if native_adjust(menu, option) {
                        self.sounds.push(if forward { "FE_SOUND_CORE_NAV_RIGHT" } else { "FE_SOUND_CORE_NAV_LEFT" });
                    }
                    out.push(EditSkaterAction::AdjustOption { option, forward });
                }
                if input.select {
                    // PC port: with Skate 3 data linked, Merchandise asks which game's clothing
                    // Slappy's lists first.
                    if menu == EditSkaterMenu::Board && matches!(option,
                        EditSkaterOption::Boards | EditSkaterOption::Trucks | EditSkaterOption::Wheels)
                    {
                        self.category = Some(option);
                        out.push(self.push(EditSkaterMenu::Skateboards));
                        return out;
                    }
                    use EditSkaterMenu as M;
                    use EditSkaterOption as O;
                    let submenu = match option {
                        O::Piercings => {
                            if self.stack.contains(&M::BackAlleyPete)
                                && crate::stilwater::pack().is_some_and(|p| p.wear.len() >= 19) {
                                Some(M::PiercingSources)
                            } else { option.definition().submenu }
                        }
                        O::Belts if !self.stack.contains(&M::MerchandisePools)
                            && crate::stilwater::pack().is_some_and(|p| p.wear.len() > 19) => {
                            Some(M::BeltSources)
                        }
                        O::Skate2Hair | O::SaintsRow1 | O::SaintsRow2
                            if matches!(menu, M::MerchandisePools | M::PiercingSources | M::BeltSources) => {
                            let next = match menu {
                                M::PiercingSources => M::Piercings,
                                M::BeltSources => M::Belts,
                                _ => {
                                    self.skate3_pool = false;
                                    self.skate1_pool = false;
                                    self.skate2_beta_pool = false;
                                    self.skate2_npc_pool = false;
                                    self.skate3_beta_pool = false;
                                    M::Slappys
                                }
                            };
                            self.indices[next as usize] = 0;
                            self.windows[next as usize] = 0;
                            Some(next)
                        }
                        EditSkaterOption::Clothes => {
                            self.skate3_pool = false;
                            self.skate1_pool = false;
                            self.skate2_beta_pool = false;
                            self.skate2_npc_pool = false;
                            self.skate3_beta_pool = false;
                            option.definition().submenu
                        }
                        EditSkaterOption::SlappysMerch if self.skate1_merchandise || self.skate3_merchandise || self.skate2_beta_merchandise || self.skate2_npc_merchandise
                            || crate::stilwater::pack().is_some_and(|p| !p.wear.is_empty()) => {
                            Some(EditSkaterMenu::MerchandisePools)
                        }
                        EditSkaterOption::SlappysMerch => {
                            self.skate3_pool = false;
                            self.skate1_pool = false;
                            self.skate2_beta_pool = false;
                            self.skate2_npc_pool = false;
                            self.skate3_beta_pool = false;
                            option.definition().submenu
                        }
                        EditSkaterOption::Skate2Merchandise
                        | EditSkaterOption::Skate3Merchandise
                        | EditSkaterOption::Skate1Merchandise
                        | EditSkaterOption::Skate2BetaMerchandise
                        | EditSkaterOption::Skate2NpcMerchandise
                        | EditSkaterOption::Skate3BetaMerchandise => {
                            self.skate3_pool = matches!(option, EditSkaterOption::Skate3Merchandise | EditSkaterOption::Skate3BetaMerchandise);
                            self.skate1_pool = option == EditSkaterOption::Skate1Merchandise;
                            self.skate2_beta_pool = option == EditSkaterOption::Skate2BetaMerchandise;
                            self.skate2_npc_pool = option == EditSkaterOption::Skate2NpcMerchandise;
                            self.skate3_beta_pool = option == EditSkaterOption::Skate3BetaMerchandise;
                            if menu == EditSkaterMenu::Skateboards {
                                Some(EditSkaterMenu::PartThumbnails)
                            } else {
                                option.definition().submenu
                            }
                        }
                        // PC port: with Skate 3's emo hair joined, Hair asks which game's hair
                        // styles its selector steps through first.
                        EditSkaterOption::Hair | EditSkaterOption::FacialHair => {
                            self.beard_pool = option == EditSkaterOption::FacialHair;
                            self.skate3_hair_pool = false;
                            self.saints_pool = 0;
                            if crate::stilwater::pack().is_some() || (!self.beard_pool && self.skate3_hair) {
                                Some(EditSkaterMenu::HairPools)
                            } else { option.definition().submenu }
                        }
                        EditSkaterOption::Skate2Hair | EditSkaterOption::Skate3Hair |
                        EditSkaterOption::SaintsRow1 | EditSkaterOption::SaintsRow2 => {
                            self.skate3_hair_pool = option == EditSkaterOption::Skate3Hair;
                            self.saints_pool = match option {
                                EditSkaterOption::SaintsRow1 => 1,
                                EditSkaterOption::SaintsRow2 => 2,
                                _ => 0
                            };
                            let next = if self.beard_pool { M::FacialHair } else { M::Hair };
                            self.indices[next as usize] = 0;
                            self.windows[next as usize] = 0;
                            Some(next)
                        }
                        _ => option.definition().submenu,
                    };
                    if option == EditSkaterOption::WearStylesGraphic {
                        out.push(EditSkaterAction::ActivateOption(option));
                    } else if let Some(submenu) = submenu {
                        if submenu == EditSkaterMenu::PartThumbnails {
                            let option = if menu == EditSkaterMenu::Skateboards {
                                self.category.expect("board source needs a part category")
                            } else { option };
                            self.category = Some(option);
                            self.part_count = 0;
                            self.indices[submenu as usize] = 0;
                            self.windows[submenu as usize] = 0;
                            out.push(self.push(submenu));
                            out.push(EditSkaterAction::LoadParts(option));
                        } else {
                            out.push(self.push(submenu));
                        }
                    } else {
                        out.push(EditSkaterAction::ActivateOption(option));
                    }
                }
            }
        }
        out
    }
}

/// Localized native Game.CAC_* values supplied to the original APT movie.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditSkaterRow {
    /// `GetItemCost` (`0x826494d0`): the part's `*pCost`, -1 read as 0.
    pub cost: i32,
    pub title: String,
    pub subtitle: String,
    pub description: String,
    pub description_candidates: Vec<String>,
    pub kind: String,
    pub value: i32,
    pub texture: Option<String>,
    /// `GetSponsorLogoFileName` (`0x82652f28`): the logo of the part's brand, which the info
    /// panel's `UpdateSponsorLogo` loads beside the part's name; `None` for its `no_image`.
    pub sponsor_logo: Option<String>,
    pub status: String,
    pub is_new: bool,
    pub favorite: Option<bool>,
    pub colours: Vec<[u8; 3]>,
}
/// Standing camera used while choosing or adjusting a tattoo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TattooPreviewCamera {
    Face,
    Legs,
    Neck,
    Hands,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditSkaterView {
    pub studio: bool,
    pub source_filter: Option<&'static str>,
    pub gender_confirmation: Option<usize>,
    /// `Finish`'s (`0x8268b828`) `ID_CAC_EXIT_CAC_CONFIRMATION` Yes/No popup and its option.
    pub exit_confirmation: Option<usize>,
    pub visible: bool,
    pub menu: EditSkaterMenu,
    pub title: String,
    pub rows: Vec<EditSkaterRow>,
    pub selected: usize,
    pub window_start: usize,
    /// `GetReceiptBalanceString` (`0x826530e0`): the cash less the receipt.
    pub wallet: i32,
    pub help_a: String,
    pub help_b: String,
    pub help_start: String,
    /// PC port: X's button help, `#` for none (the colour picker's Undo Changes).
    pub help_x: String,
    /// PC port: Y's button help, `#` for none (a shirt's or pants' Apply Color, a deck's Edit
    /// Griptape).
    pub help_y: String,
    /// PC port: Edit Griptape's menu is up: the deck shows its top face.
    pub grip_view: bool,
    pub face_preview: bool,
    pub push_preview: Option<usize>,
    pub tattoo_camera: Option<TattooPreviewCamera>,
    pub graphic_preview: Option<std::sync::Arc<crate::custom_graphics::Image>>,
    /// PC port: the open colour picker.
    pub colour_picker: Option<ColourPickerView>,
    /// The `ID_CAC_NOT_ENOUGH_CASH` popup is up.
    pub cash_popup: bool,
    /// The pushed `FrontEndState_Receipt` (screen 122).
    pub receipt: Option<ReceiptView>,
}

/// PC port: what the colour picker shows (`ui::colour_picker`): the colour picked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColourPickerView {
    pub colour: super::colour_picker::Hsv,
}

/// The receipt's menu picker options, `FrontEndState_Receipt::mReceiptOptionText`
/// (`GetItemText` `0x82681198` in the menu picker state).
pub const RECEIPT_OPTIONS: [&str; 3] = ["ID_RECEIPT_PURCHASE", "ID_RECEIPT_EDIT_CART", "ID_RECEIPT_BACK_TO_STORE"];

/// What `cas/receipt` reads of `FrontEndState_Receipt` (`Receipt_*` game calls).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptView {
    /// `mState`: the receipt list (X toggles) rather than the menu picker.
    pub list: bool,
    /// The menu picker's option and the list's row.
    pub option: usize,
    pub row: usize,
    pub lines: Vec<ReceiptLine>,
    /// `GetPlayerCash`, `GetSubtotal` (`0x82649d20`) and `GetBalance` (`0x82649db0`).
    pub cash: i32,
    pub subtotal: i32,
    pub balance: i32,
}

/// A receipt line (`GetItemText` `0x82681198`, `GetItemPrice`, `GetItemState`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptLine {
    /// `ID_CAC_COMPONENT_TYPE_<slot>`.
    pub component: String,
    /// The part's description HAL ids, most specific first.
    pub description_candidates: Vec<String>,
    pub price: i32,
    /// On `mNewReceiptList`.
    pub kept: bool,
}

/// Category slot restrictions from IFECACFilter::AffectsSlotImpl. ShirtFilterBase
/// also compares TopType82648a18; TShirtFilter8267cae8 accepts two authored types.
pub fn clothing_slot(option: EditSkaterOption) -> Option<u8> {
    use EditSkaterOption as O;
    Some(match option {
        O::Hats => 18,
        O::TShirts | O::ButtonShirts | O::Hoodies | O::Jackets | O::Sweaters => 23,
        O::Legs => 15,
        O::Shoes => 5,
        O::Socks => 17,
        O::Glasses => 20,
        O::Wrist => 21,
        O::Boards => 11,
        O::Trucks => 12,
        O::Wheels => 13,
        O::Necklaces => 25,
        O::Rings => 6,
        O::Backpacks => crate::npc_accessories::BACKPACK_SLOT,
        O::WalletChains => crate::npc_accessories::WALLET_CHAIN_SLOT,
        _ => return None,
    })
}

/// PC port: the lists whose parts take Y: the shirts' and the pants' (Apply Color) and the
/// decks' (Edit Griptape).
pub fn colour_filter_category(option: EditSkaterOption) -> bool {
    matches!(clothing_slot(option), Some(15 | 23))
}

/// UpdatePartsList82680c90 / GetParts8259d510. DLC availability is a caller fact,
/// never inferred from the unlock override. Special locks are also caller facts.
pub fn clothing_parts(
    db: &skate2_formats::cac_parts::CacPartDb,
    option: EditSkaterOption,
    male: bool,
    mut available: impl FnMut(&skate2_formats::cac_parts::CacPart) -> bool,
) -> Result<Vec<usize>, skate2_formats::cac_parts::CacPartError> {
    use EditSkaterOption as O;
    use skate2_formats::cac_parts::CacPartError as E;
    let slot = clothing_slot(option).ok_or(E::Invalid("option is not a clothing slot"))?;
    let mut parts = Vec::new();
    for (index, p) in db.parts.iter().enumerate() {
        if p.slot != slot || !available(p) || native_flag(p.used_in_game) {
            continue;
        }
        let gender = db.attribute(p, 15)?;
        if (male && gender == "female") || (!male && gender == "male") {
            continue;
        }
        let top = db.attribute(p, 51)?;
        let accept = match option {
            O::TShirts => matches!(top, "tshirt" | "ls_tshirt"),
            O::ButtonShirts => top == "buttonshirt",
            O::Hoodies => top == "hoody",
            O::Jackets => top == "jacket",
            O::Sweaters => top == "sweater",
            O::Backpacks | O::WalletChains => crate::npc_accessories::label(p.model_id).is_some(),
            _ => true,
        };
        if accept {
            parts.push(index);
        }
    }
    prune_wear_styles(db, &mut parts);
    sort_clothing_parts(db, &mut parts)?;
    Ok(parts)
}
fn native_flag(value: u8) -> bool {
    value != 0 && value != 255
}
/// GetWearStyleGroupID82b62cc8: hats without a style subcategory use material.
pub fn wear_style_group(part: &skate2_formats::cac_parts::CacPart) -> u16 {
    let group = part.attributes[38]; // native attribute49
    if group == u16::MAX && part.slot == 18 {
        part.attributes[26]
    } else {
        group
    }
}
/// PruneWearStyles8259c2b0 retains the default group member and appends the first
/// non-default only when no default occurs; insertion order is source order.
fn prune_wear_styles(db: &skate2_formats::cac_parts::CacPartDb, parts: &mut Vec<usize>) {
    if !parts
        .first()
        .is_some_and(|i| matches!(db.parts[*i].slot, 11 | 15 | 18 | 23))
    {
        return;
    }
    let mut seen = Vec::new();
    let mut pending = Vec::new();
    let mut at = 0;
    while at < parts.len() {
        let index = parts[at];
        let p = &db.parts[index];
        let group = wear_style_group(p);
        if group == u16::MAX {
            at += 1;
            continue;
        }
        if !seen.contains(&group) {
            seen.push(group);
            if native_flag(p.default_wear_style) {
                at += 1;
            } else {
                pending.push(index);
                parts.remove(at);
            }
        } else if native_flag(p.default_wear_style) {
            if let Some(i) = pending
                .iter()
                .position(|i| wear_style_group(&db.parts[*i]) == group)
            {
                pending.remove(i);
                at += 1;
            } else {
                parts.remove(at);
            }
        } else {
            parts.remove(at);
        }
    }
    parts.extend(pending);
}
/// GetThumbnailPath82678300; prefixing with the archive directory is the caller's
/// responsibility, matching FEDynamicTexture's existing path resolution.
pub fn clothing_thumbnail(
    db: &skate2_formats::cac_parts::CacPartDb,
    part: &skate2_formats::cac_parts::CacPart,
    male: bool,
) -> Result<String, skate2_formats::cac_parts::CacPartError> {
    let gender = db.attribute(part, 15)?;
    let prefix = if part.slot == 5 {
        if male { "male\\" } else { "female\\" }
    } else if gender == "male" {
        "male\\"
    } else if gender == "female" {
        "female\\"
    } else {
        ""
    };
    Ok(format!(
        "{prefix}{}\\{}_{}",
        skate2_formats::cac_parts::SLOT_NAMES[part.slot as usize],
        db.attribute(part, 38)?,
        db.attribute(part, 36)?
    )
    .to_ascii_lowercase())
}

/// SortPartList82677d98 uses native EASTL ordering (including equal brand ties),
/// then three extraction passes; customizable rows are inserted at the front.
pub fn sort_clothing_parts(
    db: &skate2_formats::cac_parts::CacPartDb,
    parts: &mut Vec<usize>,
) -> Result<(), skate2_formats::cac_parts::CacPartError> {
    crate::native_execution_sort::sort(parts, &mut |a, b| {
        let a = db.attribute(&db.parts[a], 34)?;
        let b = db.attribute(&db.parts[b], 34)?;
        let a = if a.is_empty() { "no_brand" } else { a };
        let b = if b.is_empty() { "no_brand" } else { b };
        Ok::<_, skate2_formats::cac_parts::CacPartError>(a.as_bytes() < b.as_bytes())
    })?;
    let mut custom = Vec::new();
    let mut skate = Vec::new();
    let mut no_brand = Vec::new();
    let mut other = Vec::new();
    for i in parts.drain(..) {
        let p = &db.parts[i];
        let brand = db.attribute(p, 34)?;
        if native_flag(p.colourizable) || native_flag(p.logoable) {
            custom.push(i);
        } else if brand == "skate" {
            skate.push(i);
        } else if brand == "no_brand" || brand.is_empty() {
            no_brand.push(i);
        } else {
            other.push(i);
        }
    }
    parts.extend(custom.into_iter().rev());
    parts.extend(other);
    parts.extend(skate);
    parts.extend(no_brand);
    Ok(())
}

impl EditSkaterOption {
    pub(crate) fn body_scale(self) -> Option<crate::body_scale::Dimension> {
        use crate::body_scale::Dimension;
        match self {
            Self::BodyShapeHeight => Some(Dimension::Height),
            Self::BodyShapeWidth => Some(Dimension::Width),
            Self::BodyShapeDepth => Some(Dimension::Depth),
            Self::BodyShapeHead => Some(Dimension::Head),
            Self::ShapeShoulders => Some(Dimension::Shoulders),
            Self::ShapeLeftArm => Some(Dimension::LeftArm),
            Self::ShapeRightArm => Some(Dimension::RightArm),
            Self::ShapeLeftThigh => Some(Dimension::LeftThigh),
            Self::ShapeRightThigh => Some(Dimension::RightThigh),
            Self::ShapeMuscle => Some(Dimension::Muscle),

            _ => None,
        }
    }

    pub fn morph_key(self) -> Option<u64> {
        match self {
            Self::BodyShapeSize => Some(0xEB261B591CB399D8),
            Self::BodyShapeThin => Some(0x5cbc_a9c1_0f9f_9361),
            Self::EyesRotation => Some(0x4DD8C79ABFFA7E4),
            Self::EyesWidth => Some(0x2219FCFA4A03AEE0),
            Self::EyesHeight => Some(0xC542298DAACD5888),
            Self::BrowProfile => Some(0xF98CEABC198C62FC),
            Self::BrowRotation => Some(0xB57F05BE07FE4BEC),
            Self::BrowHeight => Some(0x3EA0786699FA47D2),
            Self::NoseLength => Some(0xA18A0D3B5DDBEAA6),
            Self::NoseWidth => Some(0x9393F61835060D99),
            Self::NoseHeight => Some(0x54A62EF0F179231F),
            Self::NoseCurve => Some(0x7FDCD81E277766F5),
            Self::JawDefinition => Some(0x8B6347F8E0E5D70E),
            Self::JawRoundness => Some(0xAB558F0AA25F1C50),
            Self::MouthWidth => Some(0xAFF9F08EE224E379),
            Self::MouthHeight => Some(0x2AA1BB01BA4DF6AC),
            Self::MouthFullness => Some(0xE7761F83976A58A3),
            Self::MouthSmile => Some(0x4B46E3462A471296),
            Self::ChinFullness => Some(0x547DBF71B9128764),
            Self::EthnicityAfrican => Some(0x4D7AB7EE07E756C7),
            Self::EthnicityCaucasian => Some(0xE96221EF8C2BF0EB),
            _ => None,
        }
    }
    pub fn camera_key(self) -> Option<u64> {
        match self {
            Self::Hats | Self::RowWear0 => Some(0x256799DCA03F926D),
            Self::TShirts | Self::ButtonShirts | Self::Hoodies | Self::Jackets | Self::Sweaters => {
                Some(0x1CDBC33D837B77BF)
            }
            Self::Hair | Self::FacialHair | Self::FaceMod | Self::FaceDetails => Some(0x379CADECE541E342),
            Self::Legs => Some(0xDB2F5ED81CBD0EEB),
            Self::Shoes => Some(0xBFA91A11EC028D11),
            Self::Socks => Some(0xBFA91A11EC028D11),
            Self::Glasses => Some(0x613E62F9184DD337),
            Self::Wrist => Some(0x1B0120761B9612CB),
            Self::Belts => Some(0x1B0120761B9612CB),
            Self::Boards => Some(0xA9A4A1C434A3E055),
            Self::Trucks | Self::Wheels => Some(0xA9A4A1C434A3E055),

            Self::PiercingsDEBUG => Some(0x613E62F9184DD337),
            Self::PiercingsLE | Self::LeftHelix | Self::LeftTragus | Self::LeftSecondLobe => Some(0x1D2BD97F603C84CE),
            Self::PiercingsRE | Self::RightHelix | Self::RightTragus | Self::RightSecondLobe => Some(0x3D4379D38E4E834E),
            Self::PiercingsLB => Some(0x276832C2190BB63E),
            Self::PiercingsRB => Some(0xBC0BD0D7B560DF0F),
            Self::PiercingsLN => Some(0xFCAAF08A6FA8BE00),
            Self::PiercingsMN | Self::PiercingsBridge | Self::PiercingsSeptum => Some(0xCF2B12526927BACA),
            Self::PiercingsRN => Some(0xD99E3068BF713C37),
            Self::PiercingsLip | Self::PiercingsLipBottomMiddle | Self::PiercingsLipBottomLeft
            | Self::PiercingsLipBottomRight | Self::PiercingsLipTopLeft
            | Self::PiercingsLipTopRight => Some(0x3E90675C017CB7EB),
            Self::Necklaces => Some(0x3D35B410F999F142),
            Self::Rings => Some(0x3EAB49A431AB6160),
            Self::Skin => Some(0xF38EB853CA514409),
            Self::BodyShape => Some(0xF38EB853CA514409),
            Self::Eyes => Some(0x71124C3F5ACE75AD),
            Self::Brow => Some(0xDA7607873F42D5B9),
            Self::Nose => Some(0x7881F8CC4470218C),
            Self::Jaw => Some(0x409DAAEC282E767),
            Self::Mouth => Some(0xAC1A6F462418A291),
            Self::Chin => Some(0xDD27EEB60DD0C9E0),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// PC port: Y on a part of a shirts or pants list asks for Apply Color on that row, and on
    /// a deck the player uses the Grips row instead.
    #[test]
    fn y_on_a_shirts_or_pants_part_applies_colour() {
        use EditSkaterOption as O;
        for (option, applies) in [(O::TShirts, true), (O::Hoodies, true), (O::Legs, true), (O::Boards, false), (O::Trucks, false), (O::Shoes, false), (O::Hats, false)] {
            let mut controller = EditSkaterController::default();
            controller.open(false);
            controller.category = Some(option);
            controller.push(EditSkaterMenu::PartThumbnails);
            controller.set_part_count(5, Some(4));
            let actions = controller.update(EditSkaterInput { option: true, ..Default::default() });
            assert_eq!(actions, if applies { vec![EditSkaterAction::ApplyColour(4)] } else { vec![] }, "{option:?}");
        }
        let mut controller = EditSkaterController::default();
        controller.open(false);
        controller.category = Some(O::TShirts);
        assert!(controller.update(EditSkaterInput { option: true, ..Default::default() }).is_empty());
    }
}
