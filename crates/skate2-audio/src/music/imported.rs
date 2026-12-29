//! Optional Xbox disc soundtracks. Only the path graph and the stream header
//! live here. Each voice reads the original bank through the mounted file API.
use skate2_formats::host_path;
use std::{
    io::Read,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};

#[path="ambient_import.rs"]
mod ambient;
pub use ambient::cues;

struct Disc {
    game: u32,
    key: &'static str,
    names: &'static [(&'static str, &'static str)],
    nodes: usize,
    samples: usize,
    map_len: u64,
    header_len: usize,
    stream_len: u64,
    map_id: u32,
    header_id: u32,
}
const ONE: Disc = Disc {
    game: 1,
    key: "@unlimited-ipod1",
    names: &SKATE1,
    nodes: 1496,
    samples: 1360,
    map_len: 44888,
    header_len: 59904,
    stream_len: 292088960,
    map_id: 0x8f6be207,
    header_id: 0x4a7ef55c,
};
const THREE: Disc = Disc {
    game: 3,
    key: "@unlimited-ipod3",
    names: &SKATE3,
    nodes: 2116,
    samples: 1380,
    map_len: 57560,
    header_len: 60992,
    stream_len: 180580480,
    map_id: 0xa0187609,
    header_id: 0x2ed291ae,
};
struct Bank {
    disc: Disc,
    path: PathBuf,
    map: Vec<u8>,
    header: Arc<[u8]>,
}
static BANKS: OnceLock<Vec<Bank>> = OnceLock::new();
fn banks() -> &'static [Bank] {
    BANKS.get().map_or(&[], Vec::as_slice)
}

// Version check. These layouts and their song order were checked against retail discs.
fn version(data: &[u8]) -> u32 {
    data.iter().fold(2166136261, |n, b| {
        (n ^ u32::from(*b)).wrapping_mul(16777619)
    })
}
fn mount(root: &str, disc: Disc) -> Option<Bank> {
    if root.trim().is_empty() {
        return None;
    }
    let dir = Path::new(root).join("data/audio/music");
    let mpf = host_path::on_disk(&dir.join("ipod.mpf"));
    let path = host_path::on_disk(&dir.join("ipod_stream.mus"));
    if host_path::file_len(&mpf).ok()? != disc.map_len
        || host_path::file_len(&path).ok()? != disc.stream_len
    {
        return None;
    }
    let map = host_path::read(&mpf).ok()?;
    let mut header = vec![0; disc.header_len];
    host_path::open(&path).ok()?.read_exact(&mut header).ok()?;
    if version(&map) != disc.map_id || version(&header) != disc.header_id {
        return None;
    }
    Some(Bank {
        disc,
        path,
        map,
        header: header.into(),
    })
}
pub fn configure(one: &str, three: &str) {
    ambient::configure(one,three);
    BANKS.get_or_init(|| {
        [mount(one, ONE), mount(three, THREE)]
            .into_iter()
            .flatten()
            .collect()
    });
}
fn id(d: &Disc, n: usize) -> u32 {
    0x5a00_0000 | d.game << 16 | (n as u32 + 1)
}
#[must_use]
pub fn songs(game: u32) -> Vec<u32> {
    banks()
        .iter()
        .find(|b| b.disc.game == game)
        .map_or_else(Vec::new, |b| {
            (0..b.disc.names.len()).map(|n| id(&b.disc, n)).collect()
        })
}
fn locate(song: u32) -> Option<(&'static Disc, usize, usize)> {
    let mut start = 53;
    for b in banks() {
        let n = song.wrapping_sub(id(&b.disc, 0)) as usize;
        if n < b.disc.names.len() {
            return Some((&b.disc, n, start + n));
        }
        start += b.disc.names.len();
    }
    None
}
pub(super) fn index(song: u32) -> Option<i32> {
    ambient::index(song).or_else(|| Some(locate(song)?.2 as i32))
}
pub(super) fn info(song: u32) -> Option<(String, String, String)> {
    if ambient::index(song).is_some() {
        return Some((format!("#Skate {}", (song>>16)&255),format!("#Ambient {}",song&65535), "#World".into()));
    }
    let (d, n, _) = locate(song)?;
    let (artist, title) = d.names[n];
    Some((
        format!("#{artist}"),
        format!("#{title}"),
        format!("#Skate {}", d.game),
    ))
}
pub(crate) fn source(key: &str) -> Option<PathBuf> {
    if let Some(b)=ambient::banks().iter().find(|b|b.key==key){return Some(b.path.clone());}
    Some(banks().iter().find(|b| b.disc.key == key)?.path.clone())
}
pub(super) fn sample(offset: i32) -> Option<(Arc<[u8]>, i32, &'static str)> {
    if let Some(b)=ambient::banks().iter().find(|b|b.tag==(offset as u32 >> 24) as u8) {
        return Some((b.header.clone(),offset & 0x00ff_ffff,b.key));
    }
    let b = banks()
        .iter()
        .find(|b| b.disc.game == (offset as u32 >> 24))?;
    Some((b.header.clone(), offset & 0x00ff_ffff, b.disc.key))
}

