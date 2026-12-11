//! October's trick callout uses its archived fraction row under the contest HUD.
use super::{assets::Assets, clips::Clip};
use crate::gpu_renderer::RenderResult;
use skate2_core::beta_trick_callouts::View;

pub(super) fn panel(assets: &Assets, asset: usize, view: View) -> RenderResult<Clip> {
    let mut root = Clip::static_frame(assets, asset, 0, 70, 0)?;
    for row in root.children.values_mut() {
        if matches!(row.entry.name.as_deref(), Some("mcResult1" | "mcResult2" | "mcResult3")) {
            row.clip.visible = false;
        }
    }
    for title in ["labelText", "labelTextGlow"] {
        root.named(&["mBackground", "mcTextTitle", "title100", title])?.text =
            Some("TRICK CALLOUT".encode_utf16().collect());
    }
    let row = root.children.values_mut().find(|row| row.entry.name.as_deref() == Some("mcResult0"))
        .ok_or("October callout row missing")?;
    row.entry.matrix.tx += 380.0;
    row.entry.matrix.ty += 35.0;
    let symbol = row.clip.character;
    let frame = row.clip.definition(assets)?.movie()
        .and_then(|movie| movie.label_frame("fraction"))
        .ok_or("October callout fraction frame missing")?;
    row.clip = Clip::static_frame(assets, asset, symbol, frame, 0)?;
    for part in ["mcCheckbox", "mcCrown"] {
        if let Ok(clip) = row.clip.named(&[part]) {
            clip.visible = false;
        }
    }
    row.clip.named(&["mcObjective", "labelText", "textBox"])?.text = Some(view.label.encode_utf16().collect());
    let counter = row.clip.named(&["mcFraction", "labelText"])?;
    counter.text = Some(if view.won == Some(true) { "1/1" } else { "0/1" }.encode_utf16().collect());
    if let Some(won) = view.won {
        let colour = if won { 0xff82_be19_u32 } else { 0xff97_230b_u32 };
        counter.properties.insert("text_colour".into(), colour.to_string());
    }
    Ok(root)
}
