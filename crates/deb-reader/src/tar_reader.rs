use std::io::{self, Read};

const TAR_BLOCK_SIZE: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TarEntryType {
    RegularFile,
    HardLink,
    SymbolicLink,
    Directory,
    Other(u8),
}

#[derive(Debug)]
pub struct TarEntry {
    pub name: String,
    pub size: u64,
    pub mode: u32,
    pub entry_type: TarEntryType,
    pub data_offset: u64,
}

// Convert an ASCII octal field into a Rust integer.
fn parse_octal(field: &[u8], field_name: &str) -> io::Result<u64> {
    // Base-256 numeric fields are not implemented yet.
    if field.first().map_or(false, |byte| byte & 0x80 != 0) {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("Base-256 TAR field is unsupported: {}", field_name),
        ));
    }

    let start = field
        .iter()
        .position(|byte| *byte != 0 && *byte != b' ')
        .unwrap_or(field.len());

    let end = field
        .iter()
        .rposition(|byte| *byte != 0 && *byte != b' ')
        .map(|index| index + 1)
        .unwrap_or(start);

    if start == end {
        return Ok(0);
    }

    let mut value = 0u64;

    for &digit in &field[start..end] {
        if !(b'0'..=b'7').contains(&digit) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Invalid octal field: {}", field_name),
            ));
        }

        value = value
            .checked_mul(8)
            .and_then(|value| value.checked_add((digit - b'0') as u64))
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "TAR numeric field overflow")
            })?;
    }

    Ok(value)
}

// Convert a null-terminated TAR field into a String.
fn parse_string_field(field: &[u8], field_name: &str) -> io::Result<String> {
    let end = field
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(field.len());

    let value = std::str::from_utf8(&field[..end]).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Invalid UTF-8 in TAR {}", field_name),
        )
    })?;

    Ok(value.to_string())
}

// Validate the checksum of a TAR header.
fn verify_checksum(header: &[u8; TAR_BLOCK_SIZE]) -> io::Result<()> {
    let expected = parse_octal(&header[148..156], "checksum")?;

    let actual: u64 = header
        .iter()
        .enumerate()
        .map(|(index, byte)| {
            // Checksum bytes are treated as spaces.
            if (148..156).contains(&index) {
                b' ' as u64
            } else {
                *byte as u64
            }
        })
        .sum();

    if expected != actual {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "TAR checksum mismatch: expected {}, calculated {}",
                expected, actual
            ),
        ));
    }

    Ok(())
}

// Skip data without loading it all into memory.
fn skip_bytes<R: Read>(reader: &mut R, mut remaining: u64) -> io::Result<()> {
    let mut buffer = [0u8; 8192];

    while remaining > 0 {
        let chunk_size = remaining.min(buffer.len() as u64) as usize;

        reader.read_exact(&mut buffer[..chunk_size])?;

        remaining -= chunk_size as u64;
    }

    Ok(())
}

// Read TAR entries from a decompressed TAR stream.
pub fn read_tar_entries<R: Read>(reader: &mut R) -> io::Result<Vec<TarEntry>> {
    let mut entries = Vec::new();

    // Tracks our position inside the TAR archive.
    let mut offset = 0u64;

    loop {
        // Every TAR header occupies 512 bytes.
        let mut header = [0u8; TAR_BLOCK_SIZE];

        reader.read_exact(&mut header)?;

        offset = offset
            .checked_add(TAR_BLOCK_SIZE as u64)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "TAR offset overflow"))?;

        // Check for the end-of-archive marker.
        if header.iter().all(|byte| *byte == 0) {
            let mut second_block = [0u8; TAR_BLOCK_SIZE];

            reader.read_exact(&mut second_block)?;

            if !second_block.iter().all(|byte| *byte == 0) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid TAR end-of-archive marker",
                ));
            }

            break;
        }

        // Validate header integrity.
        verify_checksum(&header)?;

        // Read filename.
        let base_name = parse_string_field(&header[0..100], "filename")?;

        // USTAR supports a separate pathname prefix.
        let prefix = if &header[257..263] == b"ustar\0" {
            parse_string_field(&header[345..500], "prefix")?
        } else {
            String::new()
        };

        let name = if prefix.is_empty() {
            base_name
        } else {
            format!("{}/{}", prefix, base_name)
        };

        // Read permissions.
        let raw_mode = parse_octal(&header[100..108], "mode")?;

        let mode = u32::try_from(raw_mode)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "TAR mode exceeds u32"))?;

        // Read file size.
        let size = parse_octal(&header[124..136], "size")?;

        // Identify the entry type.
        let entry_type = match header[156] {
            0 | b'0' => TarEntryType::RegularFile,

            b'1' => TarEntryType::HardLink,

            b'2' => TarEntryType::SymbolicLink,

            b'5' => TarEntryType::Directory,

            other => TarEntryType::Other(other),
        };

        // File contents start immediately after the header.
        let data_offset = offset;

        // Store the entry information.
        entries.push(TarEntry {
            name,
            size,
            mode,
            entry_type,
            data_offset,
        });

        // TAR data is aligned to 512-byte boundaries.
        let padding = (512 - (size % 512)) % 512;

        let skip_size = size
            .checked_add(padding)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "TAR entry size overflow"))?;

        // Skip file content and its padding.
        skip_bytes(reader, skip_size)?;

        offset = offset
            .checked_add(skip_size)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "TAR offset overflow"))?;
    }

    Ok(entries)
}
