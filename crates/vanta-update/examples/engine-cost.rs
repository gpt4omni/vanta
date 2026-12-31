//! Time taking the engine out of an APK and reading its version.
//!
//! `cargo run --release -p vanta-update --example engine-cost -- <split.apk>`
//!
//! Both happen on every install and update, between the download finishing and
//! Roblox starting. The hash is of the extracted engine, so two builds can be
//! shown to have written the same file and not only to have been timed.
use std::path::Path;
use std::time::Instant;

fn main() {
    let Some(apk) = std::env::args().nth(1) else {
        eprintln!("usage: engine-cost <apk holding libroblox.so>");
        std::process::exit(2);
    };
    let into = std::env::temp_dir().join(format!("vanta-engine-cost-{}", std::process::id()));
    let (mut extract, mut version) = (Vec::new(), Vec::new());
    let mut last = None;
    for _ in 0..7 {
        let _ = std::fs::remove_dir_all(&into);
        let at = Instant::now();
        let engine = vanta_update::apk::extract(Path::new(&apk), vanta_update::apk::LIBRARY_IN_APK, &into)
            .expect("the engine extracts");
        extract.push(at.elapsed());
        let at = Instant::now();
        let found = vanta_update::engine::version_of(&engine);
        version.push(at.elapsed());
        last = Some((engine, found));
    }
    let (engine, found) = last.expect("at least one round");
    let hash = vanta_update::Sha256Hash::of(&std::fs::read(&engine).expect("readable"));
    let _ = std::fs::remove_dir_all(&into);
    extract.sort();
    version.sort();
    println!("engine {found:?} {hash}");
    println!("  extract     median {:?}  (min {:?}, max {:?})", extract[3], extract[0], extract[6]);
    println!("  version_of  median {:?}  (min {:?}, max {:?})", version[3], version[0], version[6]);
}
