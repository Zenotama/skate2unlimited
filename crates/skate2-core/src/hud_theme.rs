//! Widescreen HUD placement and the optional Revert Pop Helper.
#[path="hud_layout.rs"]
pub mod layout;
use std::{io, path::PathBuf, sync::{OnceLock, RwLock}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    ScreenEdges,
    RevertPop,
    Studio,
    Menus,
    Backdrop,
    Palette,
    Type,
    Symbols,
    Anchor,
    Opacity,
    Scale,
    MapIcons,
    MinimapStyle,
    SongOrder,
    Sidekick,
    ClockFormat,
    CompassStyle,
    Location,
    Case,
    AutoCenter,
    LookOnly,
    IdleView,
    IdleDelay,
    PhoneZoom,
    TrickPosition,
    GoalPosition,
    PulsePosition,
    BailScorePosition,
    RadarPosition,
    PhonePosition,
    BarPosition,
    HelperPosition,
    EventsPosition,
    ClockPosition,
    WindowsMusic,
    Windows,
    WindowWidth,
    HudScale,
    TrickStyle,
    Animation,
    MotionSpeed,
    RoundFade,
    RowStyle,
    TimerPosition,
    MenuSounds,
    MuteReda,
    TrickAccent,
    ChallengeStyle,
    TimerStyle,
    PhoneStyle,
    MeatStyle,
    BarStyle,
    ClockStyle,
    EventsStyle,
    HelperStyle,
    PanelPalette,
    BarLayout,
    OwnedStyle,
    KilledStyle,
    NewMap,
    TrailStyle,
    CityLife,
    SpotReplay,
    LiveMenus,
    VanillaMenus,
    MenuText,
    Startup,
    CitySpawn,
    CityReconnect,
    LobbyStyle,
    Visibility,
    OnlineStyle,
    Skate1Sky,
    MenuLayout,
    GridSnap,
    MapHeading,
    MapMotion,
    SongNotice,
    Interactions,
    Vending,
    InteractionPrompts,
    CanPhysics,
    AdvancedOffboard,
    TapHold,
    // Derived from the persisted fields above. Keep this sentinel last.
    Preset,
}

