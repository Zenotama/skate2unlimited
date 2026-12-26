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
        let entry = |title: &str, description: &str, requires| Pack {
            title: title.into(), description: description.into(), requires,
        };
        let mut packs = vec![
            entry("Board Size", "Adjust deck length, width, wheels, and trucks.", None),
            entry("Body Shape", "Adjust height, body width, body depth, and head size.", None),
            entry("Hair", "Share hairstyles and switch between standard and hat fits.", None),
            entry("Hoodie", "Wear hats under hoods and show your T-shirt under open layers.", None),
            entry("Revert Pop Glitch", "Show timing and height feedback for manual revert pops.", None),
            entry("HUD", "Move HUD elements to the screen edges.", None),
            entry("Custom Graphics", "Import local artwork and place, resize, or rotate it.", None),
            entry("Face Details", "Customize iris color, freckles, eyeliner, and face paint.", None),
            entry("Board Finish", "Change the grip pattern, ply color, and truck bolt color.", None),
            entry("Pants Fit and Belts", "Adjust waist height, cuffs, and achievement buckles.", None),
            entry("Graphics Mod", "Enable Remastered lighting and Advanced Graphics in Unlimited Settings.", None),
            entry("Graphics Improvements", "Tune existing effects independently in Unlimited Settings.", None),
            entry("HDR Settings", "Calibrate the output independently on an HDR display.", None),
            entry("Travel Camera", "Select Full Flight, Quick Flight or Original Fade in Unlimited Settings.", None),
            entry("Skater Presets", "Use Edit Skater to save Body, Outfit and Board separately.", None),
            entry("Gore Settings", "Customize bail effects and Hall of Meat in Unlimited Settings.", None),
            entry("Sidekick", "Hold LB to take out the phone. Skate 1 artwork and sounds are optional.", None),
            entry("Skate 2 NPC Accessories", "Wear accessories from the original skaters and NPCs.", None),
        ];
        let assets = self.inner.assets.as_ref();
        let linked = crate::skate3::linked();
        let custom = std::env::current_exe().ok().and_then(|p| p.parent().map(|root| root.join("custom")));
        let present = |name: &str| custom.as_ref().is_some_and(|dir| dir.join(name).is_file());
        let mods = [
            (assets.is_some_and(|a| a.mounts.dlc_archives().into_iter().any(|p| crate::beta_wardrobe::is_skate1(p.data_path()))),
                "Skate 1 Wardrobe", "Browse imported clothing in Edit Skater.", "Link Skate 1 Data"),
            (present("Sidekick Skate 1.big"), "Sidekick Artwork", "Optional phone artwork and sounds. File check only.", "Sidekick Skate 1.big"),
            (present("HUD.big"), "Skate 1 HUD", "Optional HUD and map artwork. File check only.", "HUD.big"),
            (present("HUD Skate 3.big"), "Skate 3 HUD", "Optional HUD artwork. File check only.", "HUD Skate 3.big"),
            (present("No Pants.big"), "No Pants", "Optional wardrobe data. File check only.", "No Pants.big"),
            (assets.is_some_and(|a| crate::beta_wardrobe::installed(&a.mounts)),
                "Skate 2 Beta Wardrobe", "Equip October apparel, gear, and expanded piercings.", "skate2_beta_wardrobe.big"),
            (linked.as_ref().is_some_and(|d| d.has_beta_wardrobe()),
                "Skate 3 Beta Wardrobe", "Equip seven Skate 3 beta shirt designs.", "Skate 3 import + skate3_beta_cac.big"),
            (linked.is_some(), "Skate 3 Skaters",
                "Play as linked skaters and switch appearances in Freeskate.", "Skate 3 import"),
            (linked.is_some(), "Skate 3 Female Model", "Use the Skate 3 female skater and her own saved appearance.", "Skate 3 import"),
            (assets.is_some_and(|a| crate::cut_activities::installed(&a.mounts)),
                "Cut Activities", "Play restored October challenges including Lighthouse Rally.", "Cut Activities.big"),
            (assets.is_some_and(|a| a.mounts.contains_path(r"data\beta_pedestrians\BAM_Sim.xsm")),
                "Beta Pedestrians", "Restore the October pedestrian variety and spawn data.", "Beta Pedestrians.big"),
            (assets.is_some_and(|a| a.mounts.contains_path(r"data\db\mondocorp_doors.vlt")),
                "MondoCorp Interior", "Restore the interior entrance and the unlock sequence.", "MondoCorp Interior.big"),
            (assets.is_some_and(|a| crate::gap_to_meat::installed(&a.mounts)),
                "Gap to Meat", "Play the restored October Hall of Meat challenge.", "GapToMeat.big"),
            (crate::unlimited_animations::installed(), "Animations",
                "Choose beta animations, gestures, and pro push styles.", "Animations.big"),
            (crate::unlimited_tattoos::installed(), "Tattoos",
                "Place and adjust tattoos by body region, including personal graphics.", "Tattoos.big"),
            (!crate::custom_graphics::skate3_logos().is_empty(), "Skate 3 Logos",
                "Browse Skate 3 logos for clothing, decks, and tattoo artwork.", "CustomGraphics.big"),
            (crate::skate_lighting::available(), "SkateLighting",
                "Adjust sun, ambient lighting, and post-processing.", "SkateLighting.big"),
            (crate::beta_trick_callouts::archive().is_some(), "Beta Trick Callouts",
                "Hear the October beta's trick-name callouts.", "Beta Trick Callouts.big"),
            (crate::beta_skate_profile::archive().is_some(), "Beta Skate Profile",
                "Use the October skate profile and skater portrait.", "Beta Skate Profile.big"),
            (crate::skate1_city::installed(), crate::skate1_city::TITLE,
                "Skate San Vanelona in Free Skate and Party Play and travel between cities.", "Link Skate 1 Data"),
        ];
        for pack in &mut packs {
            pack.title.insert_str(0, "[X] ");
        }
        for (available, title, description, requires) in mods {
            let marker = if available { "[X]" } else { "[ ]" };
            let missing = if !available && title == "Skate 3 Beta Wardrobe" {
                match (linked.is_some(), present("skate3_beta_cac.big")) {
                    (false, true) => "Skate 3 import",
                    (true, _) => "skate3_beta_cac.big",
                    _ => requires,
                }
            } else { requires };
            packs.push(entry(&format!("{marker} {title}"), description, Some(missing)));
        }
        packs.sort_by_cached_key(|p| p.title[4..].to_lowercase());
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

    pub fn take_skate1_link_request(&mut self) -> bool {
        std::mem::take(&mut self.skate1_link_request)
    }

    pub fn skate1_progress(&mut self, percent: u8) {
        if let Some(dlc) = self.main_menu.as_mut().and_then(|menu| menu.dlc.as_mut()) {
            dlc.state.page = crate::ui::dlc_menu::Page::Importing(percent);
        }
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
