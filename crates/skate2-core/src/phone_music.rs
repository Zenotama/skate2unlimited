//! Local Studio Sidekick. Consume only the music chords before gameplay sees the pad.
use crate::hud_theme::{current,Setting};
use std::sync::atomic::{AtomicBool,AtomicU16,Ordering::Relaxed};
static OPEN:AtomicBool=AtomicBool::new(false);
static ART:AtomicBool=AtomicBool::new(false);
static PREVIOUS:AtomicU16=AtomicU16::new(0);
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
        OPEN.store(false,Relaxed);ART.store(false,Relaxed);return;
    }
    if pressed&0x4000!=0 {
        OPEN.fetch_xor(true,Relaxed); ART.store(false,Relaxed);
    }
    *buttons &= !0x4000;
    if !open(){return;}
    *buttons &= !0xf;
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
    filter(&mut 0,true);
    assert!(!open()&&!art());
}