impl Setting {
    // Keep the existing renderer IDs and migrate old profiles on read.
    fn selectable(self, i: usize) -> bool {
        !matches!((self, i), (Self::MapIcons,0|2..=4) | (Self::Symbols,1|3)
            | (Self::TrickStyle | Self::Visibility,1))
    }
    fn fallback(self) -> usize {
        match self {
            Self::TapHold => 4,
            Self::Type | Self::MapIcons => 1,
            _ => 0,
        }
    }
    fn load_choice(self, token: &str) -> Option<usize> {
        if matches!((self, token), (Self::Menus,"beta"|"dev")
            | (Self::MenuLayout,"stack"|"district"|"chrome"|"magazine")) {return Some(0);}
        let id = self.choices().iter().position(|v| v.0 == token)?;
        Some(if self.selectable(id) {id} else {self.fallback()})
    }
    pub const fn title(self) -> &'static str {
        match self {
            Self::ScreenEdges => "HUD at Screen Edges",
            Self::RevertPop => "Revert Pop Helper",
            Self::Studio => "Backdrop",
            Self::MinimapStyle => "Minimap Style",
            Self::SongOrder => "Song Order",
            Self::Sidekick => "Sidekick Style",
            Self::ClockFormat => "Clock Format",
            Self::CompassStyle => "Compass Style",
            Self::Location => "Map Location",
            Self::Case => "Letter Case",
            Self::AutoCenter => "Off-board Auto-center",
            Self::LookOnly => "Off-board Right Stick",
            Self::IdleView => "Idle Camera",
            Self::IdleDelay => "Idle Delay",
            Self::PhoneZoom => "Sidekick Zoom",
            Self::TrickPosition => "Trick HUD Position",
            Self::GoalPosition => "Challenge HUD Position",
            Self::PulsePosition => "HoM Monitor Position",
            Self::BailScorePosition => "HoM Score Position",
            Self::RadarPosition => "Navigation Position",
            Self::PhonePosition => "Phone Menu Position",
            Self::BarPosition => "Session Bar Position",
            Self::HelperPosition => "Revert Helper Position",
            Self::EventsPosition => "Event Log Position",
            Self::ClockPosition => "Clock Position",
            Self::Windows => "Dynamic Windows",
            Self::WindowWidth => "Window Width",
            Self::HudScale => "Gameplay HUD Scale",
            Self::TrickStyle => "Trick HUD Style",
            Self::Animation => "Menu Animation",
            Self::MotionSpeed => "Animation Speed",
            Self::RoundFade => "Game Transition",
            Self::RowStyle => "List Dividers",
            Self::MenuSounds => "Menu Sounds",
            Self::MuteReda => "Mute Reda",
            Self::TrickAccent => "Trick Accent",
            Self::Preset => "HUD Preset",
            Self::Visibility => "HUD Visibility",
            Self::OnlineStyle => "Online Panels",
            Self::LobbyStyle => "Lobby Roster",
            Self::PanelPalette => "Panel Palette",
            Self::ChallengeStyle => "Challenge Style",
            Self::TimerStyle => "Timer Style",
            Self::PhoneStyle => "Phone Style",
            Self::MeatStyle => "Hall of Meat Style",
            Self::BarStyle => "Session Bar Style",
            Self::NewMap => "New Map",
            Self::TrailStyle => "Challenge Markers",
            Self::CityLife => "City Activity",
            Self::MenuLayout => "Menu Layout",
            Self::SongNotice => "Song Notification",
            Self::AdvancedOffboard => "Advanced Off-Board Controls",
            Self::TapHold => "Tap/Hold Threshold",
            Self::Interactions => "World Interactions",
            Self::Vending => "Vending Machines",
            Self::InteractionPrompts => "Interaction Prompts",
            Self::CanPhysics => "Discarded Drink Can Physics",
            Self::MapMotion => "Minimap Rotation",
            Self::MapHeading => "Player Arrow",
            Self::GridSnap => "Grid Snap",
            Self::Skate1Sky => "Skate 1 Skybox",
            Self::LiveMenus => "Unpaused Menus",
            Self::VanillaMenus => "Vanilla Menus",
            Self::SpotReplay => "Owned / Killed Replay",
            Self::OwnedStyle => "Owned Banner",
            Self::KilledStyle => "Killed Banner",
            Self::BarLayout => "Session Layout",
            Self::ClockStyle => "Clock Style",
            Self::EventsStyle => "Events Style",
            Self::HelperStyle => "Revert Helper Style",
            Self::TimerPosition => "Timer Position",
            Self::WindowsMusic => "Custom Music",
            Self::MapIcons => "Map Icons",
            Self::Symbols => "Button Icons",
            Self::Type => "Menu Font",
            Self::MenuText => "Menu Text Size",
            Self::CitySpawn => "Hub Spawn",
            Self::CityReconnect => "Reconnect to Hub",
            Self::Startup => "Start Game In",
            Self::Palette => "Menu Palette",
            Self::Backdrop => "Main Menu Scene",
            Self::Anchor => "Menu Anchor",
            Self::Opacity => "Panel Opacity",
            Self::Scale => "UI Scale",
            Self::Menus => "Menu Style",
        }
    }

    fn choices(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::ScreenEdges => &[("off", "Off"), ("on", "On")],
            Self::Studio => &[("room", "Pete's"), ("studio", "Studio")],
            Self::MinimapStyle => &[("square","Square"),("compass","Compass"),("original","Original"),("skate1","Skate 1"),("skate3","Skate 3")],
            Self::Location => &[("on","On"),("off","Off")],
            Self::Case => &[("caps","Uppercase"),("sentence","Sentence case")],
            Self::AutoCenter => &[("on","On"),("off","Off")],
            Self::LookOnly => &[("normal","Original"),("only","Camera only")],
            Self::IdleView => &[("off","Off"),("head","First person"),("circle","Circle"),("scenic","Scenic")],
            Self::IdleDelay => &[("30","30 seconds"),("60","1 minute"),("120","2 minutes"),("10","10 seconds")],
            Self::PhoneZoom => &[("off","Off"),("on","On")],
            Self::MenuSounds => &[("original","Skate 2"),("skate1","Skate 1"),("skate3","Skate 3"),("silent","Silent")],
            Self::MuteReda | Self::VanillaMenus | Self::LiveMenus | Self::SpotReplay => &[("off","Off"),("on","On")],
            Self::Visibility => &[("normal","Always"),("auto","Dynamic"),("minimal","Minimal")],
            Self::OnlineStyle => &[("auto","By challenge"),("studio","Studio"),("skate1","Skate 1"),("skate2","Skate 2"),("skate3","Skate 3")],
            Self::LobbyStyle => &[("auto","By challenge"),("skate1","Skate 1"),("skate2","Skate 2"),("skate3","Skate 3 CE"),("studio","Studio"),("compact","Compact"),("hidden","Hidden"),("rust3","Skate 3 Rust")],
            Self::Preset => &[("custom","Custom"),("skate1","Skate 1"),("skate2","Skate 2"),("skate3","Skate 3"),("studio","Studio")],
            Self::BarLayout => &[("default","By style"),("single","Single Bar")],
            Self::PanelPalette => &[("studio","Studio"),("skate1","Skate 1"),("skate2","Skate 2"),("skate3","Skate 3")],
            Self::ChallengeStyle | Self::TimerStyle | Self::PhoneStyle | Self::MeatStyle | Self::BarStyle | Self::ClockStyle | Self::EventsStyle | Self::HelperStyle => &[("studio","Studio"),("skate1","Skate 1"),("skate2","Skate 2"),("skate3","Skate 3"),("broadcast","Broadcast")],
            Self::TrickAccent => &[("default","Default"),("palette","Palette"),("heat","Multiplier")],
            Self::TimerPosition | Self::TrickPosition | Self::GoalPosition | Self::PulsePosition | Self::BailScorePosition | Self::RadarPosition | Self::PhonePosition | Self::BarPosition | Self::HelperPosition | Self::EventsPosition | Self::ClockPosition =>
                &[("auto","Default"),("tl","Top left"),("tc","Top middle"),("tr","Top right"),
                  ("ml","Middle left"),("mc","Center"),("mr","Middle right"),
                  ("bl","Bottom left"),("bc","Bottom middle"),("br","Bottom right")],
            Self::Windows => &[("off","Off"),("max","Always largest"),("min","Always smallest"),("custom","Custom set size"),("fit","Fit content")],
            Self::WindowWidth => &[("100","100%"),("105","105%"),("110","110%"),("115","115%"),("120","120%"),("80","80%"),("85","85%"),("90","90%"),("95","95%")],
            Self::CityReconnect => &[("on","On"),("off","Off")],
            // Freeskate keys from the base city's online location table.
            Self::CitySpawn => &[
                ("006a3975f0275eab","Waterfront"),
                ("2aaa9d198e54b5d4","Cougar Mountain Lower"),
                ("566a074836287359","Cougar Mountain Upper"),
                ("cb02b70ebdcd6ae7","Downtown East"),
                ("f74759c2886478ab","Downtown West"),
                ("8651d1b13d17939d","Lighthouse Park"),
                ("1a16df1624ce0935","Mega Compound"),
                ("66fdb47dd1fe8cdb","Old Spillway"),
                ("db64e2895d398091","Old Town"),
                ("1367360758022779","S.V. Stadium"),
                ("921fa869cdd9af7b","Slappy's"),
                ("e1ffaaf4668b1097","Stacks East"),
                ("70115664b0b63fc1","Stacks West"),
                ("9f105a8b577d224e","The Rez: Boneyard"),
                ("39973866470e7625","The Rez: Foundation"),
                ("048836d3811b4ee2","The Rez: Midtown"),
                ("302427a93de063c5","The Rez: Upper"),
            ],
            Self::Startup => &[("menu","Main Menu"),("offline","Offline"),("city","Online Hub")],
            Self::MenuText => &[("100","100%"),("105","105%"),("110","110%"),("115","115%"),("85","85%"),("90","90%"),("95","95%")],
            Self::HudScale => &[("100","100%"),("105","105%"),("110","110%"),("115","115%"),("120","120%"),("70","70%"),("75","75%"),("80","80%"),("85","85%"),("90","90%"),("95","95%")],
            Self::TrickStyle => &[("stack","Stack"),("ticket","Ticket"),("rail","Rail"),("name","Name only"),("off","Off"),("skate1","Skate 1"),("skate3","Skate 3"),("skate2","Skate 2")],
            Self::Animation => &[("slide","Slide"),("fade","Fade"),("rise","Rise"),("pop","Zoom"),("off","Off")],
            Self::MotionSpeed => &[("normal","Normal"),("quick","Quick"),("slow","Slow")],
            Self::OwnedStyle => &[("skate2","Skate 2"),("skate1","Skate 1"),("skate3","Skate 3")],
            Self::KilledStyle => &[("skate2","Skate 2"),("skate3","Skate 3")],
            Self::NewMap => &[("off","Off"),("on","On")],
            Self::MenuLayout => &[("classic","Classic"),("rail","Rail")],
            Self::SongNotice => &[("menu","Menu animation"),("slide","Slide"),("fade","Fade"),("off","Off")],
            Self::TapHold => &[
                ("100", "100 ms"),
                ("125", "125 ms"),
                ("150", "150 ms"),
                ("175", "175 ms"),
                ("200", "200 ms"),
                ("225", "225 ms"),
                ("250", "250 ms"),
                ("275", "275 ms"),
                ("300", "300 ms"),
                ("325", "325 ms"),
                ("350", "350 ms"),
                ("375", "375 ms"),
                ("400", "400 ms"),
                ("425", "425 ms"),
                ("450", "450 ms"),
                ("475", "475 ms"),
                ("500", "500 ms"),
            ],
            Self::AdvancedOffboard => &[("on", "On"), ("off", "Off")],
            Self::Interactions | Self::Vending | Self::InteractionPrompts | Self::CanPhysics =>
                &[("on","On"),("off","Off")],
            Self::MapMotion => &[("style","By style"),("north","Static"),("follow","Dynamic")],
            Self::MapHeading => &[("board","Board"),("camera","Camera")],
            Self::GridSnap => &[("off","Off"),("10","1%"),("25","2.5%"),("50","5%")],
            Self::Skate1Sky => &[("dynamic","Dynamic"),("skate1","Skate 1")],
            Self::CityLife => &[("standard","Standard"),("local","Local Hours")],
            Self::TrailStyle => &[("original","Skate 2"),("skate1","Skate 1"),("skate3","Skate 3"),("purple","Skate 3 Purple"),("off","Off")],
            Self::RoundFade => &[("white","White"),("blur","Blur"),("pixel","Pixelate"),("black","Black"),("none","None"),("static","TV Static")],
            Self::RowStyle => &[("rules","Lines"),("bands","Alternating"),("none","Off")],
            Self::WindowsMusic => &[("off","Off"),("on","On")],
            Self::CompassStyle => &[("standard","Standard"),("thin","Thin")],
            Self::ClockFormat => &[("24","24-hour"),("12","12-hour AM/PM")],
            Self::Sidekick => &[("original","Original"),("studio","Studio")],
            Self::SongOrder => &[("artist","Artist - Song"),("song","Song - Artist")],
            Self::MapIcons => &[("studio","Studio"),("original","Skate 2"),("sv","San Van"),("pc","Port Carverton"),("line","Outline"),("skate1","Skate 1"),("skate3","Skate 3")],
            Self::Symbols => &[("round","Round"),("square","Square"),("original","Skate 2"),("key","Keycap"),("plain","Minimal"),("skate1","Skate 1"),("skate3","Skate 3")],
            Self::Type => &[("clean","Clean"),("bold","Bold"),("narrow","Condensed"),("wide","Wide"),("skate1","Skate 1"),("skate3","Skate 3")],
            Self::Palette => &[("lime","Lime"),("ice","Ice"),("ember","Ember"),("mono","Mono"),("rose","Rose"),("mint","Mint"),("iris","Iris"),("gold","Gold")],
            Self::Backdrop => &[("random","Random"),("base","Skate 2"),("extra","Imported & DLC"),("skate1","Skate 1"),("skate3","Skate 3")],
            Self::Anchor => &[("left","Middle left"),("right","Middle right"),("tl","Top left"),("tc","Top middle"),("tr","Top right"),("center","Center"),("bl","Bottom left"),("bc","Bottom middle"),("br","Bottom right")],
            Self::Opacity => &[("85","85%"),("95","95%"),("100","100%"),("35","35%"),("50","50%"),("65","65%"),("75","75%")],
            Self::Scale => &[("100","100%"),("105","105%"),("110","110%"),("115","115%"),("120","120%"),("75","75%"),("80","80%"),("85","85%"),("90","90%"),("95","95%")],
            Self::Menus => &[("studio","Studio"),("original","Original (Skate 2)"),("skate1","Skate 1"),("skate3","Skate 3") ],
            Self::RevertPop => &[("on", "On"), ("off", "Off")],
        }
    }

    fn file(self) -> &'static str {
        match self {
            Self::ScreenEdges => "skate2-hud-screen-edges.txt",
            Self::RevertPop => "skate2-revert-pop.txt",
            Self::Studio => "skate2-studio.txt",
            Self::MinimapStyle => "skate2-menu-minimap.txt",
            Self::MapIcons => "skate2-menu-map-icons.txt",
            Self::SongOrder => "skate2-menu-song-order.txt",
            Self::Sidekick => "skate2-menu-sidekick.txt",
            Self::ClockFormat => "skate2-menu-clock-format.txt",
            Self::CompassStyle => "skate2-menu-compass.txt",
            Self::Location => "skate2-menu-location.txt",
            Self::Case => "skate2-menu-case.txt",
            Self::AutoCenter => "skate2-menu-center.txt",
            Self::LookOnly => "skate2-menu-look.txt",
            Self::IdleView => "skate2-menu-idle.txt",
            Self::IdleDelay => "skate2-menu-delay.txt",
            Self::PhoneZoom => "skate2-menu-zoom.txt",
            Self::TrickPosition => "skate2-hud-trick-position.txt",
            Self::GoalPosition => "skate2-hud-goal-position.txt",
            Self::PulsePosition => "skate2-hud-pulse-position.txt",
            Self::BailScorePosition => "skate2-hud-bailscore-position.txt",
            Self::RadarPosition => "skate2-hud-radar-position.txt",
            Self::PhonePosition => "skate2-hud-phone-position.txt",
            Self::BarPosition => "skate2-hud-bar-position.txt",
            Self::HelperPosition => "skate2-hud-helper-position.txt",
            Self::EventsPosition => "skate2-hud-events-position.txt",
            Self::ClockPosition => "skate2-hud-clock-position.txt",
            Self::Windows => "skate2-menu-windows.txt",
            Self::WindowWidth => "skate2-menu-width.txt",
            Self::HudScale => "skate2-menu-hud-size.txt",
            Self::TrickStyle => "skate2-menu-tricks.txt",
            Self::Animation => "skate2-menu-animation.txt",
            Self::MotionSpeed => "skate2-menu-speed.txt",
            Self::NewMap => "skate2-menu-atlas.txt",
            Self::TrailStyle => "skate2-challenge-markers.txt",
            Self::CityLife => "skate2-city-activity.txt",
            Self::MenuLayout => "skate2-menu-layout.txt",
            Self::SongNotice => "skate2-menu-now-playing.txt",
            Self::AdvancedOffboard => "skate2-advanced-offboard.txt",
            Self::TapHold => "skate2-tap-hold-ms.txt",
            Self::Interactions => "skate2-world-interactions.txt",
            Self::Vending => "skate2-world-vending.txt",
            Self::InteractionPrompts => "skate2-world-prompts.txt",
            Self::CanPhysics => "skate2-world-cans.txt",
            Self::MapMotion => "skate2-menu-motion-map.txt",
            Self::MapHeading => "skate2-menu-heading.txt",
            Self::GridSnap => "skate2-menu-grid.txt",
            Self::Skate1Sky => "skate2-skate1-sky.txt",
            Self::LiveMenus => "skate2-live-menus.txt",
            Self::VanillaMenus => "skate2-vanilla-menus.txt",
            Self::SpotReplay => "skate2-spot-replay.txt",
            Self::RoundFade => "skate2-menu-round.txt",
            Self::RowStyle => "skate2-menu-dividers.txt",
            Self::MenuSounds => "skate2-menu-sounds.txt",
            Self::MuteReda => "skate2-mute-reda.txt",
            Self::TrickAccent => "skate2-menu-trick-accent.txt",
            Self::Preset => "skate2-menu-preset.txt",
            Self::OnlineStyle => "skate2-online-style.txt",
            Self::Visibility => "skate2-visibility.txt",
            Self::LobbyStyle => "skate2-lobby-style.txt",
            Self::PanelPalette => "skate2-menu-panelpalette.txt",
            Self::ChallengeStyle => "skate2-menu-challengestyle.txt",
            Self::TimerStyle => "skate2-menu-timerstyle.txt",
            Self::PhoneStyle => "skate2-menu-phonestyle.txt",
            Self::MeatStyle => "skate2-menu-meatstyle.txt",
            Self::BarStyle => "skate2-menu-barstyle.txt",
            Self::OwnedStyle => "skate2-menu-owned.txt",
            Self::KilledStyle => "skate2-menu-killed.txt",
            Self::BarLayout => "skate2-menu-barlayout.txt",
            Self::ClockStyle => "skate2-menu-clockstyle.txt",
            Self::EventsStyle => "skate2-menu-eventsstyle.txt",
            Self::HelperStyle => "skate2-menu-helperstyle.txt",
            Self::TimerPosition => "skate2-menu-timer-position.txt",
            Self::WindowsMusic => "skate2-windows-music.txt",
            Self::Symbols => "skate2-menu-symbols.txt",
            Self::Type => "skate2-menu-type.txt",
            Self::MenuText => "skate2-menu-text-size.txt",
            Self::CitySpawn => "skate2-hub-spawn.txt",
            Self::CityReconnect => "skate2-hub-reconnect.txt",
            Self::Startup => "skate2-startup.txt",
            Self::Palette => "skate2-menu-palette.txt",
            Self::Backdrop => "skate2-menu-backdrop.txt",
            Self::Anchor => "skate2-menu-anchor.txt",
            Self::Opacity => "skate2-menu-opacity.txt",
            Self::Scale => "skate2-menu-scale.txt",
            Self::Menus => "skate2-menu-menus.txt",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preferences([usize; Setting::Preset as usize]);

// Stable renderer IDs for Skate 1, Skate 2, Skate 3 and Studio.
const PRESETS: usize = 4;
const STYLES: &[(Setting,[usize;PRESETS])] = &[
    (Setting::TrickStyle,      [5,7,6,0]),
    (Setting::TrickAccent,     [0,0,0,0]),
    (Setting::MinimapStyle,    [3,2,4,0]),
    (Setting::MapIcons,        [5,1,6,1]),
    (Setting::Symbols,         [5,2,6,0]),
    (Setting::MenuSounds,      [1,0,2,0]),
    (Setting::Type,            [4,0,5,1]),
    (Setting::Sidekick,        [1,1,1,1]),
    (Setting::PanelPalette,    [1,2,3,0]),
    (Setting::LobbyStyle,      [0,0,0,0]),
    (Setting::OnlineStyle,     [0,0,0,0]),
    (Setting::ChallengeStyle,  [1,2,3,0]),
    (Setting::OwnedStyle,      [1,0,2,0]),
    (Setting::KilledStyle,     [0,0,1,0]),
    (Setting::TimerStyle,      [1,2,3,0]),
    (Setting::PhoneStyle,      [1,2,3,0]),
    (Setting::MeatStyle,       [1,2,3,0]),
    (Setting::BarStyle,        [1,2,3,0]),
    (Setting::ClockStyle,      [1,2,3,0]),
    (Setting::EventsStyle,     [1,2,3,0]),
    (Setting::HelperStyle,     [1,2,3,0]),
];
impl Default for Preferences {
    fn default()->Self{
        let mut values=[0;Setting::Preset as usize];
        values[Setting::Type as usize]=1;
        values[Setting::MapIcons as usize]=1;
        values[Setting::TapHold as usize] = Setting::TapHold.fallback();
        Self(values)
    }
}
impl Preferences {
    pub(crate) fn preferred_city_spawn(self) -> Option<u64> {
        let slot = self.index(Setting::CitySpawn);
        (slot != 0).then(|| u64::from_str_radix(Setting::CitySpawn.choices()[slot].0, 16).ok()).flatten()
    }
    pub(crate) fn board_threshold(self) -> Option<u32> {
        (self.index(Setting::AdvancedOffboard) == 0)
            .then(|| 100 + 25 * self.index(Setting::TapHold) as u32)
    }
    pub fn index(self,s:Setting)->usize{
        if s == Setting::Preset {
            return (1..=PRESETS).find(|&i|STYLES.iter().all(|&(k,v)|self.0[k as usize]==v[i-1])).unwrap_or(0);
        }
        self.0[s as usize]
    }
    pub fn clock_hour(self, hour: u16) -> (u16, Option<&'static str>) {
        let hour = hour % 24;
        if self.index(Setting::ClockFormat) == 0 {
            (hour, None)
        } else {
            ((hour + 11) % 12 + 1, Some(if hour < 12 { "AM" } else { "PM" }))
        }
    }
    pub fn studio_sidekick(self) -> bool { self.index(Setting::Sidekick) == 1 }
    pub fn simplified(self) -> bool { self.index(Setting::VanillaMenus) == 0 }
    pub fn menus(self)->bool{self.index(Setting::Menus)!=1}
    /// Resolve the automatic roster against the visible package, preserving
    /// explicit choices independently of match standings in Studio.
    pub fn lobby_style(self) -> usize {
        match self.index(Setting::LobbyStyle) {
            0 => match self.index(Setting::ChallengeStyle) {
                v @ 1..=3 => v,
                4 => 5,
                _ => 4,
            },
            n => n,
        }
    }
    pub fn online_style(self) -> usize {
        match self.index(Setting::OnlineStyle) {
            0 => self.index(Setting::ChallengeStyle).min(4) % 4,
            n => n-1,
        }
    }
    pub fn studio_layout(self) -> usize {
        if self.index(Setting::Menus) == 0 { self.index(Setting::MenuLayout) } else { 0 }
    }
    pub fn horizontal_hub(self) -> bool { self.studio_layout() != 0 }

    pub fn hub_target(self, at: usize, count: usize, dx: i32, dy: i32, enabled: impl Fn(usize) -> bool) -> usize {
        if count < 2 || at >= count || (dx == 0 && dy == 0) { return at; }
        let step = if dx != 0 { dx.signum() } else { dy.signum() };
        (1..count).map(|i| (at as i32 + step * i as i32).rem_euclid(count as i32) as usize)
            .find(|&i| enabled(i)).unwrap_or(at)
    }
    pub fn menu_game(self) -> usize {
        match self.index(Setting::Menus) { 2 => 1, 3 => 3, _ => 0 }
    }

    // A full package is a view of the saved profile. Never write its defaults
    // into the individual Studio preferences, even on the first launch.
    fn effective(mut self) -> Self {
        let game=self.menu_game();
        if game == 0 { return self; }
        for &(setting, values) in STYLES {
            self.0[setting as usize] = values[game - 1];
        }
        for setting in [Setting::Anchor, Setting::Windows, Setting::Opacity, Setting::RowStyle,
            Setting::Animation, Setting::MotionSpeed, Setting::Case,
            Setting::CompassStyle, Setting::TrickPosition, Setting::GoalPosition, Setting::TimerPosition,
            Setting::PulsePosition, Setting::BailScorePosition, Setting::RadarPosition, Setting::PhonePosition,
            Setting::BarPosition, Setting::HelperPosition, Setting::EventsPosition, Setting::ClockPosition] {
            self.0[setting as usize] = 0;
        }
        self.0[Setting::Palette as usize] = if game==1 {7} else {1};
        // UI Scale already applies to every widget, including gameplay.
        self.0[Setting::HudScale as usize] = 0;
        self
    }
    pub fn right(self) -> bool {self.menus() && self.menu_slot()%3==2}
    pub fn menu_slot(self) -> usize {
        // Secondary panels and previews need to agree about which side
        // is occupied. Keep Classic's stored anchor independent of them.
        match self.studio_layout() {
            1 => 0, // Rail index
            _ => [3,5,0,1,2,4,6,7,8][self.index(Setting::Anchor)],
        }
    }
    pub fn window(self, fit:f32, min:f32, normal:f32, max:f32) -> f32 {
        match self.index(Setting::Windows) {
            1=>max, 2=>min, 3=>(normal*self.percent(Setting::WindowWidth)).clamp(min,max),
            4=>fit.clamp(min,max), _=>normal,
        }
    }
    pub fn menu_text(self) -> f32 {
        if self.index(Setting::Menus) == 0 { self.percent(Setting::MenuText) } else { 1. }
    }
    pub fn hud_scale(self) -> f32 {self.percent(Setting::HudScale)}
    pub fn transition(self) -> usize {self.index(Setting::RoundFade)}
    fn percent(self, setting: Setting) -> f32 {
        setting.choices()[self.index(setting)].0.parse::<f32>().unwrap_or(100.) * 0.01
    }
    pub fn scale(self) -> f32 {self.percent(Setting::Scale)}
    pub fn opacity(self) -> f32 {self.percent(Setting::Opacity)}
    pub fn studio(self) -> bool { self.0[Setting::Studio as usize] != 0 }

    pub fn screen_edges(self) -> bool {
        self.0[Setting::ScreenEdges as usize] != 0
    }

    pub fn revert_pop(self) -> bool {
        self.0[Setting::RevertPop as usize] == 0
    }

    pub fn label(self, setting: Setting) -> &'static str {
        setting.choices()[self.index(setting)].1
    }
}