fn half(bytes: &[u8], pos: usize) -> Option<usize> {
    Some(u16::from_be_bytes(bytes.get(pos..pos + 2)?.try_into().ok()?) as usize)
}
fn word(bytes: &[u8], pos: usize) -> Option<usize> {
    Some(u32::from_be_bytes(bytes.get(pos..pos + 4)?.try_into().ok()?) as usize)
}
fn put(bytes: &mut [u8], pos: usize, value: usize) -> Option<()> {
    bytes
        .get_mut(pos..pos + 2)?
        .copy_from_slice(&u16::try_from(value).ok()?.to_be_bytes());
    Some(())
}
fn nodes(data: &[u8], count: usize) -> Option<Vec<usize>> {
    let base = word(data, 20)?;
    (0..count)
        .map(|n| Some(4 * half(data, base + n * 2)?))
        .collect()
}
/// Extend only the iPod project. Keep all original node and sample numbers.
/// Section 1 is gameplay, 2 replay. Skate 1's second track is effects, so
/// reuse its gameplay graph for replay. Entry/stop nodes use part numbers,
/// sample nodes point back to the entry node.
pub(super) fn extend(native: &[u8]) -> Option<Arc<[u8]>> {
    if banks().is_empty() || version(native) != 0x6ce15726 {
        return None;
    }
    let mut out = native.to_vec();
    let mut table = nodes(native, 1728)?;
    let mut samples = native.get(word(native, 52)?..)?.to_vec();
    let mut parts = 208;
    for b in banks() {
        let d = &b.disc;
        let list = nodes(&b.map, d.nodes)?;
        for copy in 0..if d.game == 1 { 2 } else { 1 } {
            let base = table.len();
            for &start in &list {
                let branches = (word(&b.map, start + 4)? >> 15) & 31;
                let mut row = b.map.get(start..start + 16 + 4 * branches)?.to_vec();
                let index = half(&row, 0)? as i16;
                if index > 0 {
                    if index as usize > d.samples {
                        return None;
                    }
                    put(&mut row, 0, index as usize + samples.len() / 8)?;
                }
                let part = half(&row, 8)?;
                put(&mut row, 8, part + if index > 0 { base } else { parts })?;
                if copy == 1 {
                    let section = (half(&row, 2)? & !0x7e0) | 0x40;
                    put(&mut row, 2, section)?;
                }
                for j in 0..branches {
                    let dest = 18 + j * 4;
                    let target = half(&row, dest)? as i16;
                    if target >= 0 {
                        if target as usize >= list.len() {
                            return None;
                        }
                        put(&mut row, dest, base + target as usize)?;
                    }
                }
                table.push(out.len());
                out.extend(row);
            }
            parts += if d.game == 1 { 2 } else { 4 } * d.names.len();
        }
        let start = word(&b.map, 52)?;
        for row in b.map.get(start..start + d.samples * 8)?.chunks_exact(8) {
            // On-disc offsets are 128-byte units. The high byte is free in all three banks.
            if row[0] != 0 {
                return None;
            }
            samples.push(d.game as u8);
            samples.extend_from_slice(&row[1..]);
        }
    }
    ambient::append(&mut out,&mut table,&mut samples,parts)?;
    put(&mut out, 18, table.len())?;
    let base = out.len();
    for pos in table {
        out.extend(u16::try_from(pos / 4).ok()?.to_be_bytes())
    }
    let start = out.len();
    out.extend(samples);
    for (field, value) in [(20, base), (52, start), (56, out.len())] {
        out[field..field + 4].copy_from_slice(&(value as u32).to_be_bytes());
    }
    Some(out.into())
}

