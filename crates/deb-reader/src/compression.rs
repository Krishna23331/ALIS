use std::io;
use std::fs::File;
use std::io::{Read , Seek , SeekFrom, Write};

use crate::archive::ArMember;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression{
    None,
    Gzip,
    Xz,
    Zstd,
}

impl Compression {
    pub fn from_member_name(name :&str) -> io::Result<Self>{
        match name {
            "control.tar" =>Ok(Compression::None),
            "control.tar.gr" =>Ok(Compression::Gzip),
            "control.tar.xz" =>Ok(Compression::Xz),
            "control.tar.zst" =>Ok(Compression::Zstd),

            _ => Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("Unsupported control archive : {}" , name)
        )),
        }
        
    } 
}

const MAX_CONTROL_TAR_SIZE: u64 = 64 * 1024 * 1024;

// XZ decoder memory limit: 256 MiB, expressed in KiB.
const XZ_MEMORY_LIMIT_KIB: u32 = 256 * 1024;

pub fn decompress_control_member_to<W: Write>(
    archive_path: &str,
    member: &ArMember,
    output: &mut W,
) -> io::Result<u64> {

    // STEP 1: Determine compression.
    let compression =
        Compression::from_member_name(&member.name)?;

    // STEP 2: Open the original DEB.
    let mut archive = File::open(archive_path)?;

    let archive_size = archive.metadata()?.len();

    // STEP 3: Validate the member boundary.
    let member_end = member
        .data_offset
        .checked_add(member.size)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Member size overflow",
            )
        })?;

    if member_end > archive_size {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Member extends beyond archive",
        ));
    }

    // STEP 4: Seek to the member data.
    archive.seek(SeekFrom::Start(member.data_offset))?;

    // Read only the selected AR member.
    let limited_input = archive.take(member.size);

    // STEP 5: Create the appropriate decompressor.
    let decoder: Box<dyn Read> = match compression {

        Compression::None => {
            Box::new(limited_input)
        }

        Compression::Gzip => {
            Box::new(flate2::read::MultiGzDecoder::new(
                limited_input
            ))
        }

        Compression::Xz => {
            Box::new(
                lzma_rust2::XzReader::new_mem_limit(
                    limited_input,
                    true,
                    XZ_MEMORY_LIMIT_KIB,
                )
            )
        }

        Compression::Zstd => {
            Box::new(
                zstd::stream::read::Decoder::new(
                    limited_input
                )?
            )
        }
    };

    // STEP 6: Prevent unlimited decompressed output.
    let mut limited_output =
        decoder.take(MAX_CONTROL_TAR_SIZE + 1);

    let decompressed_size =
        std::io::copy(&mut limited_output, output)?;

    if decompressed_size > MAX_CONTROL_TAR_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Control archive exceeds decompressed size limit",
        ));
    }

    Ok(decompressed_size)
}