fn save_root() -> PathBuf {
    std::env::var_os("SKATE2_SAVE_ROOT").map_or_else(|| PathBuf::from("saves"), PathBuf::from)
}

fn preferences() -> &'static RwLock<Preferences> {
    static CURRENT: OnceLock<RwLock<Preferences>> = OnceLock::new();
    CURRENT.get_or_init(|| {
        let root = save_root();
        let settings = [Setting::ScreenEdges, Setting::RevertPop, Setting::Studio, Setting::Menus, Setting::Backdrop, Setting::Palette, Setting::Type, Setting::Symbols, Setting::Anchor, Setting::Opacity, Setting::Scale, Setting::MapIcons, Setting::MinimapStyle, Setting::SongOrder, Setting::Sidekick, Setting::ClockFormat, Setting::CompassStyle,
            Setting::Location, Setting::Case, Setting::AutoCenter, Setting::LookOnly, Setting::IdleView, Setting::IdleDelay, Setting::PhoneZoom,
            Setting::TrickPosition, Setting::GoalPosition, Setting::PulsePosition, Setting::BailScorePosition, Setting::RadarPosition, Setting::PhonePosition, Setting::BarPosition, Setting::HelperPosition, Setting::EventsPosition, Setting::ClockPosition, Setting::WindowsMusic, Setting::Windows, Setting::WindowWidth, Setting::HudScale, Setting::TrickStyle, Setting::Animation, Setting::MotionSpeed, Setting::RoundFade, Setting::RowStyle, Setting::TimerPosition, Setting::MenuSounds, Setting::MuteReda, Setting::TrickAccent, Setting::ChallengeStyle, Setting::TimerStyle, Setting::PhoneStyle, Setting::MeatStyle, Setting::BarStyle, Setting::ClockStyle, Setting::EventsStyle, Setting::HelperStyle, Setting::PanelPalette, Setting::BarLayout, Setting::OwnedStyle, Setting::KilledStyle, Setting::NewMap, Setting::TrailStyle, Setting::CityLife, Setting::SpotReplay, Setting::LiveMenus, Setting::VanillaMenus, Setting::MenuText, Setting::Startup, Setting::CitySpawn, Setting::CityReconnect, Setting::LobbyStyle, Setting::Visibility, Setting::OnlineStyle, Setting::Skate1Sky, Setting::MenuLayout, Setting::GridSnap, Setting::MapHeading, Setting::MapMotion, Setting::SongNotice,
            Setting::Interactions, Setting::Vending, Setting::InteractionPrompts, Setting::CanPhysics,
            Setting::AdvancedOffboard, Setting::TapHold];
        debug_assert!(settings.iter().enumerate().all(|(i, &key)| key as usize == i));
        RwLock::new(Preferences(settings.map(|setting| {
            std::fs::read_to_string(root.join(setting.file())).ok()
                .and_then(|saved| {
                    setting.load_choice(saved.trim())
                })
                .unwrap_or_else(||setting.fallback())
        })))
    })
}

