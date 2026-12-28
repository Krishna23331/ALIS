use deb_reader::archive::check_ar_magic;

fn main() {

    let package_path = match std::env::args().nth(1) {

        Some(path) => path,

        None => {
            eprintln!("Usage: alien-cli <package.deb>");
            return;
        }
    };

    println!("ALIS - DEB Package Inspector");

    match check_ar_magic(&package_path) {

        Ok(()) => {
            println!("[PASS] Valid AR archive signature");
        }

        Err(error) => {
            eprintln!("[FAIL] {}", error);
        }
    }
}