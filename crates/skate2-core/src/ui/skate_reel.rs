//! MainMenuOnlineOptions23 and the offline path from it to SkateReelGeneral55 and
//! MyFootage56. Native options82643650/826436b0, selection82674b58,
//! general826ab510, local media826a5ec0/826a0c80/826a0e38. Signed in to the dedicated server,
//! Unlimited groups finding and joining games above matchmaking, identity
//! and the two local browsers. Ranked and profile services are unavailable.
use super::{pause_menu::PauseMenuInput,replay_editor::{Footage,FootageItem,Popup}};
pub const ONLINE_LABELS:[&str;8]=["#Lobby Browser","#Join By Code","ID_ONLINEOPTIONS_FREEKSKATE",
    "ID_ONLINEOPTIONS_UNRANKEDONLINE","#Edit Nickname","ID_ONLINEOPTIONS_SKATEREELBROWSER",
    "ID_ONLINE_HUB_CREATEASPOT_BROWSER","#Name Color"];
pub const DESCRIPTIONS:[&str;5]=["ID_SKATE_REEL_MY_FOOTAGE_DESC","ID_SKATE_REEL_COMMUNITY_DESC",
    "ID_SKATE_REEL_FRIEND_SHARED_DESC","ID_SKATE_REEL_RECENTLY_SAVED_DESC","ID_SKATE_REEL_RECENTLY_UPLOADED_DESC"];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Page {Online,General,Footage,Photo(u32),Replay}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Action {None,Back,Browse(bool),Delete(bool,u32),Load(u32),Photo(u32),CreateASpot,EditNickname,JoinByCode}
/// What the Online options start online: `GoToCustomFreeSkate` (FE state 68) and
/// `OnlineOptionPopupCallback` 8266a6c0's quick match (`StartUnrankedCustomMatch(Challenge_None,
/// quick)`) and custom match (`GoToUnrankedCustomMatch`, FE state 69), and the Lobby Browser.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OnlineAction {Freeskate,QuickMatch,CustomMatch,LobbyBrowser}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Snapshot {pub page:Page,pub selected:usize,pub footage:Option<Footage>,pub popup:Option<Popup>,pub rating:bool,pub stars:u8,
    /// OnMenuGetItemEnabled826436b0 of each Online options row.
    pub enabled:[bool;8], pub name_picker:Option<[u32;3]>}
#[derive(Clone,Copy)]
enum Dialog {Options(bool,u32),Delete(bool,u32),Notice,Match,Matching}
pub struct Controller {
    pub page:Page,pub ready:bool,pub pending:Action,
    selected:usize,online_selected:usize,footage:Option<Footage>,popup:Option<(Dialog,Popup)>,
    sounds:Vec<&'static str>,busy:bool,
    rating:bool,stars:u8,
    /// `Fesl::HubSingle` is `CONNECTION_READY`: signed in to the dedicated server.
    pub signed_in:bool,
    online:Option<OnlineAction>,
    name_picker:Option<super::colour_picker::Hsv>,
}
impl Controller {
    pub fn new()->Self {Self {page:Page::Online,ready:false,pending:Action::None,selected:5,online_selected:5,
        footage:None,popup:None,sounds:Vec::new(),busy:false,rating:false,stars:5,signed_in:false,online:None,name_picker:None}}
    pub(super) fn local_media(&self) -> Option<bool> {
        self.footage.as_ref().map(|items| items.replay)
    }
    pub(super) fn new_local(replay: bool) -> Self {
        let mut reel = Self { page: Page::Footage, pending: Action::Browse(replay), selected: 0, ..Self::new() };
        // Keep the browser available to show an error and go back if the first read fails.
        reel.loaded(replay, Vec::new());
        reel.busy = true;
        reel
    }