thread_local! {
    static ONLINE_PANEL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static STUDIO_MAP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Use the saved Studio controls for the tabbed map, even inside a full
/// package. Do not change the player's menu preference or other threads.
pub fn with_studio_map<R>(draw: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) { STUDIO_MAP.set(self.0); }
    }
    let _restore = Restore(STUDIO_MAP.replace(true));
    draw()
}

/// Scope the selected online package to just this UI draw, including
/// its menu animations, font, and glyphs. Never write through to the profile.
pub fn with_online_panel<R>(draw: impl FnOnce()->R)->R {
    struct Restore(bool);
    impl Drop for Restore { fn drop(&mut self){ ONLINE_PANEL.set(self.0); } }
    let _guard=Restore(ONLINE_PANEL.replace(true));
    draw()
}

pub fn current() -> Preferences {
    let mut prefs = *preferences().read().unwrap_or_else(std::sync::PoisonError::into_inner);
    use crate::ui::components::Component;
    let mods = crate::ui::components::current();
    if !mods.enabled(Component::Camera) {
        for key in [Setting::IdleView, Setting::LookOnly, Setting::AutoCenter] {
            prefs.0[key as usize] = 0;
        }
    }
    if !mods.enabled(Component::Startup) {
        prefs.0[Setting::Startup as usize] = 0;
        prefs.0[Setting::VanillaMenus as usize] = 1;
        prefs.0[Setting::LiveMenus as usize] = 0;
        prefs.0[Setting::CitySpawn as usize] = 0;
        prefs.0[Setting::CityReconnect as usize] = 1;
    }
    if !mods.enabled(Component::Sound) { prefs.0[Setting::MuteReda as usize] = 0; }
    if !mods.enabled(Component::Sidekick) { prefs.0[Setting::PhoneZoom as usize] = 0; }
    if !mods.enabled(Component::Themes) {
        prefs.0[Setting::Menus as usize] = 1;
        for &(setting, values) in STYLES { prefs.0[setting as usize] = values[1]; }
        prefs.0[Setting::Sidekick as usize] = 0;
        return prefs;
    }
    if STUDIO_MAP.get() {
        prefs.0[Setting::Menus as usize] = 0;
    }
    if ONLINE_PANEL.get() && prefs.index(Setting::Menus)==0 {
        prefs.0[Setting::Menus as usize]=match prefs.online_style(){1=>2,3=>3,_=>0};
    }
    prefs.effective()
}

