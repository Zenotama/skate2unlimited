//! Session-only item cache. An announcement alone never initiates a download.
use super::ClientEvent;
use crate::{
    ce_items::{self as ce, Hash, ItemClientMessage as Out, ItemServerMessage as In},
    transport::Endpoint,
};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
    time::{Duration, Instant},
};

const BUDGET: usize = 96 * 1024 * 1024;

#[derive(Debug, Default)]
struct Peer {
    announced: Vec<ce::ItemRef>,
    wanted: Vec<u64>,
    dirty: bool,
}

impl Peer {
    fn matching(&self) -> impl Iterator<Item = &ce::ItemRef> {
        self.announced
            .iter()
            .filter(|item| self.wanted.contains(&item.key))
    }
}

#[derive(Debug)]
struct Transfer {
    size: usize,
    last: Instant,
    data: Vec<u8>,
}

#[derive(Debug, Default)]
pub(super) struct Downloads {
    peers: BTreeMap<u64, Peer>,
    pending: BTreeMap<Hash, Transfer>,
    ready: BTreeMap<Hash, Arc<[u8]>>,
    failed: BTreeSet<Hash>,
    next: Option<Instant>,
    changed: bool,
}

impl Downloads {
    pub fn want(&mut self, id: u64, keys: Vec<u64>) {
        let peer = self.peers.entry(id).or_default();
        peer.wanted = keys;
        peer.dirty = true;
        self.changed = true;
    }

    pub fn leave(&mut self, id: u64) {
        self.peers.remove(&id);
        self.changed = true;
    }

    fn finish(&mut self, hash: Hash, result: Option<Arc<[u8]>>) {
        self.pending.remove(&hash);
        if let Some(data) = result {
            self.ready.insert(hash, data);
        } else {
            self.failed.insert(hash);
        }
        self.changed = true;
    }

    pub fn receive(&mut self, msg: In, now: Instant) {
        match msg {
            In::Manifest { user_id, items } => {
                let peer = self.peers.entry(user_id).or_default();
                if peer.announced != items {
                    peer.announced = items;
                    peer.dirty = true;
                    self.changed = true;
                }
            }
            In::Chunk {
                hash,
                total,
                offset,
                data,
            } => {
                let Some(t) = self.pending.get_mut(&hash) else {
                    return;
                };
                if t.size != total as usize
                    || t.data.len() != offset as usize
                    || data.is_empty()
                    || data.len() > t.size - t.data.len()
                {
                    self.finish(hash, None);
                    return;
                }
                t.last = now;
                t.data.extend(data);
                if t.data.len() == t.size {
                    let valid =
                        Sha256::digest(&t.data)[..] == hash && ce::check_item(&t.data).is_ok();
                    let bytes = valid.then(|| Arc::from(std::mem::take(&mut t.data)));
                    self.finish(hash, bytes);
                }
            }
            In::Unavailable { hash } if self.pending.contains_key(&hash) => self.finish(hash, None),
            _ => {}
        }
    }

