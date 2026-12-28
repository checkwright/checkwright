// spec: delegation-kit/SPEC.md §A caller-given workspace — a gzip file read through: each RFC 1952
// member's header and trailer checked here, its deflate stream inflated by miniz_oxide, under the caller's cap
use miniz_oxide::inflate::core::{decompress, inflate_flags, DecompressorOxide};
use miniz_oxide::inflate::TINFLStatus;

pub const MAGIC: &[u8] = b"\x1f\x8b";

// spec: delegation-kit/SPEC.md §A caller-given workspace — the compressed formats the scan cannot
// read, by their leading bytes; bzip2's names its block size, a digit
const FORMATS: &[(&str, &[u8])] = &[
    ("gzip", MAGIC),
    ("zip", b"PK\x03\x04"),
    ("zip", b"PK\x05\x06"),
    ("zip", b"PK\x07\x08"),
    ("bzip2", b"BZh"),
    ("xz", b"\xfd7zXZ\x00"),
    ("zstd", b"\x28\xb5\x2f\xfd"),
    ("7z", b"7z\xbc\xaf\x27\x1c"),
    ("lzip", b"LZIP"),
    ("lz4", b"\x04\x22\x4d\x18"),
    ("lz4", b"\x02\x21\x4c\x18"),
    ("rar", b"Rar!\x1a\x07"),
];

pub fn format(bytes: &[u8]) -> Option<&'static str> {
    FORMATS
        .iter()
        .find(|(f, m)| bytes.starts_with(m) && (*f != "bzip2" || bytes.get(3).is_some_and(|d| d.is_ascii_digit() && *d != b'0')))
        .map(|(f, _)| *f)
        .or_else(|| lzma(bytes).then_some("lzma"))
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — a raw .lzma stream carries no magic, so its
// 13-byte header is read: behind the default properties byte a dictionary size encoders write and any
// declared size; behind another valid one the narrower form that few ordinary files open with
fn lzma(b: &[u8]) -> bool {
    let Some(h) = b.get(..13) else { return false };
    let dict = u32::from_le_bytes([h[1], h[2], h[3], h[4]]);
    let size = h[5..].iter().rev().fold(0u64, |n, b| (n << 8) | u64::from(*b));
    let mib = dict % (1 << 20) == 0;
    if h[0] == 0x5d {
        let halved = dict % 3 == 0 && (dict / 3).is_power_of_two();
        return mib || dict == u32::MAX || (dict >= 0x1000 && (dict.is_power_of_two() || halved));
    }
    let bounded = size == u64::MAX || size < 1 << 38;
    h[0] < 9 * 5 * 5 && mib && dict > 0 && dict <= 1536 << 20 && bounded && b.get(13) == Some(&0)
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — the CRC-32 of RFC 1952 section 8 that a
// member's trailer and header CRC carry: polynomial 0xEDB88320, reflected, its table built at
// compile time
const TABLE: [u32; 256] = table();

const fn table() -> [u32; 256] {
    let mut t = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        t[i] = c;
        i += 1;
    }
    t
}

pub fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |c, b| TABLE[((c ^ u32::from(*b)) & 0xff) as usize] ^ (c >> 8))
}

const TRUNCATED: &str = "truncated";
const CORRUPT: &str = "corrupt";
const OVER: &str = "over DELEGATION_KIT_FOREIGN_OUTBOUND_INFLATE_MIB";

fn le16(b: &[u8], at: usize) -> Result<usize, &'static str> {
    b.get(at..at + 2).map(|s| usize::from(u16::from_le_bytes([s[0], s[1]]))).ok_or(TRUNCATED)
}