fn encode_mix(prefs: Preferences) -> String {
    let mut lines = String::new();
    for &(key, _) in STYLES {
        lines.push_str(&format!("{}={}\n", key.file(), key.choices()[prefs.index(key)].0));
    }
    lines
}

fn decode_mix(text: &str) -> Option<Preferences> {
    let mut mix = Preferences::default();
    for &(key, _) in STYLES {
        if key==Setting::OnlineStyle && !text.lines().any(|s|s.starts_with(key.file())) {continue;}
        let value = text.lines().filter_map(|line| line.split_once('='))
            .find(|(file, _)| *file == key.file())?.1;
        mix.0[key as usize] = key.load_choice(value)?;
    }
    (mix.index(Setting::Preset) == 0).then_some(mix)
}

pub(crate) fn reset_offboard(setting: Setting) -> io::Result<()> {
    if matches!(setting, Setting::AdvancedOffboard | Setting::TapHold) {
        return adjust_value(setting, true, true);
    }
    Ok(())
}

pub(crate) fn adjust(setting: Setting, forward: bool) -> io::Result<()> {
    adjust_value(setting, forward, false)
}

fn adjust_value(setting: Setting, forward: bool, reset: bool) -> io::Result<()> {
    let mut current = preferences().write().unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = save_root();
    std::fs::create_dir_all(&root)?;
    let at = current.index(setting);
    let restore = if setting == Setting::Preset {
        let path = root.join("skate2-hud-custom.txt");
        if at == 0 {
            // Save only the fields that the next preset will overwrite.
            std::fs::write(path, encode_mix(*current))?;
            None
        } else if (forward && at == PRESETS) || (!forward && at == 1) {
            std::fs::read_to_string(path).ok().and_then(|s| decode_mix(&s))
        } else { None }
    } else { None };
    let mut save = |k: Setting, value: usize| -> io::Result<()> {
        std::fs::write(root.join(k.file()), format!("{}\n", k.choices()[value].0))?;
        current.0[k as usize] = value;
        Ok(())
    };
    if setting == Setting::Preset {
        if let Some(mix) = restore {
            for &(k, _) in STYLES { save(k, mix.index(k))?; }
            return Ok(());
        }
        let col = if forward { at%PRESETS } else if at<=1 {PRESETS-1} else {at-2};
        for &(k, values) in STYLES {save(k,values[col])?;}
    } else {
        let len = setting.choices().len();
        if reset {
            return save(setting, setting.fallback());
        }
        if setting == Setting::TapHold {
            return save(setting, if forward { (at + 1).min(len - 1) } else { at.saturating_sub(1) });
        }
        if matches!(setting,Setting::PhoneStyle | Setting::ClockStyle) {
            save(Setting::Sidekick,1)?;
        }
        let delta = if forward {1} else {len-1};
        let mut next = (at + delta) % len;
        while !setting.selectable(next) { next = (next + delta) % len; }
        save(setting,next)?;
    }
    Ok(())
}

