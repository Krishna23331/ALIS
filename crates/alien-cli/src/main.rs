use deb_reader::archive::read_ar_members;
use deb_reader::compression::decompress_control_member_to;

use std::fs::{self, File};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {

    let package_path = match std::env::args().nth(1) {

        Some(path) => path,

        None => {
            eprintln!("Usage: alien-cli <package.deb>");
            return Ok(());
        }
    };

    println!("ALIS - DEB Package Inspector");

    // Read the AR archive.
    let members = read_ar_members(&package_path)?;

    println!("\n=== AR MEMBERS ===");

    for member in &members {
        println!("{} ({} bytes)", member.name, member.size);
    }

    // Find control.tar.
    let control_member = members.iter().find(|member| {
        member.name == "control.tar"
            || member.name.starts_with("control.tar.")
    });

    let control_member = match control_member {

        Some(member) => member,

        None => {
            eprintln!("Control archive not found.");
            return Ok(());
        }
    };

    println!("\n=== COMPRESSION ===");

    println!("Member: {}", control_member.name);

    // Prepare output directory.
    fs::create_dir_all("alis-work")?;

    let output_path = "alis-work/control.tar";

    let mut output = File::create(output_path)?;

    // Decompress the selected archive.
    let result = decompress_control_member_to(
        &package_path,
        control_member,
        &mut output,
    );

    drop(output);

    match result {

        Ok(size) => {

            println!("[PASS] Decompression successful");
            println!("Decompressed size: {} bytes", size);
            println!("Output: {}", output_path);
        }

        Err(error) => {

            let _ = fs::remove_file(output_path);

            eprintln!("[FAIL] {}", error);
        }
    }

    Ok(())
}
