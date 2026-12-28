//! PC soundtrack lists are independent of tMusicPlayer's fixed five by
//! one hundred entries. Keep absent disc exclusions when changing mounts.
use std::{collections::BTreeSet, io, path::PathBuf};

#[derive(Clone, Debug, Default)]
pub(super) struct List {
    pub catalogue: Vec<u32>,
    pub queue: Vec<u32>,
    disabled: BTreeSet<u32>,
}
impl List {
    pub fn toggle(&mut self, id: u32) {
        if id == 0 || !self.catalogue.contains(&id) {
            return;
        }
        if let Some(i) = self.queue.iter().position(|&song| song == id) {
            if self.queue.len() == 1 {
                return;
            }
            self.queue.remove(i);
            self.disabled.insert(id);
        } else {
            self.disabled.remove(&id);
            self.queue.push(id);
        }
    }
    pub fn sort(&mut self) {
        self.queue = self
            .catalogue
            .iter()
            .filter(|id| !self.disabled.contains(*id))
            .copied()
            .collect();
    }
}
#[derive(Clone, Debug, Default)]
pub(super) struct Library {
    pub lists: [List; 4],
    pub selected: Option<i32>,
    pub index: i32,
    path: Option<PathBuf>,
}
impl Library {
    pub fn load(one: Vec<u32>, two: Vec<u32>, three: Vec<u32>) -> Self {
        let path = super::custom_songs::path()
            .ok()
            .map(|p| p.with_file_name("unlimited-music.txt"));
        let data = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .unwrap_or_default();
        Self {
            path,
            ..Self::parse(one, two, three, &data)
        }
    }
    pub(super) fn parse(one: Vec<u32>, two: Vec<u32>, three: Vec<u32>, data: &str) -> Self {
        let mut out = Self::default();
        let all = one.iter().chain(&two).chain(&three).copied().collect();
        let mut lines = data.lines();
        let selected = lines
            .next()
            .and_then(|s| s.strip_prefix("v1 "))
            .and_then(|s| s.parse::<i32>().ok());
        for (n, catalogue) in [one, two, three, all].into_iter().enumerate() {
            let list = &mut out.lists[n];
            list.catalogue = catalogue;
            list.disabled = lines
                .next()
                .unwrap_or_default()
                .split_whitespace()
                .filter_map(|s| u32::from_str_radix(s, 16).ok())
                .collect();
            list.sort();
            if list.queue.is_empty()
                && let Some(&id) = list.catalogue.first()
            {
                list.disabled.remove(&id);
                list.queue.push(id);
            }
            if !list.queue.is_empty() && selected == Some(5 + n as i32) {
                out.selected = selected
            }
        }
        out
    }
    fn text(&self) -> String {
        let mut text = format!("v1 {}\n", self.selected.unwrap_or(0));
        for list in &self.lists {
            for id in &list.disabled {
                text.push_str(&format!("{id:08x} "))
            }
            text.push('\n');
        }
        text
    }
    fn write(&self) -> io::Result<()> {
        if let Some(path) = &self.path {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?
            }
            let temp = path.with_extension("tmp");
            std::fs::write(&temp, self.text())?;
            std::fs::rename(temp, path)?;
        }
        Ok(())
    }
    pub fn save(&self) {
        if let Err(error) = self.write() {
            eprintln!("Could not save soundtrack selection: {error}")
        }
    }
    pub fn get(&self, p: i32) -> Option<&List> {
        self.lists.get(p.checked_sub(5)? as usize)
    }
    pub fn get_mut(&mut self, p: i32) -> Option<&mut List> {
        self.lists.get_mut(p.checked_sub(5)? as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combined_list_and_selection_survive_remount() {
        let load = |one: bool, data: &str| {
            Library::parse(
                if one { (1..=68).collect() } else { vec![] },
                (69..=120).collect(),
                (121..=166).collect(),
                data,
            )
        };
        let mut l = load(true, "");
        l.selected = Some(8);
        assert_eq!(l.get(8).unwrap().queue.len(), 166);
        assert_eq!(l.text().len(), 9);
        l.get_mut(8).unwrap().toggle(166);
        l.get_mut(8).unwrap().toggle(1);
        let unmounted = load(false, &l.text());
        assert_eq!(unmounted.get(8).unwrap().queue.len(), 97);
        let mut l = load(true, &unmounted.text());
        assert_eq!(l.selected, Some(8));
        assert_eq!(l.get(8).unwrap().queue, (2..166).collect::<Vec<_>>());
        assert_eq!(l.get(7).unwrap().queue.len(), 46);
        for list in &mut l.lists {
            for id in list.queue.clone() {
                list.toggle(id)
            }
            assert_eq!(list.queue.len(), 1)
        }
        assert_eq!(l.text().len(), 2961);
    }
}
