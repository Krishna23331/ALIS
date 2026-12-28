use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom , Write};

const AR_MAGIC: &[u8; 8] = b"!<arch>\n";
const AR_HEADER_SIZE: u64 = 60;

// Represents one file inside the AR archive.
#[derive(Debug)]
pub struct ArMember {
    pub name: String,
    pub size: u64,
    pub data_offset : u64,
}

// Read and parse all AR members.
pub fn read_ar_members(path: &str) -> io::Result<Vec<ArMember>> {

    // Open the package.
    let file = File::open(path)?;

    // Get the total package size.
    let file_len = file.metadata()?.len();

    let mut reader = BufReader::new(file);

    // STEP 1: Verify AR magic.
    let mut magic = [0u8; 8];

    reader.read_exact(&mut magic)?;

    if &magic != AR_MAGIC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid AR archive signature",
        ));
    }

    let mut members = Vec::new();

    // STEP 2: Read member headers.
    loop {

        let header_start = reader.stream_position()?;

        // Reached the end of the archive.
        if header_start == file_len {
            break;
        }

        // Check for an incomplete header.
        if file_len - header_start < AR_HEADER_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Incomplete AR member header",
            ));
        }

        let mut header = [0u8; 60];

        reader.read_exact(&mut header)?;

        // STEP 3: Validate header ending.
        if &header[58..60] != b"`\n" {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid AR header terminator",
            ));
        }

        // STEP 4: Extract member name.
        let raw_name = std::str::from_utf8(&header[0..16])
            .map_err(|_| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid AR member name",
                )
            })?
            .trim();

        // Preserve special AR member names.
        let name = match raw_name {
            "/" | "//" | "/SYM64/" => raw_name.to_string(),
            _ => raw_name.trim_end_matches('/').to_string(),
        };

        if name.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Empty AR member name",
            ));
        }

        // STEP 5: Extract member size.
        let size_text = std::str::from_utf8(&header[48..58])
            .map_err(|_| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid AR member size",
                )
            })?
            .trim();

        let size = size_text.parse::<u64>().map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Unable to parse AR member size",
            )
        })?;

        // STEP 6: Calculate next member position.
        let data_start = reader.stream_position()?;

        let next_member = data_start
            .checked_add(size)
            .and_then(|position| position.checked_add(size % 2))
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "AR member size overflow",
                )
            })?;

        // Ensure the member fits inside the package.
        if next_member > file_len {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "AR member extends beyond archive boundary",
            ));
        }

        // Store the member information.
        members.push(ArMember {
            name,
            size,
            data_offset : data_start,
        });

        // STEP 7: Skip member data.
        reader.seek(SeekFrom::Start(next_member))?;
    }

    Ok(members)
}

pub fn copy_member_to<W : Write>(
    archive_path : &str,
    member : &ArMember,
    output : &mut W,
)-> io::Result<u64>{
    //open the original DEB file.
    let mut archive = File::open(archive_path)?;

    //Get the original archive size.
    let archive_size = archive.metadata()?.len();

    // Calculate the end of the member.
    let member_end = member
        .data_offset
        .checked_add(member.size)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData, "Member Size Overflow",
            )
        })?;

    //make sure the member is inside the archive.
    if member_end > archive_size {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Member Extends Beyoud Archive",
        ));

    }

    //Move to the members data position.
    archive.seek(SeekFrom::Start(member.data_offset))?;

    //Limit reading to this member's size.
    let mut limited_reader = archive.take(member.size);

    // Copy the member data to the output.
    let copied = io::copy(&mut limited_reader , output)?;

    //Verify the expected number of bytes was copied.
    if copied != member.size {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Incomplete member data",
        ));
    } 

    Ok(copied)
}