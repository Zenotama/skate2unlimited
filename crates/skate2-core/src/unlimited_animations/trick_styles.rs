//! Unlimited choices select original OnBoard.abin construction branches.
//! The numeric choice is the index within one row, never a global pro swap.
use crate::{
    play_animation::{FastString30, FastString36},
    ui::edit_skater::EditSkaterOption as O,
};
use std::sync::{OnceLock, RwLock};

const FILE: &str = "skate2-trick-styles.txt";
pub(crate) const COUNT: usize = 17;
pub(crate) type Choices = [u8; COUNT];
pub(crate) const ROWS: [O; COUNT] = [
    O::ProKickflip,
    O::ProTre,
    O::ProVarialHeel,
    O::ProFsShuv,
    O::ProManual,
    O::ProNoseManual,
    O::ProNoseBrake,
    O::ProBsFeeble,
    O::ProFsFeeble,
    O::ProSmith,
    O::ProTail,
    O::ProBoard,
    O::ProStale,
    O::ProChrist,
    O::ProRocket,
    O::ProLanding,
    O::ProStationary,
];
struct Entry {
    prefix: &'static str,
    // Name in STYLES and representative clip sequence for the preview.
    choices: &'static [(usize, &'static str)],
}
const TABLE: [Entry; COUNT] = [
    Entry {
        prefix: "b_kickflip_",
        choices: &[
            (
                0,
                "kickflip_in_high_g kickflip_in_high_a t_hi_kick_cyc1 t_kickflip_hi_4flips_0_out1",
            ),
            (
                3,
                "kickflip_gonz_into_high_g kickflip_gonz_into_high_a gonz_kickflip_hi_cyc gonz_kickflip_hi_out",
            ),
            (
                6,
                "kickflip_mcarroll_into_high_g kickflip_mcarroll_into_high_a pro_mcarroll_kickflip_hi_cyc pro_mcarroll_kickflip_hi_out",
            ),
        ],
    },
    Entry {
        prefix: "b_360flip_",
        choices: &[
            (0, "360flip_d_high_g 360flip_d_high_a t_360flip_h_cyc"),
            (3, "360flip_gonz_high_g 360flip_gonz_high_a t_360flip_h_cyc"),
            (5, "360flip_hsu_high_g 360flip_hsu_high_a t_360flip_h_cyc"),
        ],
    },
    Entry {
        prefix: "b_varialheelflip_",
        choices: &[
            (
                0,
                "varialheelflip_d_high_g varialheelflip_d_high_a t_varialheelflip_h_cyc",
            ),
            (
                4,
                "varialheelflip_dill_high_g varialheelflip_dill_high_a t_varialheelflip_h_cyc",
            ),
        ],
    },
    Entry {
        prefix: "b_fspopshuvit_",
        choices: &[
            (
                0,
                "fspopshuvit_d_high_g fspopshuvit_d_high_a t_fspopshuvit_h_cyc",
            ),
            (
                6,
                "fspopshuvit_carr_high_g fspopshuvit_carr_high_a t_fspopshuvit_h_cyc",
            ),
        ],
    },
    Entry {
        prefix: "s_m_idle_",
        choices: &[(0, "m_idle_n_0_cyc"), (4, "pro_dill_manual_idle_n_0_cyc")],
    },
    Entry {
        prefix: "s_m_noseidle_",
        choices: &[
            (0, "m_noseidle_n_0_cyc"),
            (4, "pro_dill_manual_noseidle_n_0_cyc"),
            (5, "pro_hsu_manual_noseidle_n_0_cyc"),
            (6, "pro_mcarroll_noseidle_cyc"),
        ],
    },
    Entry {
        prefix: "s_m_nosebrake_",
        choices: &[
            (0, "m_nosebrake_n_0_cyc"),
            (6, "pro_mcarroll_nosebrake_cyc"),
        ],
    },
    Entry {
        prefix: "s_g_feeble_bs_",
        choices: &[
            (0, "g_feeble_bs_hi_0_cyc"),
            (6, "pro_mcarroll_feeble_bs_hi_0_cyc"),
        ],
    },
    Entry {
        prefix: "s_g_feeble_fs_",
        choices: &[
            (0, "g_feeble_fs_hi_0_cyc"),
            (6, "pro_mcarroll_feeble_fs_hi_0_cyc"),
        ],
    },
    Entry {
        prefix: "s_g_smith_bs_",
        choices: &[
            (0, "g_smith_bs_hi_0_cyc"),
            (6, "pro_mcarroll_smith_bs_hi_0_cyc"),
        ],
    },
    Entry {
        prefix: "s_g_tslide_bs_",
        choices: &[
            (0, "g_tslide_bs_hi_0_cyc"),
            (6, "pro_mcarroll_tslide_bs_hi_0_cyc"),
        ],
    },
    Entry {
        prefix: "s_g_bslide_bs_",
        choices: &[
            (0, "g_bslide_bs_hi_0_cyc"),
            (3, "gonz_gr_bslidehdgrb_bs_hi"),
        ],
    },
    Entry {
        prefix: "s_gr_stalegrab_",
        choices: &[(0, "gr_stalegrab_n_1_cyc"), (3, "pro_gonz_stalegrab_cyc")],
    },
    Entry {
        prefix: "s_gr_dsmnt_christ_",
        choices: &[
            (
                0,
                "gr_dsmnt_christ_bs_0_into gr_dsmnt_christ_bs_0_cyc gr_dsmnt_christ_bs_0_out",
            ),
            (
                9,
                "pro_way_christair_into pro_way_christair_cyc pro_way_christair_out",
            ),
        ],
    },
    Entry {
        prefix: "s_gr_nosegrab_rocketair_",
        choices: &[
            (
                0,
                "gr_nosegrab_rocketair_n_0_into gr_nosegrab_rocketair_n_0_cyc gr_nosegrab_rocketair_n_0_out",
            ),
            (
                9,
                "pro_way_rocketair_into pro_way_rocketair_cyc pro_way_rocketair_out",
            ),
        ],
    },
    Entry {
        prefix: "s_l_hcom_himp",
        choices: &[
            (0, "l_hcom_himp"),
            (5, "l_land_high_loose_1_n"),
            (9, "l_land_high_aggr_1_n"),
        ],
    },
    Entry {
        prefix: "r_stand_stat_",
        choices: &[
            (0, "r_stand_stat_ver1_n_0_cyc"),
            (3, "pro_gonz_stat_idle"),
            (4, "pro_dill_stat_idle"),
            (5, "pro_hsu_stat_idle"),
            (7, "pro_pj_idle_stat"),
            (6, "pro_mcarroll_stand_idle_armsup_cyc"),
            (6, "pro_mcarroll_stand_idle_lookback_cyc"),
        ],
    },
];

