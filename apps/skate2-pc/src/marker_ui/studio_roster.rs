//! Lobby-only layouts. Never change the ranking or turn movie.
use super::*;
use crate::marker_ui::studio::text_layout;
use skate2_core::challenge::leaderboard_hud::LobbyMember;

fn status(p: &LobbyMember) -> &'static str {
    if p.watching {
        "TV"
    } else if p.host {
        "HOST"
    } else {
        p.client
    }
}

fn name(
    c: &mut Canvas<'_>,
    player: &LobbyMember,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    ink: Color,
) {
    let label = text_layout::shorten(&player.name, width, |s| c.measure(s, height));
    classic::label(c, &label, [x, y, height, width], ink);
}

pub(super) fn draw(c: &mut Canvas<'_>, style: usize, title: &str, people: &[LobbyMember]) {
    if people.is_empty() || style == 6 {
        return;
    }
    let watchers = people.iter().filter(|p| p.watching).count();
    let count = people.len() - watchers;
    let heading = if watchers == 0 {
        title.to_owned()
    } else {
        format!("{title}   {count} + {watchers} TV")
    };
    let players = people.iter().filter(|p| !p.watching);
    match style {
        1 => {
            // The original freeskate card grows up from the last
            // player. Use a second column for Unlimited's extra slots.
            let top = 638. - count.min(8) as f32 * 25.;
            classic::face(c, "studio-newcourierblotstroke");
            let width = c.measure(&heading, 18.).min(320.);
            classic::label(c, &heading, [1180. - width, top - 27., 18., width], WHITE);
            classic::face(c, "studio-tradebldstroke");
            for (i, p) in players.take(16).enumerate() {
                let x = 1140. - (i / 8) as f32 * 243.;
                let y = top + (i % 8) as f32 * 25.;
                let color = if p.local { [1., 0.96, 0.73, 1.] } else { WHITE };
                let width = c.measure(&p.name, 16.).min(141.);
                name(c, p, x - width - 6., y + 4., width, 16., color);
                if !movies::attempt(c, |c| movies::player_tile(c, p.slot, x, y)) {
                    c.rect(x, y, 26., 24., [0.61, 0.04, 0.04, 1.]);
                }
                let number = (usize::from(p.slot) + 1).to_string();
                let w = c.measure(&number, 15.).min(23.);
                classic::label(c, &number, [x + 13. - w / 2., y + 4., 15., w], WHITE);
                let tag = if p.host { format!("> {}", p.client) } else { p.client.into() };
                classic::label(c, &tag, [x + 32., y + 7., 10., 46.], WHITE);
            }
        }
        3 | 7 => {
            // The separate Skate 3 Rust client uses a 310-wide card at
            // 1080p, local first. Reserve its ping column for client tags.
            let w = 310. * 2. / 3.;
            let x = 1264. - w;
            // CE's mounted card ends at eight. Keep all sixteen skaters
            // and four viewers in its expanded PC fallback. The separate
            // Rust style retains its ten-row summary.
            let n = people.len().min(if style == 3 { 20 } else { 10 });
            let h = 27. + 22. * n as f32;
            let y = 704. - h;
            c.rect(x, y, w, h, [0.035, 0.065, 0.10, 0.88]);
            let caption = if people.len() > n {
                format!("{}   +{}", heading.to_uppercase(), people.len() - n)
            } else {
                heading.to_uppercase()
            };
            classic::label(
                c,
                &caption,
                [x + 6., y + 6., 9., w - 12.],
                [0.55, 0.81, 1., 1.],
            );
            let ordered = people
                .iter()
                .filter(|p| p.local)
                .chain(people.iter().filter(|p| !p.local));
            for (i, p) in ordered.take(n).enumerate() {
                let top = y + 20. + 22. * i as f32;
                c.rect(x + 5.33, top, w - 10.66, 20., [0.16, 0.24, 0.34, 0.72]);
                name(c, p, x + 10., top + 5., w - 69., 10., WHITE);
                let tag = if p.host {
                    format!("H  {}", p.client)
                } else {
                    status(p).into()
                };
                let len = c.measure(&tag, 9.).min(46.);
                c.text(
                    &tag,
                    x + w - 11. - len,
                    top + 5.5,
                    9.,
                    46.,
                    [0.69, 0.79, 0.88, 1.],
                );
            }
        }
        4 => {
            let w = hud_theme::current().window(320., 272., 320., 380.);
            let x = 1240. - w;
            let pitch = (600. / people.len() as f32).min(34.);
            let y = 640. - people.len() as f32 * pitch;
            c.rect(x, y, w, 38., paper());
            c.text(&heading, x + 14., y + 11., 16., w - 28., accent());
            for (i, p) in people.iter().enumerate() {
                let top = y + 40. + i as f32 * pitch;
                let ink = if p.local { DARK } else { WHITE };
                c.rect(
                    x,
                    top,
                    w,
                    pitch - 2.,
                    if p.local { accent() } else { paper() },
                );
                let baseline = top + (pitch - 16.) * 0.5;
                name(c, p, x + 14., baseline, w - 130., 14., ink);
                let tag = if p.host {
                    format!("HOST  {}", p.client)
                } else {
                    status(p).into()
                };
                c.text(
                    &tag,
                    x + w - 12. - c.measure(&tag, 13.).min(96.),
                    baseline + 1.,
                    13.,
                    96.,
                    ink,
                );
            }
        }
        _ => {
            let slots = count.min(16);
            let cols = if slots > 8 { 2 } else { 1 };
            let lines = slots.div_ceil(cols);
            let w = 162. * cols as f32;
            let x = 1240. - w;
            let y = 680. - 22. * lines as f32 - 26.;
            c.rect(x, y, w, 680. - y, paper());
            c.rect(x, y, w, 2., accent());
            c.text(&heading, x + 8., y + 9., 10., w - 44., WHITE);
            c.text(&count.to_string(), x + w - 24., y + 9., 10., 20., accent());
            for (i, p) in players.take(slots).enumerate() {
                let left = x + 162. * (i / lines) as f32;
                let top = y + 25. + 22. * (i % lines) as f32;
                if p.local {
                    c.rect(left + 3., top, 2., 18., accent());
                }
                name(
                    c,
                    p,
                    left + 9.,
                    top + 4.,
                    104.,
                    10.,
                    if p.local { accent() } else { WHITE },
                );
                c.text(status(p), left + 116., top + 5., 9., 43., DIM);
            }
        }
    }
}

