//! October layout projected from the native skate.Profile state.
use super::{assets::{Assets, MovieAsset, textures}, clips::{Child, Clip}, objective_movie::text_field_width};
use crate::gpu_renderer::RenderResult as Result;
use skate2_core::{beta_skate_profile::{AWARDS, Diy, OBJECTS, Snapshot}, texture::NativeTexture, ui::skate_profile::View};
use skate2_formats::{apt::{Animation, Character, Geometry, Rect}, localization::{Histogram, LanguageCategory, string_hash}};
use std::{collections::BTreeMap, sync::OnceLock};

mod portrait;
pub(super) use portrait::{refresh as refresh_portrait, upload as portrait_image};
static STRINGS: OnceLock<BTreeMap<u32, Vec<u16>>> = OnceLock::new();
static AWARD_TEXTURES: OnceLock<BTreeMap<(&'static str, bool), String>> = OnceLock::new();
const OWNER: &str = "october_skateprofile";

fn prefixed(bytes: &[u8], prefix: &str) -> Result<Vec<NativeTexture>> {
    let mut images = textures(bytes)?;
    for image in &mut images {
        image.name.insert_str(0, prefix);
    }
    Ok(images)
}

fn find<'a>(clip: &'a Clip, path: &[&str]) -> Option<&'a Clip> {
    let Some((name, tail)) = path.split_first() else { return Some(clip) };
    let child = clip.children.values().find(|entry| entry.entry.name.as_deref() == Some(name))?;
    find(&child.clip, tail)
}

fn node<'a>(clip: &'a mut Clip, path: &[&str]) -> Result<&'a mut Clip> {
    clip.named(path)
}

fn goto(assets: &Assets, clip: &mut Clip, label: &str, offset: usize) -> Result<()> {
    let at = clip.definition(assets)?.movie().and_then(|movie| movie.label_frame(label))
        .ok_or_else(|| format!("missing October profile frame {label}"))?;
    *clip = Clip::static_frame(assets, clip.asset, clip.character, at + offset, 0)?;
    Ok(())
}

fn measure(assets: &Assets, field: &Clip, units: &[u16]) -> Result<f32> {
    let mut clip = field.clone();
    clip.text = Some(units.to_vec());
    text_field_width(&clip, assets)
}