pub(crate) fn row(o: O) -> Option<usize> {
    ROWS.iter().position(|&r| r == o)
}
fn parse(text: &str) -> Choices {
    let mut fields = text.split_whitespace();
    std::array::from_fn(|i| {
        fields
            .next()
            .and_then(|v| v.parse::<u8>().ok())
            .filter(|&v| usize::from(v) < TABLE[i].choices.len())
            .unwrap_or(0)
    })
}
fn current() -> &'static RwLock<Choices> {
    static DATA: OnceLock<RwLock<Choices>> = OnceLock::new();
    DATA.get_or_init(|| {
        RwLock::new(parse(
            &std::fs::read_to_string(super::settings_root().join(FILE)).unwrap_or_default(),
        ))
    })
}
pub(crate) fn load() -> Choices {
    *current().read().unwrap_or_else(|e| e.into_inner())
}
pub(crate) fn save(values: Choices) -> std::io::Result<()> {
    super::write_settings(FILE, &values.map(|v| v.to_string()).join(" "))?;
    *current().write().unwrap_or_else(|e| e.into_inner()) = values;
    Ok(())
}
pub(crate) fn step(i: usize, values: &mut Choices, forward: bool) {
    let n = TABLE[i].choices.len() as u8;
    values[i] = (values[i] + if forward { 1 } else { n - 1 }) % n;
}
pub(crate) fn label(i: usize, values: &Choices) -> &'static str {
    if i == COUNT - 1 {
        match values[i] {
            5 => return "#Mike Carroll - Arms Up",
            6 => return "#Mike Carroll - Look Back",
            _ => {}
        }
    }
    super::STYLES[TABLE[i].choices[usize::from(values[i])].0].0
}
pub(crate) fn preview(i: usize, values: &Choices) -> usize {
    32 + i * 8 + usize::from(values[i])
}
pub(crate) fn clips(id: usize) -> Option<&'static str> {
    let k = id.checked_sub(32)?;
    Some(TABLE.get(k / 8)?.choices.get(k % 8)?.1)
}

