//! Send only the local skater's worn items. Other clients' manifests do
//! not cause downloads, file access or changes to the player's inventory.
use crate::{
    ce_items::{self as ce, ItemClientMessage as Out, ItemServerMessage as In},
    transport::Endpoint,
};
use sha2::{Digest, Sha256};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

#[derive(Default, Debug)]
pub(super) struct Upload {
    pub enabled: bool,
    pub downloads: super::downloads::Downloads,
    granted: bool,
    pub clients: bool,
    items: Vec<(ce::ItemRef, Vec<u8>)>,
    announce: bool,
    last: Option<Instant>,
    queue: VecDeque<(usize, usize)>,
    next: Option<Instant>,
}

impl Upload {
    pub fn request(&self, packet: &mut Vec<u8>) {
        if self.enabled {
            let mut w = crate::codec::Writer::new();
            ce::write_extension(&mut w, ce::FEATURE_ITEMS | crate::clients::FEATURE | crate::clients::CITY_FEATURE);
            packet.extend_from_slice(w.as_slice());
        }
    }

    pub fn accept(&mut self, bytes: &[u8]) {
        self.clients = ce::Grant::read(bytes).is_some_and(|g| g.features & crate::clients::FEATURE != 0);
        self.granted = self.enabled
            && ce::Grant::read(bytes).is_some_and(|g| {
                g.features & ce::FEATURE_ITEMS != 0
                    && g.chunk as usize == ce::CHUNK
                    && g.max_item >= ce::MAX_ITEM
                    && g.max_manifest >= ce::MAX_MANIFEST_BYTES
            });
    }

    pub fn clear(&mut self) {
        self.downloads = Default::default();
        self.clear_upload();
    }

    fn clear_upload(&mut self) {
        self.queue.clear();
        self.items.clear();
        self.announce = false;
        self.next = None;
    }

    pub fn wear(&mut self, items: Vec<(u64, Vec<u8>)>) -> bool {
        if !self.granted {
            return false;
        }
        if items.len() > ce::MAX_MANIFEST_ITEMS
            || items.iter().map(|(_, b)| b.len()).sum::<usize>() > ce::MAX_MANIFEST_BYTES as usize
        {
            return false;
        }
        let mut next = Vec::new();
        for (key, bytes) in items {
            if bytes.len() > ce::MAX_ITEM as usize || ce::check_item(&bytes).is_err() {
                return false;
            }
            let item = ce::ItemRef {
                key,
                hash: Sha256::digest(&bytes).into(),
                size: bytes.len() as u32,
            };
            next.push((item, bytes));
        }
        if !next
            .iter()
            .map(|p| &p.0)
            .eq(self.items.iter().map(|p| &p.0))
        {
            self.clear_upload();
            self.items = next;
            self.announce = true;
        }
        !self.items.is_empty()
    }

    pub fn receive(&mut self, bytes: &[u8], now: Instant, slots: &std::collections::HashMap<u64, u8>) -> bool {
        if !self.granted || !ce::is_item_message(bytes) {
            return false;
        }
        let Ok(msg) = In::decode(bytes) else {
            return false;
        };
        if let In::Upload { hash } = msg
            && let Some(i) = self.items.iter().position(|(item, _)| item.hash == hash)
            && !self.queue.iter().any(|&(at, _)| at == i)
        {
            self.queue.push_back((i, 0));
        }
        if !matches!(&msg, In::Manifest{user_id,..} if !slots.contains_key(user_id)) {
            self.downloads.receive(msg,now);
        }
        true
    }

    pub fn tick(&mut self, ep: &mut Endpoint, now: Instant) {
        if !self.granted {
            return;
        }
        if self.announce
            && self
                .last
                .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(2100))
        {
            let refs = self.items.iter().map(|p| p.0).collect();
            ep.send_reliable(&Out::Manifest(refs).encode());
            self.announce = false;
            self.last = Some(now);
            if std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
                eprintln!("online: announced {} CE items", self.items.len());
            }
        }
        if ep.queued_fragments() >= 96 || self.next.is_some_and(|t| now < t) {
            return;
        }
        if let Some((i, start)) = self.queue.pop_front() {
            let (item, bytes) = &self.items[i];
            let end = bytes.len().min(start + ce::CHUNK);
            ep.send_reliable(
                &Out::Chunk {
                    hash: item.hash,
                    offset: start as u32,
                    data: bytes[start..end].to_vec(),
                }
                .encode(),
            );
            self.next = Some(now + Duration::from_millis(16));
            if end < bytes.len() {
                self.queue.push_front((i, end));
            } else if std::env::var_os("SKATE2_TRACE_ONLINE").is_some() {
                eprintln!("online: CE item uploaded {end} bytes");
            }
        }
    }
}
