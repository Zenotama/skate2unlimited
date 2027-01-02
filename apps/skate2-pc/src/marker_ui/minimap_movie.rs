//! Original hudminimap.apt and MiniMap::Show826bcc50.
use super::{assets::Assets, clips::Clip};
use crate::gpu_renderer::RenderResult;

pub(super) struct MiniMapMovie {
    pub root: Clip,
    visible: bool,
    elapsed: f32,
    no_skate: bool,
    pub sounds: Vec<&'static str>,
}
impl MiniMapMovie {
    pub fn new(assets: &Assets) -> RenderResult<Self> {
        Ok(Self {root:Clip::new(assets,26,0)?,visible:false,elapsed:0.,no_skate:false,sounds:Vec::new()})
    }
    pub fn show(&mut self, assets: &Assets, visible: bool) -> RenderResult<()> {
        if self.visible != visible {
            self.visible=visible;
            self.elapsed=0.;
            self.root.goto(assets,if visible {"hudintro"} else {"hudoutro"})?;
        }
        Ok(())
    }
    pub fn no_skate_zone(&mut self, assets:&Assets, enabled:bool)->RenderResult<()> {
        if self.no_skate != enabled {
            self.no_skate=enabled;
            self.root.named(&["mMiniMap"])?.goto(assets,if enabled {"mongocorp"} else {"normal"})?;
        }
        Ok(())
    }
    pub fn tick(&mut self, assets:&Assets)->RenderResult<()> {
        self.elapsed+=0.016;
        self.root.tick(assets)?;
        self.root.take_calls(&mut self.sounds);
        Ok(())
    }
}
pub(super) fn action(clip:&mut Clip,offset:usize)->RenderResult<()> {
    match offset {
        0x2de8=>{clip.visible=false;clip.playback.stop();},
        0x2e18=>{}, // Verified class/method definitions, represented above.
        0x3018=>{clip.visible=true;clip.calls.push("PlayMiniMapTrans");},
        0x3048=>clip.calls.push("PlayMiniMapTrans"),
        0x3068=>{clip.visible=false;clip.playback.stop();},
        _=>return Err(format!("untranslated minimap action {offset:#x}").into()),
    }
    Ok(())
}

impl super::MarkerUi {
    pub(super) fn draw_minimap(&mut self,size:(u32,u32),matrix:skate2_formats::apt::Matrix,
        batches:&mut Vec<crate::gpu_renderer::marker_ui::Batch>)->RenderResult<()> {
        use super::{flatten_projected,Colour,quad,concatenate};
        use crate::gpu_renderer::marker_ui::Batch;
        if !self.minimap.root.visible {
            return Ok(());
        }
        use skate2_core::hud_theme::{self,Setting};
        let style = hud_theme::current();
        if style.menus() {
            match style.index(Setting::MinimapStyle) {
                s @ (0 | 3 | 4) if s != 0 || self.studio_radar => {
                    let start = batches.len();
                    super::studio_screens::radar(&self.assets,size,batches,&self.minimap_frame,
                        if self.district_sheet.is_some(){&[]}else{&self.minimap_icons}, self.district_sheet,self.minimap_heading,self.studio_radar,
                        self.hud.active() && self.hud.visible() && style.studio_sidekick(),(self.minimap.visible,self.minimap.elapsed))?;
                    super::hud_themes::edge(&mut batches[start..], size, 1.);
                    return Ok(());
                }
                1 => return super::studio_screens::compass(&self.assets,size,batches,&self.minimap_frame,
                    if self.district_sheet.is_some(){&[]}else{&self.minimap_icons},self.studio_bearing,self.hud.active() && !style.studio_sidekick()),
                _ => {}
            }
        }
        let start=batches.len();
        // Flatten to original stage coordinates, then apply the screen's
        // FocusRight82608748 to ALL vertices, including native custom icons.
        flatten_projected(&self.assets, &self.minimap.root, matrix, Colour::default(),
            (1280,720),batches,true,None)?;
        let component=self.minimap.root.children.values().find(|child|
            child.clip.properties.get("_type").map(String::as_str)==Some("MiniMapComponent"))
            .ok_or("minimap custom component absent")?;
        if component.clip.visible {
            let transform=concatenate(matrix,component.entry.matrix);
            let fixed = style.index(Setting::MapMotion) == 1;
            let heading = if fixed { 0. } else { self.minimap_heading };
            if fixed {
                // Rotate only the little centre glyph on the original 1280x720 stage.
                let (sin,cos) = self.minimap_heading.sin_cos();
                for b in &mut batches[start..] {
                    let offset = |v:&[f32;10]| [(1.+v[0])*640.-transform.tx, (1.-v[1])*360.-transform.ty];
                    if b.vertices.iter().all(|v| {let [x,y]=offset(v); x.hypot(y)<21.}) {
                        for v in &mut b.vertices {
                            let [x,y]=offset(v);
                            v[0]=(transform.tx+x*cos-y*sin)/640.-1.;
                            v[1]=1.-(transform.ty+x*sin+y*cos)/360.;
                        }
                    }
                }
            }
            let linked = skate2_core::skate3::district_active() || self.district_sheet.is_some();
            let local = if linked { &[][..] } else { &self.minimap_icons[..] };
            let bank = super::studio_pins::radar_bank(style);
            for icon in local.iter().chain(&self.minimap_frame.dynamic_icons) {
                let Some((offset, alpha)) =
                    skate2_core::ui::minimap::placement(icon, self.minimap_frame.position, heading)
                else {
                    continue;
                };
                let (sin, cos) = skate2_core::ui::minimap::sin_cos(icon.rotation);
                let icon_matrix = skate2_formats::apt::Matrix {
                    a: cos,
                    b: -sin,
                    c: sin,
                    d: cos,
                    tx: offset[0],
                    ty: offset[1],
                };
                if let Some(bank) = bank
                    && super::studio_pins::imported_radar_pin(
                        bank,
                        &self.assets,
                        batches,
                        (1280, 720),
                        icon,
                        concatenate(transform, icon_matrix),
                        alpha,
                    )
                {
                    continue;
                }
                // An unregistered texture draws the native's "missingtexture" (0x8262ea90),
                // which none of the loaded arenas holds.
                let Ok(texture) = self.assets.texture(&icon.texture) else {
                    continue;
                };
                let half=16.*icon.scale; // kFEMapEventIconSize32, AddIcon scale1
                batches.push(Batch {texture:Some(texture.name.clone()),wrapped:false,
                    vertices:quad(concatenate(transform,icon_matrix),[-half,-half,half,half],
                        [0.,0.,1.,1.],[1.,1.,1.,alpha],(1280,720),true)});
            }
            super::online_names::radar(batches,(1280,720),transform,[0.;2],&self.minimap_frame,heading,1.,69.);
        }
        super::project_focus_right(size,&mut batches[start..]);
        super::hud_themes::edge(&mut batches[start..], size, 1.);
        Ok(())
    }
}