fn trace() -> bool {
    std::env::var_os("SKATE2_TRACE_BETA_PROFILE").is_some()
}
const LANGUAGE: &str = "data/fe/languages/english/language_english";
const DISPLAY: &[&str] = &["mProfile", "mContent", "mDisplay_sp"];
const TABS: [(&str, &str); 4] = [
    ("ID_PROFILE_SINGLEPLAYER_TAB_STATS", "Stats"),
    (
        "ID_PROFILE_SINGLEPLAYER_TAB_PERSONALBESTS",
        "Personal Bests",
    ),
    ("ID_PROFILE_SINGLEPLAYER_TAB_DIY", "D.I.Y. Leaderboard"),
    ("ID_PROFILE_SINGLEPLAYER_TAB_AWARDS", "Awards"),
];
pub(super) fn load(assets: &mut Assets) -> Result<Option<usize>> {
    let Some(archive) = skate2_core::beta_skate_profile::archive() else { return Ok(None) };
    let path = "data/fe/source/screens/onlinehub/skateprofile";
    let bytes = archive.read_path(&format!("{path}.apt"))?;
    let mut movie = Animation::parse(&bytes, &archive.read_path(&format!("{path}.const"))?)?;
    let geometry = Geometry::parse(&archive.read_path(&format!("{path}.geo"))?)?;
    let mut textures: BTreeMap<_, _> =
        prefixed(&archive.read_path(&format!("{path}.rx2"))?, "october_")?
            .into_iter()
            .map(|texture| (texture.name.to_ascii_lowercase(), texture))
            .collect();
    let mut award_textures = BTreeMap::new();
    for award in AWARDS {
        for (unlocked, suffix) in [(false, "_dim"), (true, "")] {
            let path = format!(r"data\fe\source\images\awards\{award}{suffix}.rx2");
            if archive.archive().find_path(&path).is_none() {
                continue;
            }
            for texture in prefixed(&archive.read_path(&path)?, "october_")? {
                let name = texture.name.to_ascii_lowercase();
                award_textures.insert((award, unlocked), name.clone());
                textures.insert(name, texture);
            }
        }
    }
    let _ = AWARD_TEXTURES.set(award_textures);
    // Bounds for the image-renderer import's PC texture draw.
    movie.characters.push(Some(Character::Shape {
        bounds: Rect {
            left: 0.,
            top: 0.,
            right: 96.,
            bottom: 218.,
        },
    }));
    let hist =
        Histogram::parse(&archive.read_path(&format!("{LANGUAGE}_histogram_skate2ng.bin"))?)?;
    let mut strings = BTreeMap::new();
    for category in ["global", "frontend"] {
        let packed = archive.read_path(&format!("{LANGUAGE}_{category}_skate2ng.bin"))?;
        for (id, value) in LanguageCategory::parse(&packed)?.packed_strings() {
            let text = hist.unpack(value, 16_384, false)?;
            if text.valid && text.terminated {
                strings.insert(id, text.units);
            }
        }
    }
    let _ = STRINGS.set(strings);
    let asset = assets.movies.len();
    assets.movies.push(MovieAsset {
        texture_owner: OWNER.into(), movie, geometry, bytes, moved_actions: &[],
    });
    assets.textures.extend(textures);
    Ok(Some(asset))
}
fn text(value: &str, fallback: &str) -> Vec<u16> {
    if value.starts_with("ID_") {
        return STRINGS
            .get()
            .and_then(|strings| strings.get(&string_hash(value.as_bytes())))
            .cloned()
            .unwrap_or_else(|| fallback.encode_utf16().collect());
    }
    value
        .strip_prefix('#')
        .unwrap_or(value)
        .encode_utf16()
        .collect()
}

fn child<'a>(root: &'a mut Clip, name: &str) -> Option<&'a mut Child> {
    root.children
        .values_mut()
        .find(|child| child.entry.name.as_deref() == Some(name))
}

fn set(clip: &mut Clip, name: &str, units: Vec<u16>) -> Result<()> {
    node(clip, &[name])?.text = Some(units);
    Ok(())
}

fn copy_control(beta: &mut Clip, live: &Clip, path: &[&str]) {
    if let Some(source) = find(live, path)
        && let Some(target) = beta.named(path).ok()
    {
        *target = source.clone();
    }
}

fn resize_profile_list(list: &mut Clip) {
    // Keep the original 426 + 90 column widths without compressing glyphs.
    for row in list.children.values_mut().filter(|child| {
        child
            .entry
            .name
            .as_deref()
            .is_some_and(|name| name.starts_with("ROW"))
    }) {
        if let Some(value) = child(&mut row.clip, "COL1") {
            value.entry.matrix.tx -= 598. - 426.;
        }
    }
    if let Some(selector) =
        child(list, "mcTestPicker").and_then(|picker| picker.clip.named(&["mLightSelector"]).ok())
    {
        if let Some(center) = child(selector, "mSelectorCenter") {
            center.entry.matrix.a -= 172. / 64.;
        }
        if let Some(right) = child(selector, "mSelectorRight") {
            right.entry.matrix.tx -= 172.;
        }
        if let Some(light) = child(selector, "mBacklight") {
            light.entry.matrix.a -= 172. / 64.;
        }
    }
}