#[test]
fn idle_look_survives_other_controls_until_movement_or_jump() {
    use crate::{input_pad::XboxPadSample, studio_controls::Controls};
    for mode in [1, 2] {
        let mut prefs = Preferences::default();
        prefs.0[Setting::IdleView as usize] = mode;
        prefs.0[Setting::IdleDelay as usize] = 3;
        let pad = XboxPadSample {
            buttons: 0, left_trigger: 0, right_trigger: 0,
            left_x: 0, left_y: 0, right_x: 0, right_y: 0,
        };
        let tick = |state: &mut Controls, packet, jump| state.camera_tick(prefs, Some(packet),
            false, jump, [0.; 3], [0.,0.,1.], [0.; 16], 55., [false;2]);
        for jump in [false, true] {
            let mut state = Controls::default();
            for _ in 0..600 { tick(&mut state, pad, false); }
            assert!(state.idle_view);
            let before = state.camera.unwrap().matrix;
            let mut p = pad;
            p.buttons = 0x0100;
            p.right_trigger = 200;
            p.right_x = 24000;
            p.right_y = -17000;
            tick(&mut state, p, false);
            assert!(state.idle_view);
            assert_ne!(before, state.camera.unwrap().matrix);
            if !jump { p.left_x = 24000; }
            tick(&mut state, p, jump);
            assert!(!state.idle_view);
            assert!(state.camera.is_none());
        }
    }
}

