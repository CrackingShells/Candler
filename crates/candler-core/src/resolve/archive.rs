//! A tar archive read into files: the regular files below a scope, with their executable bit. The
//! one reader of the output of `git archive`, for the extraction of a reference.

/// The size of a tar block.
const BLOCK: usize = 512;

/// The regular files of a tar `archive` below `scope` (a directory path ending in `/`), as the
/// path inside `scope`, the contents and the executable bit.
///
/// The reader takes ustar and pax headers and GNU long names, and skips directories and the pax
/// global header.
///
/// # Errors
/// The reason, as text, when an entry is a link, a device or a FIFO, when a path is
/// absolute, empty or lies outside `scope`, or when the archive is cut short.
pub(super) fn unpack(archive: &[u8], scope: &str) -> Result<Vec<(String, Vec<u8>, bool)>, String> {
    let cut = || "the archive is cut short".to_owned(); // BORROW: .to_owned() makes the owned text
    let mut files: Vec<(String, Vec<u8>, bool)> = Vec::new();
    let mut at = 0_usize;
    let mut long_path: Option<String> = None;
    loop {
        let rest = archive.get(at..).unwrap_or_default();
        if rest.is_empty() {
            break;
        }
        let header = rest.get(..BLOCK).ok_or_else(cut)?;
        if header.iter().all(|b| *b == 0) {
            break;
        }
        let size = octal(span(header, 124..136))?;
        let kind = header.get(156).copied().unwrap_or(0);
        let data_end = BLOCK.checked_add(size).ok_or_else(cut)?;
        let data = rest.get(BLOCK..data_end).ok_or_else(cut)?;
        let padded = data_end
            .div_ceil(BLOCK)
            .checked_mul(BLOCK)
            .ok_or_else(cut)?;
        at = at.checked_add(padded).ok_or_else(cut)?;
        match kind {
            b'g' | b'5' => {}
            b'x' => {
                for (key, value) in pax_records(data)? {
                    // BORROW: explicit .as_str()
                    match key.as_str() {
                        "path" => long_path = Some(value),
                        "linkpath" => {
                            return Err("an entry is a link".to_owned()); // BORROW: .to_owned() makes the owned text
                        }
                        _ => {}
                    }
                }
            }
            b'L' => {
                let long = std::str::from_utf8(text_field(data))
                    .map_err(|_| "a long name is not text".to_owned())?; // BORROW: .to_owned() makes the owned text
                long_path = Some(long.to_owned()); // BORROW: .to_owned() makes the owned text
            }
            b'0' | 0 => {
                let path = match long_path.take() {
                    Some(path) => path,
                    None => entry_path(header)?,
                };
                let Some(inside) = path.strip_prefix(scope) else {
                    return Err(format!(
                        "the entry `{path}` lies outside `{}`",
                        scope.trim_end_matches('/')
                    ));
                };
                let mode = octal(span(header, 100..108))?;
                // BORROW: .to_vec() copies the file out of the archive
                files.push((inside.to_owned(), data.to_vec(), mode & 0o111 != 0)); // BORROW: owned path for the entry
            }
            other => {
                return Err(format!(
                    "an entry has the type flag {other} (a link, device or FIFO)"
                ));
            }
        }
    }
    Ok(files)
}

/// The text of a header field up to its first NUL.
fn text_field(bytes: &[u8]) -> &[u8] {
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    bytes.get(..end).unwrap_or_default()
}

/// The octal number a header field holds.
fn octal(bytes: &[u8]) -> Result<usize, String> {
    let text = std::str::from_utf8(text_field(bytes))
        .map_err(|_| "a tar number is not text".to_owned())?; // BORROW: .to_owned() makes the owned text
    usize::from_str_radix(text.trim(), 8)
        .map_err(|_| format!("a tar number is not octal: `{text}`"))
}

/// The bytes `range` of `header`.
fn span(header: &[u8], range: std::ops::Range<usize>) -> &[u8] {
    header.get(range).unwrap_or_default()
}

/// The `path` and `linkpath` records of a pax extended header.
fn pax_records(data: &[u8]) -> Result<Vec<(String, String)>, String> {
    let bad = || "a pax header is malformed".to_owned(); // BORROW: .to_owned() makes the owned text
    let mut records = Vec::new();
    let mut rest = data;
    while !rest.is_empty() {
        let space = rest.iter().position(|b| *b == b' ').ok_or_else(bad)?;
        let length: usize = std::str::from_utf8(rest.get(..space).unwrap_or_default())
            .ok()
            .and_then(|text| text.parse().ok())
            .ok_or_else(bad)?;
        let record = rest.get(..length).ok_or_else(bad)?;
        let body = record.get(space.saturating_add(1)..).ok_or_else(bad)?;
        let body = std::str::from_utf8(body).map_err(|_| bad())?;
        let (key, value) = body
            .trim_end_matches('\n')
            .split_once('=')
            .ok_or_else(bad)?;
        // BORROW: .to_owned() makes the owned strings the list keeps
        records.push((key.to_owned(), value.to_owned()));
        rest = rest.get(length..).unwrap_or_default();
    }
    Ok(records)
}

/// The path of the entry a ustar `header` describes: the prefix, a `/` and the name.
fn entry_path(header: &[u8]) -> Result<String, String> {
    let text = |bytes| {
        std::str::from_utf8(text_field(bytes)).map_err(|_| "a path is not text".to_owned()) // BORROW: .to_owned() makes the owned text
    };
    let name = text(span(header, 0..100))?;
    let ustar = span(header, 257..262) == b"ustar";
    let prefix = if ustar {
        text(span(header, 345..500))?
    } else {
        ""
    };
    Ok(if prefix.is_empty() {
        name.to_owned() // BORROW: .to_owned() makes the owned text
    } else {
        format!("{prefix}/{name}")
    })
}