fn diy_value(diy: Diy, index: usize) -> Vec<u16> {
    match index {
        0 => {
            let seconds = diy.values[0].max(0.) as u32;
            let value = if seconds < 60 {
                format!("{seconds} s")
            } else if seconds < 3600 {
                format!("{}:{:02}", seconds / 60, seconds % 60)
            } else {
                format!(
                    "{}:{:02}:{:02}",
                    seconds / 3600,
                    seconds / 60 % 60,
                    seconds % 60
                )
            };
            text(&value, "")
        }
        1 => diy.favorite.map_or_else(
            || text("-", ""),
            |kind| {
                text(
                    &format!("ID_OBJECT_{}", OBJECTS[kind]),
                    &OBJECTS[kind].replace('_', " "),
                )
            },
        ),
        2 => text(&diy.types_moved.to_string(), ""),
        _ => text(&format!("{:.0}", diy.values[index]), ""),
    }
}

fn set_cell(
    assets: &Assets,
    row: &mut Clip,
    column: &str,
    units: &[u16],
) -> Result<()> {
    let textbox = node(row, &[column, "mTextBox"])?;
    for name in ["textbox", "textGlow"] {
        if let Some(field) = child(textbox, name) {
            let clip = &mut field.clip;
            let Some(Character::Text(definition)) =
                clip.definition(assets).ok()
            else {
                return Err("D.I.Y. list cell is not a text field".into());
            };
            let advance =
                measure(assets, clip, units)?;
            if column == "COL1" {
                field.entry.matrix.tx = 2.;
                clip.properties.insert("text_alignment".into(), "1".into());
                clip.properties.insert("text_width".into(), "90".into());
            } else if advance > 420. {
                clip.properties.insert(
                    "text_height".into(),
                    (definition.height * 420. / advance).to_string(),
                );
            }
            clip.text = Some(units.to_vec());
        }
    }
    Ok(())
}

fn diy_rows(
    assets: &Assets,
    list: &mut Clip,
    selected: usize,
    diy: Option<Diy>,
) -> Result<()> {
    for row in 0..12 {
        let index = selected.saturating_sub(11) + row;
        let title = text(&format!("ID_RECORD_DMO_{:02}", index + 1), "D.I.Y. record");
        let value = diy.map_or_else(|| text("-", ""), |diy| diy_value(diy, index));
        let row = node(list, &[&format!("ROW{row}")])?;
        set_cell(assets, row, "COL0", &title)?;
        set_cell(assets, row, "COL1", &value)?;
    }
    Ok(())
}

fn award_caption(
    assets: &Assets,
    display: &mut Clip,
    member: &str,
    y: f32,
    scale: f32,
    title: Vec<u16>,
) -> Result<()> {
    let entry = child(display, member).ok_or("October award caption absent")?;
    entry.entry.matrix.tx = 202.;
    entry.entry.matrix.ty = y;
    entry.clip.visible = true;
    let field = node(&mut entry.clip, &["labelText"])?;
    if let Some(Character::Text(definition)) = field.definition(assets).ok() {
        let width = measure(assets, field, &title)?;
        let scale = if width > 0. {
            scale.min(525. / width)
        } else {
            scale
        };
        field.properties.insert(
            "text_height".into(),
            (definition.height * scale).to_string(),
        );
    }
    field.properties.insert("text_left".into(), "0".into());
    field.properties.insert("text_width".into(), "535".into());
    field.properties.insert("text_alignment".into(), "2".into());
    field.text = Some(title);
    Ok(())
}