#[test]
fn replay_preference_is_independent_of_menu_style() {
    let mut prefs = Preferences::default();
    assert_eq!(prefs.label(Setting::SpotReplay), "Off");
    for menu in 0..Setting::Menus.choices().len() {
        prefs.0[Setting::Menus as usize] = menu;
        for replay in 0..2 {
            prefs.0[Setting::SpotReplay as usize] = replay;
            assert_eq!(prefs.effective().index(Setting::SpotReplay), replay);
        }
    }
}

#[test]
fn saved_mix_is_validated_and_keeps_only_style_fields() {
    let mut p = Preferences::default();
    p.0[Setting::Startup as usize] = 2;
    p.0[Setting::LobbyStyle as usize] = 6;
    let saved = encode_mix(p);
    let restored = decode_mix(&saved).unwrap();
    assert_eq!(restored.lobby_style(), 6);
    assert_eq!(restored.index(Setting::Startup), 0);
    assert!(decode_mix(&saved.replace("hidden", "broken")).is_none());
    assert!(decode_mix("skate2-lobby-style.txt=hidden").is_none());
    for menu in [2, 3] {
        p.0[Setting::Menus as usize] = menu;
        assert_eq!(p.effective().lobby_style(), p.menu_game());
        assert_eq!(p.lobby_style(), 6);
    }
}