fn le32(b: &[u8], at: usize) -> Result<u32, &'static str> {
    b.get(at..at + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])).ok_or(TRUNCATED)
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — a member header's length (RFC 1952
// section 2.3): deflate the one method, no reserved flag bit, and a header CRC, where one is
// carried, over every header byte before it
fn header(b: &[u8]) -> Result<usize, &'static str> {
    if b.len() < 10 {
        return Err(TRUNCATED);
    }
    if b[2] != 8 {
        return Err(CORRUPT);
    }
    let flags = b[3];
    if flags & 0xe0 != 0 {
        return Err("reserved flags");
    }
    let mut at = 10;
    if flags & 0x04 != 0 {
        at += 2 + le16(b, at)?;
    }
    for field in [0x08, 0x10] {
        if flags & field != 0 {
            let rest = b.get(at..).ok_or(TRUNCATED)?;
            at += 1 + rest.iter().position(|c| *c == 0).ok_or(TRUNCATED)?;
        }
    }
    if flags & 0x02 != 0 {
        let carried = le16(b, at)?;
        if crc32(&b[..at]) & 0xffff != carried as u32 {
            return Err("header CRC mismatch");
        }
        at += 2;
    }
    if at > b.len() {
        return Err(TRUNCATED);
    }
    Ok(at)
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — one RFC 1952 member: its header, its
// deflate stream inflated into `out` past earlier members' output, never reaching back into it, and
// its trailer's CRC-32 and size; the bytes it spans
fn member(b: &[u8], out: &mut Vec<u8>, cap: usize) -> Result<usize, &'static str> {
    let mut at = header(b)?;
    let start = out.len();
    let mut pos = 0;
    let mut r = Box::<DecompressorOxide>::default();
    let grown = |out: &mut Vec<u8>, pos: usize| out.resize(out.len().saturating_add(pos.max(1 << 15)).min(cap), 0);
    if out.len() < cap {
        grown(out, pos);
    }
    loop {
        let (status, used, wrote) = decompress(&mut r, &b[at..], &mut out[start..], pos, inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF);
        at += used;
        pos += wrote;
        match status {
            TINFLStatus::Done => break,
            TINFLStatus::HasMoreOutput if out.len() >= cap => return Err(OVER),
            TINFLStatus::HasMoreOutput => grown(out, pos),
            TINFLStatus::NeedsMoreInput | TINFLStatus::FailedCannotMakeProgress => return Err(TRUNCATED),
            _ => return Err(CORRUPT),
        }
    }
    out.truncate(start + pos);
    if crc32(&out[start..]) != le32(b, at)? {
        return Err("CRC-32 mismatch");
    }
    if pos as u32 != le32(b, at + 4)? {
        return Err("size mismatch");
    }
    Ok(at + 8)
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — every member in turn, then nothing: a
// stream's whole output, every member counted under `cap`, or why it is a hit
pub fn inflate(b: &[u8], cap: usize) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::new();
    let mut at = 0;
    loop {
        at += member(&b[at..], &mut out, cap)?;
        if at == b.len() {
            return Ok(out);
        }
        if !b[at..].starts_with(MAGIC) {
            return Err("trailing bytes");
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    // spec: delegation-kit/SPEC.md §Testing — streams `gzip -n` wrote: "one\nsee acmecorp here\n",
    // "second\n", the first with its name stored, the empty input, and "PK\x03\x04zip body\n"
    pub(crate) const ACME: &[u8] = b"\x1f\x8b\x08\x00\x00\x00\x00\x00\x00\x03\xcb\xcf\x4b\xe5\x2a\x4e\x4d\x55\x48\x4c\xce\x4d\x4d\xce\x2f\x2a\x50\xc8\x48\x2d\x4a\xe5\x02\x00\x36\x17\xd9\x13\x16\x00\x00\x00";
    const SECOND: &[u8] = b"\x1f\x8b\x08\x00\x00\x00\x00\x00\x00\x03\x2b\x4e\x4d\xce\xcf\x4b\xe1\x02\x00\x7e\xc0\x0f\x06\x07\x00\x00\x00";
    const NAMED: &[u8] = b"\x1f\x8b\x08\x08\xf2\x68\x27\x6b\x00\x03\x61\x2e\x74\x78\x74\x00\xcb\xcf\x4b\xe5\x2a\x4e\x4d\x55\x48\x4c\xce\x4d\x4d\xce\x2f\x2a\x50\xc8\x48\x2d\x4a\xe5\x02\x00\x36\x17\xd9\x13\x16\x00\x00\x00";
    const EMPTY: &[u8] = b"\x1f\x8b\x08\x00\x00\x00\x00\x00\x00\x03\x03\x00\x00\x00\x00\x00\x00\x00\x00\x00";
    pub(crate) const ZIPPED: &[u8] = b"\x1f\x8b\x08\x00\x00\x00\x00\x00\x00\x03\x0b\xf0\x66\x66\xa9\xca\x2c\x50\x48\xca\x4f\xa9\xe4\x02\x00\x95\x08\xaa\x47\x0d\x00\x00\x00";

    pub(crate) const CAP: usize = 1 << 10;

    fn joined(parts: &[&[u8]]) -> Vec<u8> {
        parts.concat()
    }

    fn read(b: &[u8]) -> Result<Vec<u8>, &'static str> {
        inflate(b, CAP)
    }

    // spec: delegation-kit/SPEC.md §Testing — the CRC-32 check value, and the trailer value gzip wrote
    #[test]
    fn the_crc32_is_the_one_gzip_writes() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"one\nsee acmecorp here\n"), 0x13d9_1736);
    }

    // spec: delegation-kit/SPEC.md §A caller-given workspace — a member reads through with or without
    // a stored name, members concatenate, and an empty member yields nothing
    #[test]
    fn every_member_gzip_wrote_reads_through() {
        assert_eq!(read(ACME).expect("one member"), b"one\nsee acmecorp here\n");
        assert_eq!(read(NAMED).expect("a stored name"), b"one\nsee acmecorp here\n");
        assert_eq!(read(EMPTY).expect("an empty member"), b"");
        assert_eq!(read(&joined(&[ACME, EMPTY, SECOND])).expect("three members"), b"one\nsee acmecorp here\nsecond\n");
        assert_eq!(read(ZIPPED).map(|s| format(&s)), Ok(Some("zip")));
    }

    // spec: delegation-kit/SPEC.md §A caller-given workspace — a header with a reserved flag bit or a
    // header CRC that does not match is a hit, and one that matches reads through
    #[test]
    fn a_header_is_held_to_its_flags_and_its_crc() {
        let mut reserved = ACME.to_vec();
        reserved[3] = 0x20;
        assert_eq!(read(&reserved), Err("reserved flags"));
        let mut method = ACME.to_vec();
        method[2] = 7;
        assert_eq!(read(&method), Err("corrupt"));
        let mut crced = ACME[..10].to_vec();
        crced[3] = 0x02;
        let sum = (crc32(&crced) & 0xffff) as u16;
        let good = joined(&[&crced, &sum.to_le_bytes(), &ACME[10..]]);
        assert_eq!(read(&good).expect("a matching header CRC"), b"one\nsee acmecorp here\n");
        let bad = joined(&[&crced, &(sum ^ 1).to_le_bytes(), &ACME[10..]]);
        assert_eq!(read(&bad), Err("header CRC mismatch"));
    }

    // spec: delegation-kit/SPEC.md §A caller-given workspace — a corrupt or truncated stream, a
    // trailer that disagrees and bytes past the last member each name their why
    #[test]
    fn a_stream_that_does_not_read_through_names_why() {
        let mut corrupt = ACME.to_vec();
        corrupt[10] = 0xff;
        assert_eq!(read(&corrupt), Err("corrupt"));
        for cut in [5, 12, ACME.len() - 9, ACME.len() - 1] {
            assert_eq!(read(&ACME[..cut]), Err("truncated"), "cut at {}", cut);
        }
        let mut crc = ACME.to_vec();
        crc[ACME.len() - 8] ^= 1;
        assert_eq!(read(&crc), Err("CRC-32 mismatch"));
        let mut size = ACME.to_vec();
        size[ACME.len() - 4] ^= 1;
        assert_eq!(read(&size), Err("size mismatch"));
        assert_eq!(read(&joined(&[ACME, b"\0"])), Err("trailing bytes"));
        assert_eq!(read(&joined(&[ACME, b"\x1f"])), Err("trailing bytes"));
        assert_eq!(read(&joined(&[ACME, b"\x1f\x8b"])), Err("truncated"));
    }

    // spec: delegation-kit/SPEC.md §A caller-given workspace — a stream exactly at the caller's cap
    // reads through and one a byte over it is a hit, over one member and over the sum of two
    #[test]
    fn the_cap_counts_every_member_and_admits_its_own_size() {
        assert_eq!(inflate(ACME, 22).expect("exactly the cap"), b"one\nsee acmecorp here\n");
        assert_eq!(inflate(ACME, 21), Err(OVER));
        let two = joined(&[ACME, SECOND]);
        assert_eq!(inflate(&two, 29).expect("exactly the cap over two"), b"one\nsee acmecorp here\nsecond\n");
        assert_eq!(inflate(&two, 28), Err(OVER));
        assert_eq!(inflate(&two, 22), Err(OVER));
        assert_eq!(inflate(&joined(&[ACME, EMPTY]), 22).expect("an empty member at the cap"), b"one\nsee acmecorp here\n");
    }

    // spec: delegation-kit/SPEC.md §A caller-given workspace — each format the scan cannot read is
    // named by its leading bytes, and text that merely starts alike is none
    #[test]
    fn a_compressed_format_is_named_by_its_leading_bytes() {
        let cases: &[(&[u8], Option<&str>)] = &[
            (b"\x1f\x8brest", Some("gzip")),
            (b"PK\x03\x04", Some("zip")),
            (b"PK\x05\x06", Some("zip")),
            (b"BZh91AY", Some("bzip2")),
            (b"BZh0", None),
            (b"BZhello", None),
            (b"\xfd7zXZ\x00\x00", Some("xz")),
            (b"\x28\xb5\x2f\xfd", Some("zstd")),
            (b"7z\xbc\xaf\x27\x1c", Some("7z")),
            (b"LZIP\x01", Some("lzip")),
            (b"\x04\x22\x4d\x18", Some("lz4")),
            (b"Rar!\x1a\x07\x01\x00", Some("rar")),
            (b"\x5d\x00\x00\x80\x00\xff\xff\xff\xff\xff\xff\xff\xff\x00", Some("lzma")),
            (b"\x5d\x00\x00\xc0\x00\x15\x00\x00\x00\x00\x00\x00\x00\x00", Some("lzma")),
            (b"\x5d\x00\x00\x80\x00\xff\xff", None),
            (b"\x5d\x00\x00\x81\x00\xff\xff\xff\xff\xff\xff\xff\xff", None),
            (b"\x5d\x00\x00\x80\x00aaaaaaaa", Some("lzma")),
            (b"\x5d\x00\x00\x50\x00\xff\xff\xff\xff\xff\xff\xff\xff\x00", Some("lzma")),
            (b"\x5d\x00\x00\xa0\x00\xff\xff\xff\xff\xff\xff\xff\xff\x00", Some("lzma")),
            (b"\x5d\x00\x00\x00\x00\xff\xff\xff\xff\xff\xff\xff\xff\x00", Some("lzma")),
            (b"\x5d\x00\x00\x40\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00", Some("lzma")),
            (b"\x5d\x00\x10\x00\x00\xff\xff\xff\xff\xff\xff\xff\xff\x00", Some("lzma")),
            (b"\x5d\x00\x08\x00\x00\xff\xff\xff\xff\xff\xff\xff\xff\x00", None),
            (b"\x5d\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\x00", Some("lzma")),
            (b"\x5d\x00\x00\x00\x00\xff\xff\xff\xff\xff\xff\xff", None),
            (b"\x5e\x00\x00\x50\x00\xff\xff\xff\xff\xff\xff\xff\xff\x00", Some("lzma")),
            (b"\x6c\x00\x00\x80\x00\x15\x00\x00\x00\x00\x00\x00\x00\x00", Some("lzma")),
            (b"\x03\x00\x00\x00\x60\xff\xff\xff\xff\xff\xff\xff\xff\x00", Some("lzma")),
            (b"\x03\x00\x00\x10\x60\xff\xff\xff\xff\xff\xff\xff\xff\x00", None),
            (b"\x5e\x00\x00\x00\x00\xff\xff\xff\xff\xff\xff\xff\xff\x00", None),
            (b"\x5e\x00\x00\x81\x00\xff\xff\xff\xff\xff\xff\xff\xff\x00", None),
            (b"\x5e\x00\x00\x80\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00", None),
            (b"\x5e\x00\x00\x80\x00\xff\xff\xff\xff\xff\xff\xff\xff\x01", None),
            (b"\x5e\x00\x00\x80\x00\xff\xff\xff\xff\xff\xff\xff\xff", None),
            (b"\xe1\x00\x00\x80\x00\xff\xff\xff\xff\xff\xff\xff\xff\x00", None),
            (b"], [1, 2], [3, 4]]", None),
            (b"PK is a word", None),
            (b"", None),
        ];
        for (bytes, want) in cases {
            assert_eq!(format(bytes), *want, "{:?}", bytes);
        }
    }
}
