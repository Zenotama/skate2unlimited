//! Studio text is measured in stage units using the active bitmap font.
pub(super) fn fit(height: f32, width: f32, available: f32) -> f32 {
    height * (available / width.max(1.)).clamp(0.77, 1.)
}

pub(super) fn shorten(text: &str, width: f32, measure: impl Fn(&str) -> f32) -> String {
    if measure(text) <= width {
        return text.into();
    }
    let dots = if measure("…") > 0. { "…" } else { "..." };
    let mut label = String::new();
    for ch in text.chars() {
        label.push(ch);
        if measure(&label) + measure(dots) > width {
            label.pop();
            break;
        }
    }
    label.push_str(dots);
    label
}

pub(super) fn wrap(text: &str, width: f32, measure: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let start = lines.len();
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            if !line.is_empty() {
                if measure(&format!("{line} {word}")) > width {
                    lines.push(std::mem::take(&mut line));
                } else {
                    line.push(' ');
                }
            }
            if measure(word) <= width {
                line.push_str(word);
            } else {
                for ch in word.chars() {
                    if !line.is_empty()
                        && measure(&line) + measure(ch.encode_utf8(&mut [0; 4])) > width
                    {
                        lines.push(std::mem::take(&mut line));
                    }
                    line.push(ch);
                }
            }
        }
        if !line.is_empty() {
            // Balance a short last line without adding another line.
            if let Some(prior) = lines[start..].last_mut() {
                while let Some((left, word)) = prior.rsplit_once(' ') {
                    let next = format!("{word} {line}");
                    if measure(&next) > width || measure(&next) >= measure(prior) {
                        break;
                    }
                    line = next;
                    prior.truncate(left.len());
                }
            }
            lines.push(line);
        }
    }
    lines
}

pub(super) fn notice(
    text: &str,
    split: Option<usize>,
    width: f32,
    measure: impl Fn(&str) -> f32,
) -> Vec<String> {
    if measure(text) > width
        && let Some((heading, place)) = split.and_then(|at| text.split_at_checked(at))
        && !heading.trim().is_empty()
        && !place.trim().is_empty()
    {
        let mut lines = wrap(heading, width, &measure);
        lines.extend(wrap(place, width, measure));
        return lines;
    }
    wrap(text, width, measure)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn width(text: &str) -> f32 {
        text.chars().map(|ch| if ch == 'W' { 2. } else { 1. }).sum()
    }

    #[test]
    fn destination_and_manual_breaks_survive() {
        let s = "Moving to Spot Battle: Danny's Megaramp.";
        let split = s.find("Danny");
        assert_eq!(
            notice(s, split, 32., width),
            ["Moving to Spot Battle:", "Danny's Megaramp."]
        );
        assert_eq!(notice(s, split, 50., width), [s]);
        assert_eq!(
            wrap("first line\nnew   paragraph", 18., width),
            ["first line", "new paragraph"]
        );
        assert_eq!(
            wrap("The Host has changed the game settings.", 32., width),
            ["The Host has changed", "the game settings."]
        );
    }

    #[test]
    fn glyph_width_and_long_tokens() {
        let lines = wrap("WWWéé✨", 4., width);
        assert!(lines.iter().all(|l| width(l) <= 4.));
        assert_eq!(lines.concat(), "WWWéé✨");
        assert_eq!(shorten("WWW", 5., width), "WW…");
        assert_eq!(fit(14., 280., 260.), 13.);
    }
}