#[test]
fn retired_styles_migrate_without_reindexing_renderers() {
    for (s, value, id) in [(Setting::MenuLayout,"chrome",0),(Setting::Menus,"beta",0),
        (Setting::Symbols,"key",0),(Setting::MapIcons,"line",1),(Setting::Visibility,"auto",0),
        (Setting::TrickStyle,"ticket",0),(Setting::MapIcons,"skate3",6)] {
        assert_eq!(s.load_choice(value),Some(id));
    }
}

#[test]
fn world_interactions_settings_are_independent_of_every_preset() {
    let settings = [Setting::Interactions, Setting::Vending, Setting::InteractionPrompts, Setting::CanPhysics];
    for col in 0..PRESETS {
        let mut prefs = Preferences::default();
        for &(key, values) in STYLES { prefs.0[key as usize] = values[col]; }
        for s in settings {
            assert_eq!(prefs.label(s), "On");
            assert_eq!(s.fallback(), 0);
            for (i, &(value, _)) in s.choices().iter().enumerate() {
                assert_eq!(s.load_choice(value), Some(i));
                prefs.0[s as usize] = i;
                assert_eq!(prefs.index(Setting::Preset), col + 1);
            }
        }
    }
}

#[test]
fn presets_match_persisted_styles_and_allow_individual_edits() {
    let mut prefs = Preferences::default();
    assert_eq!(prefs.label(Setting::Type), "Bold");
    assert_eq!(Setting::Preset.choices().len(), PRESETS + 1);
    for col in 0..PRESETS {
        for &(setting, values) in STYLES {
            prefs.0[setting as usize] = values[col];
            assert!(!prefs.label(setting).is_empty());
        }
        assert_eq!(prefs.index(Setting::Preset),col+1);
        prefs.0[Setting::TimerStyle as usize] ^= 1;
        assert_eq!(prefs.index(Setting::Preset),0);
    }
}

#[test]
fn packages_override_studio_without_erasing_it() {
    let mut profile = Preferences::default();
    profile.0[Setting::TrickPosition as usize] = 8;
    profile.0[Setting::BarLayout as usize] = 1;
    profile.0[Setting::RoundFade as usize] = 5;
    profile.0[Setting::Scale as usize] = 7;
    profile.0[Setting::HudScale as usize] = 3;
    for (choice, game) in [(2,1),(3,3)] {
        profile.0[Setting::Menus as usize] = choice;
        let view = profile.effective();
        assert!(view.menus());
        assert_eq!(view.index(Setting::Preset),game);
        assert_eq!(view.index(Setting::TrickPosition),0);
        assert_eq!(view.index(Setting::BarLayout),1);
        assert_eq!(view.transition(), 5);
        assert_eq!(view.label(Setting::OwnedStyle), if game == 1 { "Skate 1" } else { "Skate 3" });
        assert_eq!(view.label(Setting::KilledStyle), if game == 1 { "Skate 2" } else { "Skate 3" });
        assert_eq!(view.index(Setting::Scale),7);
        assert_eq!(view.hud_scale(),1.);
    }
    profile.0[Setting::Menus as usize] = 1;
    assert!(!profile.effective().menus());
    profile.0[Setting::Menus as usize] = 0;
    assert_eq!(profile.effective().index(Setting::TrickPosition),8);
    assert_eq!(profile.effective().index(Setting::Type),1);
    assert_eq!(profile.effective().index(Setting::HudScale),3);
}
