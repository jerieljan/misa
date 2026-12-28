use std::{env, fs, io, path::PathBuf};

fn main() {
    // Artwork stays local. A fresh checkout builds the same slides with text fallbacks.
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=../themes");
    for name in ["church.jpg", "chapel.jpg", "products.jpg", "poster.jpg"] {
        let bytes = match fs::read(format!("../themes/service/{name}")) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(e) => panic!("Cannot read {name}: {e}"),
        };
        fs::write(out.join(name), bytes).unwrap();
    }
}
