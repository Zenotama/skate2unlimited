//! Local Studio Sidekick. Consume only the music chords before gameplay sees the pad.
use crate::hud_theme::{current,Setting};
use std::sync::atomic::{AtomicBool,AtomicU16,Ordering::Relaxed};
static OPEN:AtomicBool=AtomicBool::new(false);
static ART:AtomicBool=AtomicBool::new(false);
static PREVIOUS:AtomicU16=AtomicU16::new(0);
// Directions held across X/Back still belong to Music until released.
static MUSIC_DPAD: AtomicU16 = AtomicU16::new(0);
static REQUEST:AtomicU16=AtomicU16::new(0);
static PAUSED:AtomicBool=AtomicBool::new(false);
pub fn custom()->bool {current().index(Setting::WindowsMusic)!=0}
pub fn open()->bool {OPEN.load(Relaxed)}
pub fn art()->bool {open() && ART.load(Relaxed)}
pub fn paused()->bool {PAUSED.load(Relaxed)}
pub fn reset_playback(){PAUSED.store(false,Relaxed); REQUEST.store(0,Relaxed);}
pub fn take_request()->u16 {REQUEST.swap(0,Relaxed)}
pub(crate) fn filter(buttons:&mut u16,enabled:bool){
    let prev=PREVIOUS.swap(*buttons,Relaxed);
    let pressed=*buttons & !prev;
    if !enabled || *buttons & 0x100==0 {
        OPEN.store(false, Relaxed);
        ART.store(false, Relaxed);
        MUSIC_DPAD.store(0, Relaxed);
        return;
    }
    let was_open = open();
    if pressed & 0x4000 != 0 {
        OPEN.store(!was_open, Relaxed);
        ART.store(false, Relaxed);
    }
    // Re-exposing a held direction to the marker menu looks like a new
    // press to the gameplay input cache. Track each direction separately.
    let held = *buttons & 0x000f;
    let consumed = if was_open || open() { held } else { MUSIC_DPAD.load(Relaxed) & held };
    MUSIC_DPAD.store(consumed, Relaxed);
    *buttons &= !(0x4000 | consumed);
    if !open() { return; }
    if pressed&1!=0 {ART.fetch_xor(true,Relaxed);}
    let transport=pressed&14;
    if transport==2 && !custom(){PAUSED.fetch_xor(true,Relaxed);}
    else if matches!(transport,2|4|8){REQUEST.store(transport,Relaxed);}
}
#[test]
fn music_consumes_marker_chords_and_releases(){
    filter(&mut 0,true);
    let mut buttons=0x4100;
    filter(&mut buttons,true);
    assert_eq!(buttons,0x100);
    assert!(open());
    let mut up=0x101;
    filter(&mut up,true);
    assert!(art());
    assert_eq!(up,0x100);
    let poll = |mut sample| {
        filter(&mut sample, true);
        sample
    };
    assert_eq!(poll(0x4101), 0x0100);
    assert!(!open() && !art());
    assert_eq!(poll(0x0101), 0x0100);
    assert_eq!(poll(0x0109), 0x0108);
    assert_eq!(poll(0x0100), 0x0100);
    assert_eq!(poll(0x0101), 0x0101);
    assert_eq!(poll(0x4100), 0x0100);
    assert_eq!(poll(0x0102), 0x0100);
    assert_eq!(poll(0x4102), 0x0100);
    assert_eq!(poll(0x0002), 0x0002);
    assert_eq!(poll(0x0102), 0x0102);
    reset_playback();
    filter(&mut 0,true);
    assert!(!open()&&!art());
}
