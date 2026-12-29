use skate2_core::hud_theme::layout::{Editor, KEYS, LABELS, Library, Workspace};

impl ui::MarkerUi {
    pub(in crate::marker_ui) fn draw_workspace(
        &mut self,
        size: (u32, u32),
        out: &mut Vec<Batch>,
    ) -> RenderResult<()> {
        let Some(workspace) = self.settings.state.workspace else {
            return Ok(());
        };
        out.clear();
        let mut c = canvas(&self.assets, size, out)?;
        c.rect(-1000., -500., 3280., 1720., [0.016, 0.025, 0.042, 0.54]);
        match workspace {
            Workspace::Presets(library) => draw_library(&mut c, library),
            Workspace::Edit(editor) => {
                let p = editor.position(hud_theme::current());
                let xspan = 640. * (size.0 as f32 / size.1.max(1) as f32 * 9. / 16.).max(1.);
                let yspan = 360. * (size.1 as f32 / size.0.max(1) as f32 * 16. / 9.).max(1.);
                let (cols, rows) = [(16,10), (100,100), (40,40), (20,20)][hud_theme::current().index(GridSnap)];
                for i in 1..cols {
                    let x = 640. + xspan * (2. * i as f32 / cols as f32 - 1.);
                    c.rect(
                        x,
                        360. - yspan,
                        1.,
                        2. * yspan,
                        [1., 1., 1., if 2*i == cols { 0.23 } else { 0.065 }],
                    );
                }
                for i in 1..rows {
                    let y = 360. + yspan * (2. * i as f32 / rows as f32 - 1.);
                    c.rect(
                        640. - xspan,
                        y,
                        2. * xspan,
                        1.,
                        [1., 1., 1., if 2*i == rows { 0.23 } else { 0.065 }],
                    );
                }
                // Muted landmarks use the same preview and transforms as the selected module.
                for key in [TrickPosition, RadarPosition, BarPosition] {
                    if KEYS[editor.index] != key {
                        self.theme_sample(size, out, key, Some(editor))?;
                    }
                }
                self.theme_sample(size, out, KEYS[editor.index], Some(editor))?;
                let mut c = canvas(&self.assets, size, out)?;
                let y = if p.y >= 500 { 22. } else { 586. };
                c.rect(231., y, 818., 112., [0.018, 0.031, 0.043, 0.96]);
                c.rect(231., y, 4., 112., accent());
                c.text(
                    &format!("HUD EDITOR    {:02} / 12", editor.index + 1),
                    254.,
                    y + 15.,
                    12.,
                    165.,
                    accent(),
                );
                c.text(LABELS[editor.index], 438., y + 12., 20., 258., WHITE);
                let status = if editor.error {
                    "Save failed".into()
                } else if editor.draft.0[editor.index].is_none() {
                    "Auto placement   /   100%".into()
                } else {
                    format!(
                        "X {:.1}%    Y {:.1}%    /    {}%",
                        f32::from(p.x) / 10.,
                        f32::from(p.y) / 10.,
                        p.scale
                    )
                };
                c.text(&status, 754., y + 15., 14., 275., accent());
                c.rect(254., y + 45., 775., 1., [1., 1., 1., 0.19]);
                c.text("LB / RB   Module         LS   Move         D-pad   Nudge         LT / RT   Resize",254.,y+55.,13.,770.,WHITE);
                for (i, (button, label)) in [
                    ("A", "Save layout"),
                    ("B", "Cancel"),
                    ("X", "Reset module"),
                    ("Y", "Reset all"),
                ]
                .iter()
                .enumerate()
                {
                    let x = 254. + i as f32 * 198.;
                    c.prompt(button, x, y + 83., accent());
                    c.text(label, x + 28., y + 83., 13., 150., WHITE);
                }
            }
        }
        Ok(())
    }
}
fn draw_library(c: &mut Canvas<'_>, lib: Library) {
    c.rect(340., 56., 600., 608., [0.018, 0.031, 0.043, 0.95]);
    c.rect(340., 56., 600., 4., accent());
    c.text("STUDIO   /   HUD LAYOUT", 366., 83., 13., 400., accent());
    c.text("Saved Presets", 366., 110., 28., 520., WHITE);
    for (i, bytes) in lib.slots.iter().enumerate() {
        let active = i == lib.selected;
        let y = 159. + 47. * i as f32;
        let ink = if active { DARK } else { WHITE };
        let name = Library::name(bytes);
        c.rect(
            360.,
            y,
            560.,
            43.,
            if active {
                accent()
            } else {
                [0.14, 0.18, 0.22, 0.6]
            },
        );
        c.text(&format!("{:02}", i + 1), 376., y + 14., 14., 40., ink);
        if active && lib.naming {
            for (j, b) in lib.draft.iter().enumerate() {
                let x = 435. + j as f32 * 27.;
                if j == lib.cursor {
                    c.rect(x - 5., y + 5., 23., 33., DARK);
                }
                c.text(
                    &char::from(*b).to_string(),
                    x,
                    y + 13.,
                    16.,
                    16.,
                    if j == lib.cursor { WHITE } else { DARK },
                );
            }
        } else {
            c.text(
                if name.is_empty() { "Empty" } else { name },
                430.,
                y + 13.,
                16.,
                436.,
                if active || !name.is_empty() { ink } else { DIM },
            );
        }
    }
    let note = if !lib.note.is_empty() {
        lib.note
    } else if lib.naming {
        "Up / Down   Letter      Left / Right   Cursor"
    } else {
        "Saves styles, positions, visibility and scale."
    };
    c.text(note, 367., 551., 14., 536., DIM);
    let hints = if lib.naming {
        [("A", "Save"), ("X", "Clear"), ("B", "Cancel"), ("", "")]
    } else {
        [
            ("A", "Load"),
            ("X", "Save as"),
            ("Y", "Export"),
            ("B", "Back"),
        ]
    };
    for (i, (button, label)) in hints.iter().enumerate() {
        if button.is_empty() {
            continue;
        }
        let x = 368. + i as f32 * 139.;
        c.prompt(button, x, 606., accent());
        c.text(label, x + 28., 606., 14., 100., WHITE);
    }
}
