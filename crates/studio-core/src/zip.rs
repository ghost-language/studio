//! Several files in one, as a ZIP, which every system can open.
//!
//! It reads what this program writes, and what somebody made of that with another one. Nothing
//! here follows a name in an archive to a place on the disk.

use rune_deflate::{compress_raw, crc32, decompress_raw_limit};

const LOCAL: u32 = 0x0403_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const END: u32 = 0x0605_4b50;
const END_SIZE: usize = 22;
/// The first of January 1980, because an archive should only depend on what is in it.
const DATE: u16 = 0x21;
/// Version 2.0 of the format, for what is made smaller.
const VERSION: u16 = 20;
/// The names are written in UTF-8.
const UTF_8: u16 = 1 << 11;
/// All of the files of one archive together are never longer than this.
const MOST: usize = 1 << 30;

const DAMAGED: &str = "it is damaged, or it is no ZIP";

/// A file in an archive: its name, with `/` between the parts, and what is in it.
pub type Entry = (String, Vec<u8>);

/// Makes an archive. A picture is as small as it gets already, so it is put in as it is.
pub fn write(files: &[Entry]) -> Result<Vec<u8>, String> {
    let too_large = || "it is too large for a ZIP".to_owned();
    let (mut out, mut list) = (Vec::new(), Vec::new());
    for (name, bytes) in files {
        let small = (!name.ends_with(".png")).then(|| compress_raw(bytes, 6));
        let small = small.filter(|small| small.len() < bytes.len());
        let (way, stored): (u16, &[u8]) = match &small {
            Some(small) => (8, small),
            None => (0, bytes),
        };
        let size = |it: usize| u32::try_from(it).map_err(|_| too_large());
        let at = size(out.len())?;
        let mut head = Vec::new();
        for it in [VERSION, UTF_8, way, 0, DATE] {
            head.extend(it.to_le_bytes());
        }
        for it in [crc32(bytes), size(stored.len())?, size(bytes.len())?] {
            head.extend(it.to_le_bytes());
        }
        head.extend(u16::try_from(name.len()).map_err(|_| too_large())?.to_le_bytes());
        head.extend(0_u16.to_le_bytes());
        out.extend(LOCAL.to_le_bytes());
        out.extend(&head);
        out.extend(name.as_bytes());
        out.extend(stored);
        list.extend(CENTRAL.to_le_bytes());
        list.extend(VERSION.to_le_bytes());
        list.extend(&head);
        // No remark, on the first disk, and nothing more to say of it.
        list.extend([0; 10]);
        list.extend(at.to_le_bytes());
        list.extend(name.as_bytes());
    }
    let count = u16::try_from(files.len()).map_err(|_| too_large())?;
    let [at, size] = [out.len(), list.len()].map(u32::try_from);
    out.extend(list);
    out.extend(END.to_le_bytes());
    out.extend([0; 4]);
    out.extend(count.to_le_bytes());
    out.extend(count.to_le_bytes());
    out.extend(size.map_err(|_| too_large())?.to_le_bytes());
    out.extend(at.map_err(|_| too_large())?.to_le_bytes());
    out.extend([0; 2]);
    Ok(out)
}

/// Whether some bytes begin as a ZIP does.
pub fn is_zip(bytes: &[u8]) -> bool {
    bytes.starts_with(&LOCAL.to_le_bytes())
}

fn short(bytes: &[u8], at: usize) -> Result<usize, String> {
    let it = bytes.get(at..at + 2).and_then(|it| it.try_into().ok()).ok_or(DAMAGED)?;
    Ok(usize::from(u16::from_le_bytes(it)))
}

fn long(bytes: &[u8], at: usize) -> Result<u32, String> {
    let it = bytes.get(at..at + 4).and_then(|it| it.try_into().ok()).ok_or(DAMAGED)?;
    Ok(u32::from_le_bytes(it))
}

/// The files in an archive.
pub fn read(bytes: &[u8]) -> Result<Vec<Entry>, String> {
    // It ends with where its list is, and a remark can come after that.
    let last = bytes.len().checked_sub(END_SIZE).ok_or(DAMAGED)?;
    let end = (last.saturating_sub(0xffff)..=last).rev();
    let end = end.into_iter().find(|at| long(bytes, *at) == Ok(END)).ok_or(DAMAGED)?;
    let count = short(bytes, end + 10)?;
    let mut at = long(bytes, end + 16)? as usize;
    let (mut files, mut left) = (Vec::new(), MOST);
    for _ in 0..count {
        if long(bytes, at)? != CENTRAL {
            return Err(DAMAGED.to_owned());
        }
        let (way, sum) = (short(bytes, at + 10)?, long(bytes, at + 16)?);
        let (stored, size) = (long(bytes, at + 20)? as usize, long(bytes, at + 24)? as usize);
        let name = short(bytes, at + 28)?;
        let after = name + short(bytes, at + 30)? + short(bytes, at + 32)?;
        let from = long(bytes, at + 42)? as usize;
        let name = bytes.get(at + 46..at + 46 + name).ok_or(DAMAGED)?;
        let name = String::from_utf8_lossy(name).into_owned();
        at += 46 + after;
        if name.ends_with('/') {
            continue;
        }
        if long(bytes, from)? != LOCAL {
            return Err(DAMAGED.to_owned());
        }
        // What is said here of the length of the names can be another than in the list.
        let from = from + 30 + short(bytes, from + 26)? + short(bytes, from + 28)?;
        let to = from.checked_add(stored).ok_or(DAMAGED)?;
        let inside = bytes.get(from..to).ok_or(DAMAGED)?;
        left = left.checked_sub(size).ok_or("there is too much in it")?;
        let inside = match way {
            0 => inside.to_vec(),
            8 => decompress_raw_limit(inside, size).map_err(|_| DAMAGED)?,
            _ => return Err(format!("`{name}` is packed in a way that can't be read")),
        };
        if inside.len() != size || crc32(&inside) != sum {
            return Err(DAMAGED.to_owned());
        }
        files.push((name, inside));
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files() -> Vec<Entry> {
        let long = "the same again ".repeat(40).into_bytes();
        vec![("a.json".into(), long), ("cels/é.png".into(), vec![0; 90]), ("b".into(), vec![])]
    }

    #[test]
    fn what_goes_in_comes_out() {
        let zip = write(&files()).unwrap();
        assert!(is_zip(&zip));
        assert_eq!(read(&zip).unwrap(), files());
        assert!(zip.len() < 700, "what can be made smaller is: {}", zip.len());
        assert_eq!(zip, write(&files()).unwrap());
        let mut remarked = zip.clone();
        remarked.extend(b"a remark");
        assert_eq!(read(&remarked).unwrap(), files());
    }

    #[test]
    fn what_is_damaged_is_refused_and_never_stops_the_program() {
        let zip = write(&files()).unwrap();
        for size in 0..zip.len() {
            assert!(read(&zip[..size]).is_err());
        }
        for at in 0..zip.len() {
            let mut other = zip.clone();
            other[at] ^= 0x55;
            _ = read(&other);
        }
        assert!(read(b"no archive at all, but long enough to be one").is_err());
    }
}
