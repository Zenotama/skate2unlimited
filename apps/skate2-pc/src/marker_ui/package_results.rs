//! Online results. Bind the native half/full leaderboard and endchallenge
//! controls to the same ordered rows as the Skate 2 online results movie.
use super::*;
use skate2_core::{EndOptionsView, challenge::results::OnlineResults};

struct Standing {
    rank: String,
    name: String,
    score: String,
    letters: i32,
}

pub(in crate::marker_ui::studio::menus) fn penalties(score: i32) -> &'static str {
    ["-", "S", "S.K", "S.K.A", "S.K.A.T", "S.K.A.T.E."][score.clamp(0, 5) as usize]
}

fn standings(a: &Assets, v: &EndOptionsView, net: &OnlineResults) -> Vec<Standing> {
    use results_list::layout;
    let b = &v.leaderboard;
    let mut players: Vec<_> = b
        .players
        .iter()
        .take(b.num_players.max(0) as usize)
        .enumerate()
        .collect();
    players.sort_by_key(|(_, p)| p.position);
    players
        .into_iter()
        .map(|(i, p)| {
            let time = || {
                if p.time < 0. {
                    return localized(a, "ID_RACE_DNF");
                }
                let (h, m, s, f) = ui::hud_leaderboard_movie::split_time(p.time);
                loc::format_time(a, h, m, s, f, true, 0)
            };
            let score = if net.skate {
                penalties(p.score).to_owned()
            } else if net.column_header.is_empty() {
                String::new()
            } else {
                match b.results_type {
                    layout::DEATH_RACE => time(),
                    layout::PLACE_NAME_STRING => localized(a, &p.status),
                    layout::PLACE_NAME_SCORE_TIME => {
                        format!("{}   {}", loc::format_int(a, p.score), time())
                    }
                    layout::BEST_TRICK_FLOAT | layout::BEST_TRICK_NON_ELIM_FLOAT => {
                        results_list::number_to_distance(a, p.float_score)
                            .unwrap_or_else(|_| format!("{:.2}", p.float_score))
                    }
                    _ => loc::format_int(a, p.score),
                }
            };
            let mut name = localized(a, &p.name);
            if i as i32 == net.players_choice {
                name.push_str("  *");
            }
            Standing {
                rank: p.position.to_string(),
                name,
                score,
                letters: p.score.clamp(0, 5),
            }
        })
        .collect()
}

struct Board {
    rows: Vec<Standing>,
    selected: usize,
    title: String,
    mode: String,
    column: String,
    countdown: String,
}

pub(in crate::marker_ui::studio::menus) fn draw(
    c: &mut Canvas<'_>,
    v: &EndOptionsView,
    net: &OnlineResults,
    buttons: &[(&str, &str)],
) -> Option<()> {
    let game = hud_theme::current().menu_game();
    if !matches!(game, 1 | 3) || net.free_skate {
        return None;
    }
    let rows = standings(c.assets, v, net);
    if rows.is_empty() {
        return None;
    }
    let selected = net.selected.min(rows.len() - 1);
    let start = selected.saturating_sub(4).min(rows.len().saturating_sub(8));
    let board = Board {
        selected: selected - start,
        rows: rows.into_iter().skip(start).take(8).collect(),
        title: localized(c.assets, &net.title),
        mode: localized(c.assets, &net.type_name),
        column: if net.skate {
            "S.K.A.T.E.".into()
        } else {
            localized(c.assets, &net.column_header)
        },
        countdown: if net.round {
            format!("Next round in {}", net.round_timer.max(0))
        } else {
            format!("Returning to lobby in {}", net.timer.max(0))
        },
    };
    if game == 1 {
        paper(c, &board, net, buttons)
    } else {
        panel(c, &board, net, buttons)
    }
}