    pub fn snapshot(&self)->Snapshot {Snapshot {page:self.page,selected:self.selected,rating:self.rating,stars:self.stars,
        footage:if self.page==Page::Footage {self.footage.clone()} else {None},popup:self.popup.as_ref().map(|(_,p)|p.clone()),
        name_picker:self.name_picker.map(|v| [v.hue,v.saturation,v.intensity].map(f32::to_bits)),
        enabled:std::array::from_fn(|row|self.enabled(row))}}
    /// Local tools remain available without a connection. Edit Nickname
    /// (always on): Skate.Reel and Create-a-Spot always; Freeskate and Unranked only when
    /// connected, as the Lobby Browser and Join By Code.
    fn enabled(&self,row:usize)->bool {matches!(row,4..=7)||(self.signed_in && row<4)}
    pub(crate) fn set_connected(&mut self, connected: bool) {
        if self.page == Page::Online && self.signed_in != connected {
            if connected && self.selected == 5 && self.online_selected == 5 {
                self.selected = 0;
            } else if !connected && self.selected < 4 {
                self.selected = 5;
            }
        }
        self.signed_in = connected;
    }
    /// The online screen the Online options asked for.
    pub fn take_online_action(&mut self)->Option<OnlineAction> {self.online.take()}
    /// A failed sign-in or matchmaking: its notice over the Online options.
    pub fn online_notice(&mut self,description:&str) {self.busy=false;
        self.popup(Dialog::Notice,"ID_EANATION",description,&["ID_COMMON_OK"],false);}
    pub fn city_loading(&mut self) {
        self.popup(Dialog::Matching, "ID_EANATION", "#Finding a session in All of New San Van...", &[], false);
    }
    /// `OnlineBackEnd::OpenLoadingPopup` (0x825665e8) while a quick match searches: popup 38,
    /// `ID_ONLINE_MATCHING_SKATERS` with no options, not cancellable.
    pub fn matching(&mut self) {self.popup(Dialog::Matching,"ID_EANATION","ID_ONLINE_MATCHING_SKATERS",&[],false);}
    /// Join By Code's search, under the same popup: the game with the code, or a notice.
    pub fn joining_by_code(&mut self) {self.popup(Dialog::Matching,"ID_EANATION","#Joining the lobby...",&[],false);}
    pub fn take_sounds(&mut self)->Vec<&'static str> {std::mem::take(&mut self.sounds)}
    /// The sounds of a screen over the Online options.
    pub fn extend_sounds(&mut self,sounds:Vec<&'static str>) {self.sounds.extend(sounds);}
    pub fn take_action(&mut self)->Action {std::mem::replace(&mut self.pending,Action::None)}
    fn page(&mut self,page:Page) {self.page=page;self.ready=false;}
    fn popup(&mut self,kind:Dialog,title:&str,description:&str,options:&[&str],cancellable:bool) {
        self.sounds.push("FE_SOUND_CORE_POPUP");self.popup=Some((kind,Popup {title:title.into(),description:description.into(),
            options:options.iter().map(|s|(*s).into()).collect(),selected:0,cancellable}));
    }
    pub fn failed(&mut self,message:&str) {self.busy=false;
        self.popup(Dialog::Notice,"ID_COMMON_WARNING_TITLE",&format!("#{message}"),&["ID_COMMON_OK"],false);}
    pub fn localized_notice(&mut self,description:&str) {self.busy=false;
        self.popup(Dialog::Notice,"ID_COMMON_WARNING_TITLE",description,&["ID_COMMON_OK"],false);}
    pub fn loaded(&mut self,replay:bool,items:Vec<FootageItem>) {
        if let Some(b)=self.footage.as_mut().filter(|b|b.replay==replay) {
            b.items=items;b.selected=b.selected.min(b.items.len().saturating_sub(1));
            b.first=(b.first.min(b.selected)/3)*3;b.slider_start=b.selected.saturating_sub(5);
        } else {self.footage=Some(Footage {replay,items,selected:0,first:0,slider_start:0,ready:false});}
        self.busy=false;
    }
    pub fn replay_opened(&mut self) {self.busy=false;self.page(Page::Replay);}
    pub fn replay_closed(&mut self) {self.page(Page::Footage);}
    pub fn photo_opened(&mut self,slot:u32) {self.busy=false;self.rating=false;self.stars=5;self.page(Page::Photo(slot));}
    pub fn update(&mut self,input:PauseMenuInput,focused:bool)->Action {
        if !focused||!self.ready||self.busy {return Action::None;}
        if self.popup.is_none() && let Some(hsv) = self.name_picker.as_mut() {
            use super::colour_picker::{step, PickerInput};
            if input.cancel {
                self.name_picker = None;
                self.sounds.push("FE_SOUND_CORE_B_BUTTON");
            } else if input.select || input.misc {
                let rgb = (!input.misc).then(|| hsv.display().map(|v| (255. * v).round() as u8));
                if save_name_colour(rgb).is_ok() {
                    self.sounds.push("FE_SOUND_CORE_A_BUTTON");
                } else {
                    self.online_notice("#Could not save name color.");
                }
                self.name_picker = None;
            } else {
                *hsv = step(*hsv, &PickerInput {
                    stick: [input.morph_axis, input.left_stick_y],
                    right_stick: input.right_stick,
                    triggers: input.triggers,
                    nudge: [i8::from(input.dpad_right) - i8::from(input.dpad_left),
                            i8::from(input.dpad_down) - i8::from(input.dpad_up)],
                }, 1. / 60.);
            }
            return Action::None;
        }
        if let Some((kind,popup))=self.popup.as_mut() {
            if input.cancel&&popup.cancellable {self.popup=None;self.sounds.push("FE_SOUND_CORE_B_BUTTON");return Action::None;}
            // A popup without options has no picker items to move between or select.
            if popup.options.is_empty() {return Action::None;}
            for (pressed,up) in [(input.up,true),(input.down,false)] {if pressed {
                popup.selected=(popup.selected+if up {popup.options.len()-1} else {1})%popup.options.len();
                self.sounds.push(if up {"FE_SOUND_CORE_NAV_UP"} else {"FE_SOUND_CORE_NAV_DOWN"});
            }}
            if !input.select {return Action::None;}
            let (kind,index)=(*kind,popup.selected);self.popup=None;self.sounds.push("FE_SOUND_CORE_A_BUTTON");
            match kind {
                // OnlineOptionPopupCallback8266a6c0: Quick or Custom.
                Dialog::Match=>{self.online=Some(if index==0 {OnlineAction::QuickMatch} else {OnlineAction::CustomMatch});}
                Dialog::Options(replay,slot) if index==0=>{self.busy=true;return if replay {Action::Load(slot)} else {Action::Photo(slot)};}
                Dialog::Options(replay,slot)=>self.popup(Dialog::Delete(replay,slot),"ID_COMMON_WARNING_TITLE",
                    if replay {"ID_MEMCARD_PROMPT_DELETE_REPLAY"} else {"ID_MEMCARD_PROMPT_DELETE_PHOTO"},&["ID_COMMON_NO","ID_COMMON_YES"],false),
                Dialog::Delete(replay,slot) if index==1=>{self.busy=true;return Action::Delete(replay,slot);}
                _=>()
            }
            return Action::None;
        }
        if input.cancel {
            // ReceiveInput826a6400 ignores B after entering eRatePhoto.
            if matches!(self.page,Page::Photo(_))&&self.rating {return Action::None;}
            self.sounds.push("FE_SOUND_CORE_B_BUTTON");
            match self.page {
                Page::Online=>return Action::Back,
                Page::General=>{self.selected=self.online_selected;self.page(Page::Online);}
                Page::Footage if !skate2_net::online_play_enabled() => return Action::Back,
                Page::Footage=>{self.selected=0;self.page(Page::General);}
                Page::Photo(_) if !skate2_net::online_play_enabled() => self.page(Page::Footage),
                // IsCurrentMyPhoto8268f470 returns false with no FESL user;
                // the original offline B path still enters the rating panel.
                Page::Photo(_)=>{self.rating=true;self.stars=5;},Page::Replay=>()
            }return Action::None;
        }
        match self.page {
            Page::Online=>{
                let prefs=crate::hud_theme::current();
                if prefs.horizontal_hub() {
                    let dx=i32::from(input.right || input.right_shift)-i32::from(input.left || input.left_shift);
                    let dy=i32::from(input.down)-i32::from(input.up);
                    let next=prefs.hub_target(self.selected,ONLINE_LABELS.len(),dx,dy,|i| self.enabled(i));
                    if next!=self.selected {
                        self.selected=next;
                        let reverse=if dx!=0 {dx<0} else {dy<0};
                        self.sounds.push(if reverse {"FE_SOUND_CORE_NAV_UP"} else {"FE_SOUND_CORE_NAV_DOWN"});
                    }
                } else {
                    for (pressed,up) in [(input.up,true),(input.down,false)] {if pressed {
                        // The picker steps over the rows OnMenuGetItemEnabled826436b0 disables.
                        let count=ONLINE_LABELS.len();
                        for step in 1..count {
                            let row=if up {(self.selected+count*step-step)%count} else {(self.selected+step)%count};
                            if self.enabled(row) {self.selected=row;break;}
                        }
                        self.sounds.push(if up {"FE_SOUND_CORE_NAV_UP"} else {"FE_SOUND_CORE_NAV_DOWN"});
                    }}
                }
                if input.select && self.enabled(self.selected) {self.sounds.push("FE_SOUND_CORE_A_BUTTON");self.online_selected=self.selected;
                    // OnMenuSelect82674b58.
                    match self.selected {
                        0=>self.online=Some(OnlineAction::LobbyBrowser),
                        1=>return Action::JoinByCode,
                        2=>self.online=Some(OnlineAction::Freeskate),
                        // InitOnlineMenuPopup826713e8.
                        3=>self.popup(Dialog::Match,"ID_ONLINEOPTIONS_UNRANKEDONLINE","ID_ONLINEOPTIONS_CHOOSE_MATCH",
                            &["ID_ONLINEOPTIONS_QUICK_MATCH","ID_ONLINEOPTIONS_CUSTOM_MATCH"],true),
                        4=>return Action::EditNickname,
                        5=>{self.selected=0;self.page(Page::General);}
                        6=>return Action::CreateASpot,
                        7=>self.name_picker = Some(super::colour_picker::Hsv::from_rgb(
                            name_colour().unwrap_or([255; 3]).map(|v| f32::from(v) / 255.))),
                        _=>{}
                    }}
            }
            Page::General=>{
                // Original five-tile grid: top row2, bottom row3; vertical
                // navigation maps the rightmost columns together.
                for (pressed,vertical,left,sound) in [(input.up,true,true,"FE_SOUND_SKATE_REEL_NAV_UP"),
                    (input.down,true,false,"FE_SOUND_SKATE_REEL_NAV_DOWN"),(input.left,false,true,"FE_SOUND_SKATE_REEL_NAV_LEFT"),
                    (input.right,false,false,"FE_SOUND_SKATE_REEL_NAV_RIGHT")] {if pressed {
                    self.selected=if vertical {match self.selected {0=>2,1=>4,2=>0,_=>1}}
                        else if self.selected<2 {1-self.selected} else {2+(self.selected-2+if left {2} else {1})%3};
                    self.sounds.push(sound);
                }}
                if input.select {if self.selected==0 {self.page(Page::Footage);self.busy=true;return Action::Browse(true);}
                    self.popup(Dialog::Notice,"ID_EANATION","ID_ONLINE_PLEASE_SIGN_IN",&["ID_COMMON_OK"],false);}
            }
            Page::Footage=>{
                let Some(b)=&mut self.footage else {return Action::None};
                if input.misc {let replay=!b.replay;self.busy=true;self.sounds.push("FE_SOUND_CORE_X_BUTTON");return Action::Browse(replay);}
                for (pressed,key) in [(input.up,12),(input.down,13),(input.left,14),(input.right,15)] {if pressed {
                    b.navigate(key);self.sounds.push(match key {12=>"FE_SOUND_CORE_NAV_UP",13=>"FE_SOUND_CORE_NAV_DOWN",14=>"FE_SOUND_CORE_NAV_LEFT",_=>"FE_SOUND_CORE_NAV_RIGHT"});
                }}
                if input.select&&let Some(item)=b.items.get(b.selected) {
                    let (replay,slot)=(b.replay,item.slot);
                    self.popup(Dialog::Options(replay,slot),if replay {"ID_SKATE_REEL_REPLAY_MOVIE"} else {"ID_SKATEREEL_PHOTO"},"#",
                        &[if replay {"ID_SKATEREEL_LOAD_REPLAY"} else {"ID_SKATEREEL_VIEW_PHOTO"},"ID_SKATEREEL_DELETE_PHOTO"],true);
                }
            }
            Page::Photo(_)=>{
                if self.rating {if input.left {self.stars=self.stars.saturating_sub(1);self.sounds.push("FE_SOUND_CORE_NAV_LEFT");}
                    if input.right {self.stars=(self.stars+1).min(10);self.sounds.push("FE_SOUND_CORE_NAV_RIGHT");}}
                if input.select {self.sounds.push("FE_SOUND_CORE_A_BUTTON");self.page(Page::Footage);}
            }
            Page::Replay=>()
        }
        Action::None
    }
}

#[test]
fn connected_picker_starts_at_rooms_and_disconnect_returns_to_local_media() {
    let mut reel = Controller::new();
    assert_eq!(reel.snapshot().enabled, [false, false, false, false, true, true, true, true]);
    reel.set_connected(true);
    assert_eq!(ONLINE_LABELS[reel.snapshot().selected], "#Lobby Browser");
    reel.set_connected(false);
    assert_eq!(ONLINE_LABELS[reel.snapshot().selected], "ID_ONLINEOPTIONS_SKATEREELBROWSER");
}

fn colour_file() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("SKATE2_SAVE_ROOT").unwrap_or_else(|| "saves".into()))
        .join("online-name-color.txt")
}