// This marker lives only in the temporary tree request. Do not consume
// one of the six fixed engine construction attribute slots.
pub(crate) fn mark(map: &mut Vec<(FastString30, FastString30)>, local: bool) {
    if local {
        let tag = FastString30::encode("UnlimitedLocal").unwrap();
        map.push((tag, tag));
    }
}
pub(crate) fn local(map: &[(FastString30, FastString30)]) -> bool {
    map.last()
        .is_some_and(|(k, _)| *k == FastString30::encode("UnlimitedLocal").unwrap())
}
pub(crate) fn selector(
    name: &FastString36,
    map: &[(FastString30, FastString30)],
) -> Option<FastString30> {
    if !local(map) {
        return None;
    }
    let text = name.decode().ok()?;
    let i = TABLE.iter().position(|e| text.starts_with(e.prefix))?;
    let pro = TABLE[i].choices[usize::from(load()[i])].0;
    let key = std::str::from_utf8(super::STYLES[pro].1).ok()?;
    if trace() {
        eprintln!("Trick style {text} -> {key}");
    }
    FastString30::encode(key).ok()
}
fn trace() -> bool {
    static TRACE: OnceLock<bool> = OnceLock::new();
    *TRACE.get_or_init(|| std::env::var_os("SKATE2_TRACE_TRICK_STYLE").is_some())
}
// The single kickflip uses separate named phase blends, not a type 8 selector.
// Leave later rotations and nollie/late flips alone.
pub(crate) fn motion_alias(
    name: &FastString36,
    map: &[(FastString30, FastString30)],
) -> Option<FastString36> {
    if !local(map) {
        return None;
    }
    let text = name.decode().ok()?;
    // The grind graph blends three separate balance branches. Only its
    // centered branch visits the pro selector. Cover the two lean clips too.
    if let Some(phase) = text.strip_prefix("g_bslide_bs_")
        && load()[11] == 1
    {
        let dest = match phase {
            "hi_l_cyc" | "hi_r_cyc" | "hi_0_cyc" => "gonz_gr_bslidehdgrb_bs_hi",
            "low_l_cyc" | "low_r_cyc" | "low_0_cyc" => "gonz_gr_bslidehdgrb_bs_lo",
            _ => return None,
        };
        if trace() { eprintln!("Trick style {text} -> {dest}"); }
        return FastString36::encode(dest).ok();
    }
    // The standing graph directly names these eight clips. Keep the game's
    // random choice and timing on Default, overriding only a requested idle.
    let idle = &TABLE[COUNT - 1];
    if text == "r_stand_stat_ver2_n_0_cyc" || idle.choices.iter().any(|choice| choice.1 == text) {
        let choice = usize::from(load()[COUNT - 1]);
        if choice == 0 {
            return None;
        }
        let dest = idle.choices[choice].1;
        if trace() {
            eprintln!("Trick style {text} -> {dest}");
        }
        return FastString36::encode(dest).ok();
    }
    if trace() && (text.contains("flip") || text.contains("shuv")) {
        eprintln!("Local flip tree {text}");
    }
    let rest = text.strip_prefix("b_kickflip_")?;
    let phase = match rest {
        "in_g" | "mcarroll_into_g" | "gonz_into_g" => ("in_g", "into_g"),
        "in_a" | "mcarroll_into_a" | "gonz_into_a" => ("in_a", "into_a"),
        "cyc1" | "mcarroll_cyc" | "gonz_cyc" => ("cyc1", "cyc"),
        "out1" | "mcarroll_out" | "gonz_out" => ("out1", "out"),
        _ => return None,
    };
    let dest = match load()[0] {
        1 => format!("b_kickflip_gonz_{}", phase.1),
        2 => format!("b_kickflip_mcarroll_{}", phase.1),
        _ => format!("b_kickflip_{}", phase.0),
    };
    if trace() {
        eprintln!("Trick style {text} -> {dest}");
    }
    FastString36::encode(&dest).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_choices_wrap_and_round_trip() {
        let mut v = parse("255 broken");
        assert_eq!(v, [0; COUNT]);
        for i in 0..COUNT {
            for _ in TABLE[i].choices {
                step(i, &mut v, true);
                assert!(clips(preview(i, &v)).is_some());
                assert_eq!(parse(&v.map(|x| x.to_string()).join(" ")), v);
            }
            assert_eq!(v, [0; COUNT]);
        }
    }
}
