use super::*;
use std::io::{Seek, Write};
fn word(v: &mut Vec<u8>, n: u32) {
    v.extend(n.to_be_bytes())
}
pub(crate) fn write_named_big_stream<'a, Data: AsRef<[u8]>>(
    path: &Path,
    names: impl IntoIterator<Item = &'a str>,
    mut read: impl FnMut(&str) -> Result<Data>,
) -> Result<()> {
    let names: Vec<_> = names.into_iter().collect();
    let header_size = 16 + names.iter().map(|name| 9 + name.len()).sum::<usize>();
    let mut header = b"BIG4\0\0\0\0".to_vec();
    word(&mut header, u32::try_from(names.len())?);
    word(&mut header, u32::try_from(header_size)?);
    std::fs::create_dir_all(path.parent().ok_or("pack needs an output directory")?)?;
    let mut output = std::fs::File::create(path)?;
    output.seek(std::io::SeekFrom::Start(
        header_size.next_multiple_of(16) as u64
    ))?;
    for name in names {
        let bytes = read(name)?;
        let bytes = bytes.as_ref();
        let offset = output.stream_position()?;
        word(&mut header, u32::try_from(offset)?);
        word(&mut header, u32::try_from(bytes.len())?);
        header.extend_from_slice(name.as_bytes());
        header.push(0);
        output.write_all(bytes)?;
        output.write_all(&[0; 16][..(16 - bytes.len() % 16) % 16])?;
    }
    let size = output.stream_position()?;
    header[4..8].copy_from_slice(&u32::try_from(size)?.to_le_bytes());
    output.rewind()?;
    output.write_all(&header)?;
    output.flush()?;
    Ok(())
}