fn paper(
    c: &mut Canvas<'_>,
    b: &Board,
    net: &OnlineResults,
    buttons: &[(&str, &str)],
) -> Option<()> {
    let half = b.rows.len() <= 4;
    let root = stage(c.assets, "s1-board")?.anim(if half {
        "introHalfsize"
    } else {
        "introFullsize"
    })?;
    for depth in [1, 3] {
        root.at(depth)?.art(c);
    }
    let header = root
        .at(56)?
        .anim(if net.ranked { "ranked" } else { "unranked" })?;
    header.at(1)?.art(c);
    classic::face(c, "studio-newcourierblot");
    header.path(&[4, 1])?.label(c, &b.mode, 440., None)?;
    if net.ranked {
        header.path(&[6, 1])?.label(c, "RANKED", 155., None)?;
    }
    classic::face(c, "studio-tradebld");
    header.path(&[2, 1])?.label(c, &b.title, 442., None)?;
    let foot = root.at(50)?.anim("on")?;
    foot.at(4)?.art(c);
    // Script-spawned line items are registered on the holder timeline,
    // in reverse depth order. Wait for the backing sheet to arrive.
    if root.time < 0.45 {
        return Some(());
    }
    let first = specialized::begin(c);
    // Depth 6 is the solid cyan clip rectangle, not a visible fill.
    // The stripes sit on dark film. Only the selected slip is light paper.
    for d in (8..=if half { 12 } else { 16 }).step_by(2) {
        root.at(d)?.art(c);
    }
    let mut holder = root.at(if half { 20 } else { 32 })?;
    holder.time -= 0.45;
    let table = holder.anim("intro")?;
    let depth = if half { 11 } else { 17 };
    for i in 0..=b.rows.len() {
        let Some(row) = table.at(depth - 2 * i as i32) else {
            continue;
        };
        let (x, y) = (row.matrix.tx, row.matrix.ty);
        if i == 0 {
            c.text("SKATER", x - 230., y - 8., 15., 260., WHITE);
            c.text(&b.column.to_uppercase(), x + 89., y - 8., 15., 190., WHITE);
            continue;
        }
        let data = &b.rows[i - 1];
        let active = b.selected == i - 1;
        let ink = if active {
            // Exported list item, attached at runtime by the original list.
            let mut mark = Node {
                id: 20,
                frame: 0,
                ..row
            }
            .anim("selected")?
            .at(1)?;
            if !half {
                mark.matrix.d *= 0.85;
                mark.matrix.ty += 2.;
            }
            mark.art(c);
            [0.12, 0.16, 0.04, 1.]
        } else {
            WHITE
        };
        let cap = if half { 19. } else { 17. };
        c.text(&data.rank, x - 270., y - cap / 2., cap, 35., ink);
        c.text(&data.name, x - 230., y - cap / 2., cap, 306., ink);
        c.text(&data.score, x + 89., y - cap / 2., cap, 202., ink);
    }
    for vertex in c.out[first..].iter_mut().flat_map(|b| &mut b.vertices) {
        vertex[9] *= (holder.time * 5.).min(1.);
    }
    let at = foot.matrix;
    classic::face(c, "studio-newcourierblot");
    c.text(
        &b.countdown,
        at.tx + 82.,
        at.ty + 24.,
        17.,
        490.,
        [0.08, 0.08, 0.08, 1.],
    );
    classic::face(c, "studio-tradebld");
    prompts(c, at.tx + 74., at.ty + 132., 484., buttons);
    Some(())
}

// The control exports a resizable 24x40 border. Keep the corner caps at
// authored size and stretch only the horizontal and vertical strips.
fn frame(c: &mut Canvas<'_>, table: Node<'_>, x: f32, y: f32, w: f32, h: f32) -> Option<()> {
    let border = table.path(&[1, 1])?;
    for depth in [1, 3, 5, 7, 9, 11, 13, 15] {
        let mut part = border.at(depth)?;
        let m = &mut part.matrix;
        m.tx = x + match depth {
            1 | 7 | 11 => 0.,
            3 | 13 => w / 2.,
            _ => w,
        };
        m.ty = y + match depth {
            1 | 3 | 5 => 0.,
            7 | 9 => h / 2.,
            _ => h,
        };
        match depth {
            3 | 13 => m.a *= (w - 8.) / 16.,
            7 | 9 => m.d *= (h - 24.) / 16.,
            _ => {}
        }
        part.art(c);
    }
    Some(())
}

