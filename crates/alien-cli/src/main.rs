use deb_reader::archive::{
    copy_member_to,
    read_ar_members,
};

use std::error::Error;
use std::fs::{self, File};

fn main() -> Result<(), Box<dyn Error>> {

    let package_path = match std::env::args().nth(1) {

        Some(path) => path,

        None => {
            eprintln!("Usage: alien-cli <package.deb>");
            return Ok(());
        }
    };

    println!("ALIS - DEB Package Inspector");

    let members = match read_ar_members(&package_path) {

        Ok(members) => members,

        Err(error) => {
            eprintln!("[FAIL] {}", error);
            return Ok(());
        }
    };

    println!("\n=== AR MEMBERS ===");

    for (index, member) in members.iter().enumerate() {

        println!(
            "{}. {} ({} bytes)",
            index + 1,
            member.name,
            member.size
        );
    }

    // Find the control archive.
    let control_member = members.iter().find(|member| {
        member.name == "control.tar"
            || member.name.starts_with("control.tar.")
    });

    match control_member {

        Some(member) => {

            fs::create_dir_all("alis-work")?;

            let mut output = File::create(
                "alis-work/control.archive"
            )?;

            let copied = copy_member_to(
                &package_path,
                member,
                &mut output,
            )?;

            println!("\n=== CONTROL ARCHIVE EXTRACTION ===");

            println!("[PASS] Member: {}", member.name);
            println!("[PASS] Bytes copied: {}", copied);
            println!("[PASS] Output: alis-work/control.archive");
        }

        None => {
            println!("[WARN] Control archive not found.");
        }
    }

    Ok(())
}