pub(crate) fn name_colour() -> Option<[u8; 3]> {
    let text = std::fs::read_to_string(colour_file()).ok()?;
    parse_rgb(text.trim().as_bytes())
}

pub(crate) fn parse_rgb(bytes: &[u8]) -> Option<[u8; 3]> {
    if bytes.len() != 6 || !bytes.iter().all(u8::is_ascii_hexdigit) { return None; }
    let [_, r, g, b] = u32::from_str_radix(std::str::from_utf8(bytes).ok()?, 16).ok()?.to_be_bytes();
    Some([r, g, b])
}

fn save_name_colour(rgb: Option<[u8; 3]>) -> std::io::Result<()> {
    let path = colour_file();
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
    let value = rgb.map_or_else(|| "auto".into(), |[r,g,b]| format!("{r:02X}{g:02X}{b:02X}"));
    std::fs::write(path, value)
}

#[test]
fn online_wheel_consumes_navigation_and_cancel() {
    let mut reel = Controller::new();
    reel.ready = true;
    reel.selected = 7;
    reel.update(PauseMenuInput { select: true, ..Default::default() }, true);
    let before = reel.snapshot().name_picker.unwrap();
    reel.update(PauseMenuInput { dpad_right: true, ..Default::default() }, true);
    assert_ne!(before, reel.snapshot().name_picker.unwrap());
    assert_eq!(reel.update(PauseMenuInput { cancel: true, ..Default::default() }, true), Action::None);
    assert!(reel.snapshot().name_picker.is_none());
    assert_eq!(reel.selected, 7);
    assert_eq!(parse_rgb(b"00fF24"), Some([0,255,36]));
    assert_eq!(parse_rgb(b"auto"), None);
    assert_eq!(parse_rgb(b"+f0033"), None);
}