const SKATE1: [(&str, &str); 68] = [
    ("Agent Orange", "No Such Thing"),
    ("Airbourne", "Let's Ride"),
    ("Bad Brains", "I Against I"),
    ("Band Of Horses", "The Funeral"),
    ("Beat Beat Beat", "Sinking Slow"),
    ("Black Flag", "Six Pack"),
    ("Booker T & The MG's", "Green Onions"),
    ("Booker T & The MG's", "Green Onions"),
    ("Challenger", "Input The Output"),
    ("Cheap Trick", "Surrender"),
    ("Children of Bodom", "Hate Crew Deathroll"),
    ("David Bowie", "Queen B****"),
    ("Dead Prez", "Hip Hop"),
    ("Devo", "Gut Feeling-Slap Your Mammy"),
    ("Eddie Rap Life", "Push Your Wood"),
    ("Eric B & Rakim", "Juice (Know the Ledge)"),
    (
        "Eric B & Rakim",
        "Juice (Know the Ledge) (Dan The Automator Mix)",
    ),
    ("Escalera", "Go It Alone"),
    ("Filthy Thieving Ba******", "...Lords Of The Avenues"),
    ("Gang Starr", "Now You're Mine"),
    ("Gang Starr", "Now You're Mine (Tommy Guerrero Mix)"),
    ("H.I.T.", "Drama"),
    ("Mac Mall", "Perfect Poison"),
    ("Motorhead", "We Are Motorhead"),
    ("Nirvana", "Lounge Act"),
    ("Nirvana", "Lounge Act (Z-Trip Remix)"),
    ("N.W.A.", "Express Yourself"),
    ("Renee Renee", "Stand Up Talk Easy"),
    ("Rick James", "Give It To Me Baby"),
    ("Rick Ross", "Hustlin'"),
    ("Rick Ross", "Hustlin' (XXXChange Mix)"),
    ("River City Tanlines", "Black Knight"),
    ("S.T.R.E.E.T.S.", "Georgia St."),
    ("Sicker Than Others", "Face Away"),
    ("Sister Nancy", "Bam Bam"),
    ("Slayer", "Raining Blood"),
    ("The Briefs", "Poor And Weird"),
    ("The Coup", "Ride The Fence"),
    ("The Dwarves", "Massacre"),
    ("The Exploding Hearts", "Your Shadow"),
    ("The Falcon", "Blackout"),
    ("The Mag Seven", "D*** Cemetery"),
    ("The Ramones", "Psycho Therapy"),
    ("The Returnables", "Teenage Imposter"),
    ("The Sex Pistols", "Pretty Vacant"),
    ("The Stars Misplaced", "Prophets And Kings"),
    ("The White Stripes", "Girl, You Have No Faith In Medicine"),
    ("Tommy Guerrero", "(Can I Get) A Piece Of Peace"),
    ("Tommy Guerrero", "D.I.Y."),
    ("Tommy Guerrero", "El Alto El Fuego"),
    ("Tommy Guerrero", "Everyone Under the Sun"),
    ("Tommy Guerrero", "Fall/Rise"),
    ("Tommy Guerrero", "Follow None"),
    ("Trouble Andrew", "Chase Money"),
    ("Valient Thorr", "Man Behind the Curtain"),
    ("XXXChange", "Everything's Spinning"),
    ("XXXChange", "Grow A New Body"),
    ("XXXChange", "Magic Magnetic Radio"),
    ("XXXChange", "Wow! Double Wow!"),
    ("Z-Trip", "3Piece"),
    ("Z-Trip", "808 Method"),
    ("Z-Trip feat. Q-Bert", "Addison Faceplant"),
    ("Z-Trip", "Devastation"),
    ("Z-Trip", "Dub Rocks"),
    ("Z-Trip", "King Taco"),
    ("Z-Trip", "Snake Eyes"),
    ("Z-Trip", "Till The Wheels Fall Off"),
    ("ZZ Top", "Just Got Paid"),
];
const SKATE3: [(&str, &str); 46] = [
    ("3 Inches Of Blood", "Battles And Brotherhood"),
    ("Agent Orange", "Bloodstains"),
    ("Animal Collective", "Summertime Clothes"),
    ("Beastie Boys", "Lee Majors Come Again"),
    ("Benjy Ferree ", "Come to Me, Coming to Me"),
    ("Bim Sherman", "Lover's Leap  "),
    ("Canned Heat", "Going Up The Country"),
    ("Chad VanGaalen ", "Bare Feet On Wet Griptape"),
    ("Cheeseburger", "Comin' Home"),
    ("Clinic", "The Witch (Made to Measure)"),
    ("Dead Moon", "Diamonds In The Rough"),
    ("Del The Funky Homosapien", "Young Dre"),
    ("Dinosaur Jr.", "Almost Ready"),
    ("Dr. John", "Right Place, Wrong Time"),
    ("Dream Evil", "Immortal"),
    ("Hangar 18", "Feet To Feet"),
    ("JAPANTHER", "The Gravy"),
    ("Johnny Thunders & The Heartbreakers", "Born To Lose"),
    ("Joy Division", "Disorder"),
    ("Junior Murvin", "Cool Out Son  "),
    ("Kinski", "Punching Goodbye Out Front"),
    ("Love City", "The Other Side"),
    ("Mazarin", "For Energy Infinite  "),
    ("Mobb Deep", "Put 'Em In Their Place"),
    ("Mudhoney", "I'm Now"),
    ("Neil Diamond", "Cracklin' Rosie"),
    ("Nihilist", "Metal And Mayhem"),
    ("No Age", "Sleeper Hold"),
    ("Ol Dirty Bastard", "Shimmy Shimmy Ya"),
    ("Pixies", "Debaser"),
    ("Q Lazarus", "Goodbye Horses"),
    ("Rob Sonic", "Brand New Vandals"),
    ("Sorcerers", "Drunk Skate Session"),
    ("Steel Panther", "Eyes Of A Panther"),
    ("The Demonics ", "750-Four"),
    ("The Girls ", "Where Wolves Drink"),
    ("The Goat ", "Tantalizing"),
    ("The Greenhornes", "Good Times  "),
    ("The Mighty Underdogs feat. MF Doom", "Gunfight"),
    ("The Misfits", "London Dungeon "),
    ("The Perceptionists", "Party Hard"),
    ("The Thermals", "Pillar Of Salt"),
    ("Them Crooked Vultures", "Dead End Friends"),
    ("Tommy McCook & The Supersonics", "Psychedelic Reggae"),
    ("White Rose Movement ", "Cigarette Machine"),
    ("Young Jeezy feat. Kanye West", "Put On"),
];