    pub fn tick(&mut self, ep: &mut Endpoint, now: Instant, events: &mut Vec<ClientEvent>) {
        if self.next.is_some_and(|t| now < t) {
            return;
        }
        self.next = Some(now + Duration::from_millis(75));
        for (&hash, t) in &self.pending {
            if now.duration_since(t.last) > Duration::from_secs(40) {
                self.finish(hash, None);
                break;
            }
        }
        if !self.changed {
            return;
        }
        self.changed = false;
        let alive: BTreeSet<_> = self
            .peers
            .values()
            .flat_map(Peer::matching)
            .map(|i| i.hash)
            .collect();
        self.ready.retain(|h, _| alive.contains(h));
        self.failed.retain(|h| alive.contains(h));
        self.pending.retain(|h, _| alive.contains(h));
        let used = self.ready.values().map(|b| b.len()).sum::<usize>()
            + self.pending.values().map(|t| t.size).sum::<usize>();
        let mut send = None;
        for (&user_id, peer) in &mut self.peers {
            if !peer.dirty || peer.wanted.is_empty() || peer.announced.is_empty() {
                continue;
            }
            let mut items = Vec::new();
            let mut waiting = false;
            for item in peer.matching() {
                let hash = item.hash;
                if let Some(data) = self.ready.get(&hash) {
                    if data.len() == item.size as usize {
                        items.push((item.key, Arc::clone(data)));
                    }
                } else if self.pending.contains_key(&hash) {
                    waiting = true;
                } else if !self.failed.contains(&hash) && used + item.size as usize <= BUDGET {
                    waiting = true;
                    send.get_or_insert(*item);
                }
            }
            if !waiting {
                peer.dirty = false;
                if !items.is_empty() {
                    events.push(ClientEvent::Cosmetics { user_id, items });
                }
            }
        }
        if let Some(item) = send {
            self.changed = true;
            if self.pending.len() < 6 && ep.queued_fragments() < 96 {
                self.pending.insert(
                    item.hash,
                    Transfer {
                        size: item.size as usize,
                        last: now,
                        data: Vec::new(),
                    },
                );
                ep.send_reliable(&Out::Request { hash: item.hash }.encode());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::Session;

    fn fixture() -> (Vec<u8>, ce::ItemRef) {
        let bytes = ce::tests::Item::minimal().bytes();
        let item = ce::ItemRef {
            key: 0xce5c000000000001,
            hash: Sha256::digest(&bytes).into(),
            size: bytes.len() as u32,
        };
        (bytes, item)
    }

    #[test]
    fn joins_in_either_order_share_a_single_checked_download() {
        let mut now = Instant::now();
        let mut ep = Endpoint::new(1, Session::pair().0, now);
        let (bytes, item) = fixture();
        let mut d = Downloads::default();
        let mut events = Vec::new();
        let manifest = |user_id| In::Manifest {
            user_id,
            items: vec![item],
        };
        d.receive(manifest(1), now);
        d.want(2, vec![item.key]);
        d.tick(&mut ep, now, &mut events);
        assert!(d.pending.is_empty());
        now += Duration::from_millis(90);
        d.want(1, vec![item.key]);
        d.receive(manifest(2), now);
        d.tick(&mut ep, now, &mut events);
        assert_eq!(d.pending.len(), 1);
        for (i, part) in bytes.chunks(37).enumerate() {
            d.receive(
                In::Chunk {
                    hash: item.hash,
                    total: item.size,
                    offset: (i * 37) as u32,
                    data: part.to_vec(),
                },
                now,
            );
        }
        now += Duration::from_millis(90);
        d.tick(&mut ep, now, &mut events);
        assert_eq!(events.len(), 2);
        for (peer, event) in [1, 2].into_iter().zip(events) {
            let ClientEvent::Cosmetics { user_id, items } = event else {
                panic!("wrong event")
            };
            assert_eq!(user_id, peer);
            assert_eq!(items[0].0, item.key);
            assert_eq!(&*items[0].1, &bytes);
        }
        d.leave(1);
        d.leave(2);
        d.tick(&mut ep, now + Duration::from_secs(1), &mut Vec::new());
        assert!(d.ready.is_empty());
    }

    #[test]
    fn reject_wrong_offsets_wrong_digests_and_malformed_containers() {
        let now = Instant::now();
        let (mut bytes, good) = fixture();
        bytes[0] ^= 1;
        for (offset, hash) in [
            (1, good.hash),
            (0, good.hash),
            (0, Sha256::digest(&bytes).into()),
        ] {
            let mut d = Downloads::default();
            d.pending.insert(
                hash,
                Transfer {
                    size: bytes.len(),
                    last: now,
                    data: vec![],
                },
            );
            d.receive(
                In::Chunk {
                    hash,
                    offset,
                    total: good.size,
                    data: bytes.clone(),
                },
                now,
            );
            assert!(d.failed.contains(&hash));
            assert!(d.ready.is_empty());
        }
    }
}
