//! Keep a single world projection for the imagery, player and all marker types.
//! The layout owns the viewport and the index outside it.
use super::*;
use crate::marker_ui::{map_movie::MapMovie, studio::menus};
use skate2_core::ui::region::Atlas;

#[derive(Clone, Copy)]
pub(in crate::marker_ui::studio) struct MapPanel {
    pub bounds: [f32; 4],
    list: [f32; 3],
    style: usize,
}
impl MapPanel {
    pub fn current() -> Option<Self> {
        let style = hud_theme::current().studio_layout();
        let (list, bounds) = match style {
            RAIL => ([45., 102., 406.], [476., 88., 1230., 625.]),
            STACK => ([74., 151., 460.], [577., 101., 1198., 613.]),
            DISTRICT => ([778., 141., 452.], [51., 94., 740., 618.]),
            CHROME => ([734., 116., 482.], [68., 102., 682., 609.]),
            MAGAZINE => ([64., 111., 438.], [543., 102., 1206., 612.]),
            _ => return None,
        };
        Some(Self {
            bounds,
            list,
            style,
        })
    }
    pub fn center(self) -> f32 {
        (self.bounds[0] + self.bounds[2]) * 0.5
    }
    pub fn detail(self) -> f32 {
        self.list[0] + (self.list[2] - 312.) * 0.5
    }
    pub fn rim(self, c: &mut Canvas<'_>) {
        let [l, t, r, b] = self.bounds;
        let (w, h) = (r - l, b - t);
        match self.style {
            CHROME => {
                gloss(c, l - 18., t - 17., w + 36., h + 35., 20., METAL);
                c.rect(l - 5., t - 5., w + 10., h + 10., NAVY);
                for j in 0..7 {
                    c.rect(l + 13. + 10. * j as f32, b + 7., 6., 4., CYAN);
                }
            }
            DISTRICT => {
                slash(c, l - 14., t - 7., w + 18., h + 18., 10., RED);
                c.rect(l - 5., t - 5., w + 10., h + 10., BLACK);
                for j in 0..18 {
                    slash(c, l + 12. + j as f32 * 11., b + 7., 5., 9., 4., GOLD);
                }
            }
            STACK => {
                slash(c, l - 13., t - 8., w + 24., h + 24., 9., PINK);
                c.rect(l - 10., t - 12., w + 20., h + 23., PAPER);
                for i in 0..38 {
                    c.rect(l - 11., t + h * i as f32 / 38., 5., 7., BLACK);
                }
                serial(c, r - 140., b + 2., 126., 7.);
            }
            MAGAZINE => {
                slash(c, l - 17., t - 8., w + 29., h + 31., 7., BLACK);
                c.rect(l - 11., t - 12., w + 23., h + 27., PAPER);
                artwork::tear(c, l - 11., t - 12., w + 23., -6., PAPER, 17);
                artwork::tear(c, l - 11., b + 15., w + 23., 7., PAPER, 18);
                slash(c, l + 33., t - 18., 95., 14., -6., PINK);
                slash(c, r - 173., b + 4., 101., 18., -9., YELLOW);
            }
            _ => {
                c.rect(l - 6., t - 6., w + 12., h + 12., BLACK);
                c.rect(l - 6., t - 6., 4., h + 12., accent());
                for i in 0..28 {
                    c.rect(r - 179. + 6. * i as f32, b + 1., 3., 4., accent());
                }
            }
        }
    }

    fn tabs(self, c: &mut Canvas<'_>, atlas: &Atlas) {
        let [x, _, w] = self.list;
        let games = [1, 2, 3].into_iter().filter(|&id| atlas.available(id));
        let step = (w - 89.) / games.clone().count().max(1) as f32;
        c.rect(x, 28., w, 43., BLACK);
        c.prompt("LB", x + 7., 44., WHITE);
        c.prompt("RB", x + w - 37., 44., WHITE);
        c.hit(x, 30., 44., 39., usize::MAX, 256);
        c.hit(x + w - 44., 30., 44., 39., usize::MAX, 512);
        for (i, game) in games.enumerate() {
            let l = x + 44. + step * i as f32;
            let on = game == atlas.tab;
            if !on {
                c.hit(
                    l,
                    30.,
                    step,
                    39.,
                    usize::MAX,
                    if (game + 3 - atlas.tab) % 3 == 1 {
                        512
                    } else {
                        256
                    },
                );
            }
            match self.style {
                CHROME => gloss(
                    c,
                    l,
                    30.,
                    step - 3.,
                    38.,
                    18.,
                    if on { artwork::LENS } else { artwork::GLASS },
                ),
                STACK => {
                    c.rect(
                        l,
                        if on { 21. } else { 33. },
                        step - 3.,
                        if on { 46. } else { 35. },
                        if on { PINK } else { PAPER },
                    );
                }
                MAGAZINE => slash(
                    c,
                    l,
                    31.,
                    step - 3.,
                    35.,
                    -4.,
                    if on { YELLOW } else { BLACK },
                ),
                DISTRICT => slash(c, l, 30., step - 4., 37., 6., if on { GOLD } else { RED }),
                _ => {
                    if on {
                        c.rect(l, 30., step - 4., 39., accent());
                    }
                }
            }
            let text = format!("Skate {game}");
            c.text(
                &text,
                l + (step - c.measure(&text, 12.)) * 0.5,
                43.,
                12.,
                step - 6.,
                if on || self.style == STACK {
                    BLACK
                } else {
                    WHITE
                },
            );
        }
    }
    pub fn navigation(
        self,
        c: &mut Canvas<'_>,
        atlas: Option<&Atlas>,
        buttons: &[(&str, &str)],
        map: &MapMovie,
        full: bool,
    ) {
        if let Some(atlas) = atlas {
            self.tabs(c, atlas);
        }
        let width = (buttons.len() as f32 * 185. + 45.).clamp(335., 1170.);
        let left = match self.style {
            RAIL => 45.,
            STACK => 74.,
            DISTRICT => 1230. - width,
            CHROME => 640. - width * 0.5,
            _ => 64.,
        };
        strip(c, left, 648., width, buttons);
        if map.previous_info.is_some() || map.previous_hom.is_some() {
            return;
        }
        let rows = &map.previous_rows;
        let region = atlas.map_or(0, |a| a.tab);
        let key = format!("MAP/{region}/{full}");
        let mut panel = self.list;
        if atlas.is_none() {
            panel[1] -= 26.;
        }
        let index = Index::new(
            &key,
            &map.title,
            rows.len(),
            map.previous_selected.unwrap_or(0),
            panel,
        );
        let first = c.out.len();
        c.out.push(Batch {
            texture: None,
            wrapped: false,
            vertices: Vec::new(),
        });
        index.heading(c, "CHALLENGE MAP", &map.title);
        index.browse(c, |c, i, cell| cell.title(c, &rows[i].0, !rows[i].1));
        menus::enter(c.assets, &key, &map.title, &mut c.out[first..]);
    }
}
