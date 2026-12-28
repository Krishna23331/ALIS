use deb_reader::archive::read_ar_members;

fn main() {

    let package_path = match std::env::args().nth(1) {

        Some(path) => path,

        None => {
            eprintln!("Usage: alien-cli <package.deb>");
            return;
        }
    };

    println!("ALIS - DEB Package Inspector");

    match read_ar_members(&package_path) {

        Ok(members) => {

            println!("[PASS] AR archive structure parsed");

            println!("\n=== AR MEMBERS ===");

            for (index, member) in members.iter().enumerate() {

                println!(
                    "{}. {} ({} bytes)",
                    index + 1,
                    member.name,
                    member.size
                );
            }
        }

        Err(error) => {
            eprintln!("[FAIL] {}", error);
        }
    }
}