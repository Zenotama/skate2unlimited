//! Offline interoperability probe. Write one moving picture to a new file.
use skate2_core::custom_graphics::ce_picture::picture;
use std::{fs, io::Write};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let input = args.next().ok_or("expected GIF and new S3CI destination")?;
    let dest = args.next().ok_or("expected new S3CI destination")?;
    if fs::metadata(&input)?.len() > 16 * 1024 * 1024 {
        return Err("source exceeds 16 MiB".into());
    }
    let (key, name, data) = picture(&fs::read(input)?)?;
    println!("{key:016x} {name}");
    fs::File::create_new(dest)?.write_all(&data)?;
    Ok(())
}
