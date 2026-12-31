//! What the first launch after a Roblox update spends unpacking the APK.
//!
//! Ignored by default for the same reason as `apk_read_cost`: it needs a real
//! Roblox APK and Vanta ships none.
//!
//! ```text
//! VANTA_BENCH_APK=/path/to/base.apk \
//!   cargo test --release -p vanta-runtime --test apk_extract_cost -- --ignored --nocapture
//! ```
//!
//! It drives `asset::extract_to`, the call `vanta-run` makes, into an empty
//! directory each round. The digest at the end is over every path and every
//! byte written, so two builds can be shown to have produced the same tree
//! rather than merely to have finished.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::Instant;

use vanta_runtime::android::asset;

fn files(dir: &Path, into: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("readable").flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, into);
        } else {
            into.push(path);
        }
    }
}

#[test]
#[ignore = "needs a real Roblox APK in VANTA_BENCH_APK"]
fn unpacking_every_asset() {
    let apk = std::env::var_os("VANTA_BENCH_APK").expect("set VANTA_BENCH_APK to a Roblox APK");
    asset::set_apk(Path::new(&apk)).expect("set_apk");
    let dir = std::env::temp_dir().join(format!("vanta-extract-cost-{}", std::process::id()));

    let mut rounds = Vec::new();
    for _ in 0..7 {
        let _ = std::fs::remove_dir_all(&dir);
        let started = Instant::now();
        asset::extract_to(&dir).expect("extract_to");
        rounds.push(started.elapsed());
    }

    let mut written = Vec::new();
    files(&dir, &mut written);
    written.retain(|p| p.parent() != Some(&dir) || !p.file_name().unwrap().to_string_lossy().starts_with('.'));
    written.sort();
    let mut h = DefaultHasher::new();
    for path in &written {
        path.strip_prefix(&dir).unwrap().hash(&mut h);
        std::fs::read(path).expect("readable").hash(&mut h);
    }
    let _ = std::fs::remove_dir_all(&dir);

    rounds.sort();
    println!(
        "apk-extract-cost: {} files, tree {:016x}\n\
         apk-extract-cost:   median {:?}  (min {:?}, max {:?})",
        written.len(),
        h.finish(),
        rounds[rounds.len() / 2],
        rounds[0],
        rounds[rounds.len() - 1],
    );
}