pub(super) fn preview(a: &Assets, size: (u32, u32), out: &mut Vec<Batch>) -> RenderResult<()> {
    use skate2_core::challenge::{
        leaderboard_hud::LeaderboardHud, system::MissionTitle, turn_hud::TurnHudView,
    };
    let style = hud_theme::current().lobby_style();
    let mut members = ["Harbor", "Switch", "Luna", "North", "Banks", "Devon"].map(|s| LobbyMember {
        name: s.to_owned(),
        slot: 0,
        variant: "All of New San Van",
        client: match s {
            "Luna" => "S3CE",
            "North" => "S2R",
            _ => "S2U",
        },
        local: s == "Switch",
        host: s == "Harbor",
        watching: false,
    });
    for (index, member) in members.iter_mut().enumerate() {
        member.slot = index as u8;
    }
    if !matches!(style, 2 | 3) {
        draw(&mut canvas(a, size, out)?, style, "Freeskate", &members);
        return Ok(());
    }
    let mut data = LeaderboardHud::default();
    data.menu_type = 11;
    data.set_contest_variant_name_string("#Unknown");
    data.set_num_players(members.len() as i32);
    for (index, (row, p)) in data.players.iter_mut().zip(&members).enumerate() {
        row.rank = index as i32 + 1;
        row.highlighted = p.local;
        row.int_var = 1;
    }
    data.refresh_player_names(|i| {
        members
            .get(i as usize)
            .map_or_else(String::new, |p| p.name.clone())
    });
    let view = TurnHudView::Leaderboard {
        data,
        stance_regular: true,
        online: true,
        skate3_letters: false,
    };
    let mut movie = ui::hud_leaderboard_movie::LeaderboardMovie::new(a)?;
    for state in [3, 4, 1, 3] {
        movie.set_state(a, state, &view, &MissionTitle::FreeskateLobby)?;
    }
    for _ in 0..40 {
        movie.tick(a)?;
    }
    if style == 3 {
        movie.members = members.into();
        let mut c = canvas(a, size, out)?;
        if !movies::attempt(&mut c, |c| movies::board(c, &movie)) {
            draw(&mut c, style, "Freeskate", &movie.members);
        }
        return Ok(());
    }
    ui::flatten(
        a,
        &movie.root,
        ui::IDENTITY,
        ui::Colour::default(),
        size,
        out,
    )
}