fn awards(
    assets: &Assets,
    asset: usize,
    display: &mut Clip,
    page: usize,
    selected: usize,
    unlocked: u32,
) -> Result<()> {
    let texture_shape = assets.movies[asset].movie.characters.len() as u32 - 1;
    for slot in 0..5 {
        let index = 5 * page + slot;
        let Some(&award) = AWARDS.get(index) else {
            continue;
        };
        let earned = unlocked & (1 << index) != 0;
        if let Some(texture) = AWARD_TEXTURES.get().and_then(|textures| {
            textures
                .get(&(award, earned))
                .or_else(|| textures.get(&(award, false)))
        }) {
            let tile = child(display, &format!("mAward{slot}"))
                .ok_or("October award image position absent")?;
            tile.clip = Clip::static_frame(assets, asset, texture_shape, 0, 0)?;
            tile.clip
                .properties
                .insert("cac_texture".into(), texture.clone());
            let scale = if slot == selected { 1.10 } else { 1. };
            tile.entry.matrix.a = scale;
            tile.entry.matrix.d = scale;
            tile.entry.matrix.tx -= 48. * (scale - 1.);
            tile.entry.matrix.ty += 12. - 108. * (scale - 1.);
            if slot != selected {
                tile.entry.colour_scale = 0xdfffffff;
            }
        }
    }
    let index = 5 * page + selected;
    let full = String::from_utf16_lossy(&text(
        &format!("ID_AWARD_TITLE_{:02}", index + 1),
        &AWARDS[index].replace('_', " "),
    ));
    let title = full.split(['(', '[']).next().unwrap_or(&full).trim();
    award_caption(
        assets,
        display,
        "mAwardtext0",
        235.,
        1.45,
        text(title, ""),
    )?;
    award_caption(
        assets,
        display,
        "mAwardtext2",
        274.,
        1.,
        text(
            &format!(
                "{} of {} earned     Page {} of {}",
                unlocked.count_ones(),
                AWARDS.len(),
                page + 1,
                AWARDS.len().div_ceil(5)
            ),
            "",
        ),
    )
}

fn tabs(assets: &Assets, tabs: &mut Clip, selected: usize) -> Result<()> {
    let mut widths = [0.; 4];
    let mut labels = Vec::new();
    for (i, &(id, fallback)) in TABS.iter().enumerate() {
        let tab = node(tabs, &[&format!("mFilterTab{i}")])?;
        goto(
            assets,
            tab,
            if selected == i {
                "selected_sp"
            } else {
                "unselected_sp"
            },
            0,
        )?;
        let label = node(tab, &["labelText"])?;
        let units = text(id, fallback);
        widths[i] = measure(assets, label, &units)?.ceil();
        labels.push(units);
    }
    // SizeFilterTab from the October movie. The four labels share a 694 px track.
    let padding = ((694. - 4. * 16. - 3. * 5. - widths.iter().sum::<f32>()) / 8.)
        .floor()
        .max(0.);
    let mut x = 37.;
    for (i, (width, units)) in widths.into_iter().zip(labels).enumerate() {
        let tab = child(tabs, &format!("mFilterTab{i}")).ok_or("missing October tab placement")?;
        tab.entry.matrix.tx = x;
        let backer = width + 2. * padding;
        x += backer + 21.;
        let label = child(&mut tab.clip, "labelText").ok_or("missing October tab label")?;
        label.clip.text = Some(units);
        label.entry.matrix.tx = padding + 8.;
        child(&mut tab.clip, "backer_fill")
            .ok_or("missing October tab fill")?
            .entry
            .matrix
            .a = backer / 32.;
        child(&mut tab.clip, "backer_corner_right")
            .ok_or("missing October tab corner")?
            .entry
            .matrix
            .tx = backer + 16.;
    }
    Ok(())
}

