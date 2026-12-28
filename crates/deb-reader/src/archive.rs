use std::fs::File;
use std::io::{self, Read};

const AR_MAGIC: &[u8; 8] = b"!<arch>\n";

pub fn check_ar_magic(path: &str) -> io::Result<()> {

    // Open the package file
    let mut file = File::open(path)?;

    // Allocate an 8-byte buffer
    let mut magic = [0u8; 8];

    // Read exactly 8 bytes
    file.read_exact(&mut magic)?;

    // Compare the signature
    if &magic != AR_MAGIC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid AR archive signature",
        ));
    }

    Ok(())
}