fn panel(
    c: &mut Canvas<'_>,
    b: &Board,
    net: &OnlineResults,
    buttons: &[(&str, &str)],
) -> Option<()> {
    let root = stage(c.assets, "s3-online-results")?.anim("intro")?.at(1)?;
    let flat = Node {
        matrix: IDENTITY,
        ..root
    };
    let window = flat.at(1)?.matrix;
    let sub = flat.at(90)?.matrix;
    let list = flat.at(88)?.matrix;
    let first = specialized::begin(c);
    specialized::panel_frame3(c, [window.tx, window.ty, 568., 536.])?;
    classic::face(c, "studio-futuraheavy");
    c.text(&b.title, window.tx + 18., window.ty + 13., 23., 530., WHITE);
    let blue = [0.51, 0.87, 1., 1.];
    let state = if net.round {
        "ROUND RESULTS"
    } else if net.ranked {
        "RANKED RESULTS"
    } else {
        "RESULTS"
    };
    c.text(state, sub.tx, sub.ty - 30., 16., 496., blue);
    c.text(&b.mode, sub.tx, sub.ty + 4., 24., 496., WHITE);
    let (x, y, w) = (list.tx, list.ty, 496.);
    let table = stage(c.assets, "s3-table")?;
    c.rect(x, y, w, 288., [0.015, 0.04, 0.075, 0.66]);
    c.text("SKATER", x + 52., y + 9., 14., 246., blue);
    c.text(&b.column.to_uppercase(), x + 320., y + 9., 14., 164., blue);
    for (i, data) in b.rows.iter().enumerate() {
        let top = y + 32. * (i + 1) as f32;
        if b.selected == i {
            specialized::glow(c, [x + 3., top, w - 6., 32.])?;
        } else if i % 2 == 0 {
            c.rect(x + 4., top, w - 8., 32., [0.3, 0.5, 0.7, 0.13]);
        }
        c.text(&data.rank, x + 14., top + 7., 18., 32., WHITE);
        c.text(&data.name, x + 52., top + 7., 18., 257., WHITE);
        if net.skate {
            Node {
                id: 24,
                frame: 0,
                matrix: Matrix {
                    tx: x + 320.,
                    ty: top,
                    ..IDENTITY
                },
                ..table
            }
            .anim(&data.letters.to_string())?
            .art(c);
        } else {
            c.text(&data.score, x + 320., top + 7., 18., 164., WHITE);
        }
    }
    frame(c, table, x, y, w, 288.)?;
    c.text(&b.countdown, x, y + 312., 16., 292., WHITE);
    prompts(c, x + 305., y + 312., 190., buttons);
    motion::transform(
        &mut c.out[first..],
        c.size,
        root.matrix,
        IDENTITY,
        root.colour.apply(WHITE)[3],
    );
    Some(())
}

#[cfg(test)]
pub(super) fn check_mounted(c: &mut Canvas<'_>) -> Option<()> {
    use skate2_core::challenge::results::{EndChallengeOptions, ResultsPlayer};
    for n in [2, 4, 5, 8, 16] {
        let mut v = EndOptionsView {
            options: EndChallengeOptions {
                win: false,
                throwdown: 0,
                challenge: 0,
                screen: 0,
            },
            leaderboard: Default::default(),
            second: Default::default(),
            stance_regular: true,
            team_totals: [0; 2],
            online: None,
        };
        v.leaderboard.num_players = n;
        v.leaderboard.players = (1..=n)
            .rev()
            .map(|position| ResultsPlayer {
                position,
                score: n - position,
                name: format!("#Skater {position}"),
                ..Default::default()
            })
            .collect();
        for skate in [false, true] {
            let net = OnlineResults {
                title: "#Manny Hop Set".into(),
                type_name: if skate { "#S.K.A.T.E." } else { "#Spot Battle" }.into(),
                column_header: "#Score".into(),
                timer: 5,
                skate,
                selected: n as usize - 1,
                players_choice: -1,
                ..Default::default()
            };
            let rows = standings(c.assets, &v, &net);
            assert_eq!(rows[0].rank, "1");
            assert_eq!(rows[n as usize - 1].name, format!("Skater {n}"));
            draw(c, &v, &net, &[("B", "Quit Game")])
                .unwrap_or_else(|| panic!("failed {n} rows, skate={skate}"));
        }
    }
    Some(())
}