pub(super) fn project(
    assets: &Assets,
    asset: usize,
    live: &Clip,
    view: &View,
    beta: Snapshot,
) -> Result<Clip> {
    let tab = view.tab as usize;
    let row = view.selected;
    let mut root = Clip::static_frame(assets, asset, 0, live.playback.timeline().frame().unwrap_or(0), 0)?;
    let profile = node(&mut root, &["mProfile"])?;
    goto(assets, profile, "sp", 29)?;
    goto(assets, node(profile, &["mContent"])?, "sp", 0)?;
    goto(
        assets,
        node(profile, &["mContent", "mDisplay_sp"])?,
        ["0", "1", "2", "3"][tab],
        0,
    )?;

    let title = node(profile, &["mTitle"])?;
    let heading = text("View skate.Profile", "");
    set(title, "txtTitle", heading.clone())?;
    set(title, "txtGlow", heading)?;
    tabs(assets, node(profile, &["mFilterTabs"])?, tab)?;

    let summary = node(profile, &["mc_gamer_stats"])?;
    // Use October's two-counter layout, as in the reference screen.
    goto(assets, summary, "online", 0)?;
    let summary = node(summary, &["mc_gamer_stats_online"])?;
    let mut cash = find(live, &["mProfile", "mc_gamer_stats", "mc_gamer_stats_online", "txt_total_cash"])
        .and_then(|field| field.text.clone());
    // The October movie calls GetTotalCash. Retail replaced that with the lifetime
    // earnings statistic, which can legitimately be zero despite a funded wallet.
    // Keep a recorded lifetime amount and show the October wallet value otherwise.
    let has_earnings = cash.as_ref().is_some_and(|value| {
        String::from_utf16_lossy(value)
            .bytes()
            .any(|byte| matches!(byte, b'1'..=b'9'))
    });
    if !has_earnings {
        let wallet = beta.cash.map(|value| {
            let digits = value.to_string();
            let mut currency = String::from("$");
            for (index, digit) in digits.chars().enumerate() {
                if index != 0 && (digits.len() - index).is_multiple_of(3) {
                    currency.push(',');
                }
                currency.push(digit);
            }
            currency.encode_utf16().collect()
        });
        if let Some(wallet) = wallet {
            set(summary, "txt_total_cash_title", text("Current Cash", ""))?;
            cash = Some(wallet);
        }
    }
    set(
        summary,
        "txt_total_cash",
        cash.unwrap_or_else(|| text("-", "")),
    )?;
    set(
        summary,
        "txt_visits_title",
        text("Freeskate Activities", ""),
    )?;
    set(summary, "txt_visits", text("-", ""))?;

    // Console account surfaces remain inactive in the PC profile.
    let online = node(profile, &["mFilter"])?;
    set(online, "txtFilter", text("ID_TAG_ONLINEMODE", "Online"))?;
    for (path, icon) in [
        (&["mPlastic", "lt_btn"][..], "L_Trigger"),
        (&["mPlastic", "rt_btn"][..], "R_Trigger"),
        (&["mFilter", "btnIcon"][..], "X"),
    ] {
        let button = node(profile, path)?;
        button.visible = true;
        button
            .properties
            .insert("_type".into(), "CustomButton".into());
        button.properties.insert("_test".into(), icon.into());
    }
    copy_control(&mut root, live, &["mProfile", "mButtonHelp"]);

    let display = node(&mut root, DISPLAY)?;
    if let Some(panel) = display.children.get_mut(&1)
        && panel.clip.character == 60
    {
        panel.clip.children.remove(&2); // The October placeholder caption.
        if assets.textures.contains_key(portrait::TEXTURE) {
            panel.clip = Clip::static_frame(assets, asset, 58, 0, 0)?; // Keep the authored portrait bounds.
            panel
                .clip
                .properties
                .insert("cac_texture".into(), portrait::TEXTURE.into());
        }
    }
    for index in 0..5 {
        node(display, &[&format!("mAwardtext{index}")])?.visible = false;
    }
    if tab <= 2 {
        if let Some(native) = find(live, DISPLAY) {
            copy_control(display, native, &["mList"]);
            if tab < 2 {
                copy_control(display, native, &["mScroller"]);
            }
        }
        let list = node(display, &["mList"])?;
        resize_profile_list(list);
        if tab == 2 && list.visible {
            diy_rows(
                assets,
                list,
                row,
                Some(beta.diy),
            )?;
        }
    } else {
        awards(assets, asset, display, row, view.award_column, beta.awards)?;
    }
    Ok(root)
}
