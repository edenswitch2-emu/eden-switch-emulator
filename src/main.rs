use std::env;
use std::fs::File;
use std::io::Read;

fn main() {
    let path = match env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("Usage: pfs0-check <dump.nsp>");
            std::process::exit(2);
        }
    };
    let mut f = File::open(&path).unwrap_or_else(|e| {
        eprintln!("Failed to open {}: {}", path, e);
        std::process::exit(1);
    });
    let mut hdr = [0u8; 16];
    if f.read_exact(&mut hdr).is_err() || &hdr[0..4] != b"PFS0" {
        eprintln!("Invalid PFS0 magic in {}", path);
        std::process::exit(1);
    }
    let count = u32::from_le_bytes(hdr[4..8].try_into().unwrap());
    let str_table = u32::from_le_bytes(hdr[8..12].try_into().unwrap());
    println!("OK PFS0 container: {} entries, string_table={} bytes", count, str_table);
}
