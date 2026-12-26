//! Small deterministic encoder for the native stream decoder's three match forms.
use super::*;
pub fn compress(b: &[u8]) -> Result<Vec<u8>> {
    let mut out = vec![0x90, 0xfb];
    out.extend(u32::try_from(b.len())?.to_be_bytes());
    let mut heads = vec![usize::MAX; 1 << 18];
    let mut at = 0;
    let mut literal = 0;
    let hash = |i: usize| {
        ((b[i] as usize * 251 + b[i + 1] as usize) * 251 + b[i + 2] as usize) & ((1 << 18) - 1)
    };
    while at + 3 <= b.len() {
        let key = hash(at);
        let prev = heads[key];
        heads[key] = at;
        let mut len = 0;
        let dist = at.wrapping_sub(prev);
        if prev != usize::MAX && dist <= 131072 {
            while len < 1028 && at + len < b.len() && b[prev + len] == b[at + len] {
                len += 1
            }
        }
        if !(len >= 5 || (len >= 4 && dist <= 16384) || (len >= 3 && dist <= 1024)) {
            at += 1;
            continue;
        }
        let mut pending = at - literal;
        while pending >= 4 {
            let count = (pending & !3).min(112);
            out.push(0xe0 + (count / 4 - 1) as u8);
            out.extend_from_slice(&b[literal..literal + count]);
            literal += count;
            pending -= count;
        }
        let d = dist - 1;
        if len <= 10 && dist <= 1024 {
            out.push((((d >> 8) << 5) | ((len - 3) << 2) | pending) as u8);
            out.push(d as u8);
        } else if len <= 67 && dist <= 16384 {
            out.extend([
                0x80 | ((len - 4) as u8),
                ((pending << 6) | (d >> 8)) as u8,
                d as u8,
            ]);
        } else {
            let n = len - 5;
            out.extend([
                0xc0 | (((d >> 16) << 4) | ((n >> 8) << 2) | pending) as u8,
                (d >> 8) as u8,
                d as u8,
                n as u8,
            ]);
        }
        out.extend_from_slice(&b[literal..at]);
        for p in at + 1..(at + len).min(b.len().saturating_sub(2)) {
            heads[hash(p)] = p;
        }
        at += len;
        literal = at;
    }
    let mut pending = b.len() - literal;
    while pending >= 4 {
        let n = (pending & !3).min(112);
        out.push(0xe0 + (n / 4 - 1) as u8);
        out.extend_from_slice(&b[literal..literal + n]);
        literal += n;
        pending -= n;
    }
    out.push(0xfc | pending as u8);
    out.extend_from_slice(&b[literal..]);
    if skate2_formats::refpack::decompress(&out)? != b {
        return Err("Encoded RefPack differs from source".into());
    }
    Ok(out)
}
