//! PC port: the Downloadable Content screen's packs and its Link DLCs (`ui::dlc_menu`), and what
//! a link refreshes: data read from the vaults is read again, with the new content's, when next
//! needed, as `StateDLCFlow` reloads the vaults (`LoadDLCAttribVaults` 0x827686f8) and
//! re-enumerates the challenges (`ReenumerateChallenges` 0x827575e0) after a content refresh.
use super::SelectedLiveSession;
use crate::ui::dlc_menu::{self, Pack};

impl<T, C> SelectedLiveSession<T, C> {
    /// The packs the host linked.
    pub fn set_linked_dlc(&mut self, packs: Vec<Pack>) {
        self.linked_dlc = packs;
    }

    pub(super) fn open_mods(&mut self) {
        let mut packs = vec![
            Pack { title: "Board Size".into(), description: String::new() },
            Pack { title: "Hair".into(), description: String::new() },
            Pack { title: "Hoodie".into(), description: String::new() },
            Pack { title: "Revert Pop Glitch".into(), description: String::new() },
            Pack { title: "Custom Graphics".into(), description: String::new() },
        ];
        if self.inner.assets.as_ref().is_some_and(|assets| crate::beta_wardrobe::installed(&assets.mounts)) {
            packs.push(Pack { title: "Skate 2 Beta Wardrobe".into(), description: String::new() });
        }
        if self.inner.assets.as_ref().is_some_and(|assets| crate::no_pants::installed(&assets.mounts)) {
            packs.push(Pack { title: "No Pants".into(), description: String::new() });
        }
        if crate::skate3::linked().is_some_and(|data| data.has_beta_wardrobe()) {
            packs.push(Pack { title: "Skate 3 Beta Wardrobe".into(), description: String::new() });
        }
        if self.inner.assets.as_ref().is_some_and(|assets| crate::cut_activities::installed(&assets.mounts)) {
            packs.push(Pack { title: "Cut Activities".into(), description: String::new() });
        }
        if self.inner.assets.as_ref().is_some_and(|assets| crate::gap_to_meat::installed(&assets.mounts)) {
            packs.push(Pack { title: "Gap to Meat".into(), description: String::new() });
        }
        if crate::unlimited_animations::installed() {
            packs.push(Pack { title: "Animations".into(), description: String::new() });
        }
        if crate::unlimited_tattoos::installed() {
            packs.push(Pack { title: "Tattoos".into(), description: String::new() });
        }
        if crate::skate_lighting::available() {
            packs.push(Pack { title: "SkateLighting".into(), description: String::new() });
        }
        if crate::beta_trick_callouts::archive().is_some() {
            packs.push(Pack { title: "Beta Trick Callouts".into(), description: String::new() });
        }
        if crate::beta_skate_profile::archive().is_some() {
            packs.push(Pack { title: "Beta Skate Profile".into(), description: String::new() });
        }
        if crate::hud_theme::installed() {
            packs.push(Pack { title: "HUD".into(), description: String::new() });
        }
        if crate::skate1_city::installed() {
            packs.push(Pack { title: crate::skate1_city::TITLE.into(), description: String::new() });
        }
        if crate::beta_audio::installed() {
            packs.push(Pack { title: "Beta Audio".into(), description: String::new() });
        }
        if let Some(menu) = self.main_menu.as_mut() {
            menu.dlc = Some(dlc_menu::Controller::new_mods(packs));
        }
    }

    /// Main menu row 4: FE state 25's screen with the linked packs.
    pub(super) fn open_dlc(&mut self) {
        let packs = self.linked_dlc.clone();
        if let Some(menu) = self.main_menu.as_mut() {
            menu.dlc = Some(dlc_menu::Controller::new(packs));
        }
    }

    /// Link DLCs was selected since the last call: the host opens its file picker.
    pub fn take_dlc_link_request(&mut self) -> bool {
        std::mem::take(&mut self.dlc_link_request)
    }

    /// Link Skate 3 Data was selected since the last call: the host opens its file picker for
    /// Skate 3's `default.xex`, then answers [`SelectedLiveSession::dlc_picked`] and
    /// [`SelectedLiveSession::dlc_linked`] as for downloadable content.
    pub fn take_skate3_link_request(&mut self) -> bool {
        std::mem::take(&mut self.skate3_link_request)
    }

    /// X on a linked pack since the last call: the row of the pack the host unlinks, then
    /// answers [`SelectedLiveSession::dlc_linked`] with the packs left.
    pub fn take_dlc_unlink_request(&mut self) -> Option<usize> {
        self.dlc_unlink_request.take()
    }

    /// The host's file picker closed, with files to link or none.
    pub fn dlc_picked(&mut self, any: bool) {
        if let Some(dlc) = self.main_menu.as_mut().and_then(|menu| menu.dlc.as_mut()) {
            dlc.picked(any);
        }
    }

    /// The host linked the picked files, or unlinked a pack: every pack now linked, sk8popup's
    /// report, and whether the packs changed. A new pack's vaults, unlocks and challenges join
    /// what reads the challenge system's database next, and its global locators the next
    /// location manager (`StateDLCFlow::LoadGlobalLocators`); an unlinked pack's leave them.
    pub fn dlc_linked(&mut self, packs: Vec<Pack>, report: String, changed: bool) {
        if changed {
            self.freeskate.data = None;
            self.online.locations = None;
            self.online.skate3_locations = None;
            // The server's matchmaking and lobby browser offer games at the new content's
            // challenges as well.
            if self.online.signed_in()
                && let Err(failure) = self.online_send_content()
            {
                eprintln!("online: content after the link: {failure}");
            }
        }
        self.linked_dlc.clone_from(&packs);
        if let Some(dlc) = self.main_menu.as_mut().and_then(|menu| menu.dlc.as_mut()) {
            dlc.linked(packs, report);
        }
    }

    /// The screen's intro finished (`ScreenManager.IntroComplete`).
    pub fn acknowledge_dlc(&mut self, intro: bool) {
        if let Some(dlc) = self.main_menu.as_mut().and_then(|menu| menu.dlc.as_mut()) {
            dlc.intro_complete |= intro;
        }
    }
}
