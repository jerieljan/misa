use std::{fs, path::Path};

mod sha256;
use sha256::Sha256;

fn main() {
    println!("cargo:rerun-if-changed=sha256.rs");
    println!("cargo:rerun-if-changed=Cargo.lock");
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=../themes/AlloVariable.ttf");
    println!("cargo:rerun-if-changed=../themes/SourceSerif4.ttf");
    println!("cargo:rerun-if-changed=../themes/Bitter.ttf");
    println!("cargo:rerun-if-changed=../themes/LexendDeca.ttf");
    println!("cargo:rerun-if-changed=../themes/inter-latin.woff2");

    let mut sources: Vec<String> = fs::read_dir("src")
        .expect("Cannot read native/src")
        .filter_map(|entry| {
            let name = entry.ok()?.file_name().into_string().ok()?;
            name.ends_with(".rs").then(|| format!("src/{name}"))
        })
        .collect();
    sources.sort();

    let mut hasher = Sha256::new();
    let mut files = vec!["Cargo.lock".to_string()];
    files.extend(sources);
    files.extend([
        "../themes/AlloVariable.ttf".to_string(),
        "../themes/SourceSerif4.ttf".to_string(),
        "../themes/Bitter.ttf".to_string(),
        "../themes/LexendDeca.ttf".to_string(),
        "../themes/inter-latin.woff2".to_string(),
    ]);
    for file in files {
        let bytes =
            fs::read(Path::new(&file)).unwrap_or_else(|e| panic!("Cannot read {file}: {e}"));
        hasher.update(&bytes);
    }
    println!("cargo:rustc-env=MISA_ENGINE_HASH={}", hasher.finish_hex());
}
