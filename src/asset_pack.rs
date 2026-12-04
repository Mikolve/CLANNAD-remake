//! macOS-only, read-only bundle resource pack.
use std::{fs::File, path::PathBuf, sync::OnceLock};

include!(concat!(env!("OUT_DIR"), "/asset_pack_size.rs"));
static PACK: OnceLock<memmap2::Mmap> = OnceLock::new();

fn pack_path() -> PathBuf {
    let exe = std::env::current_exe().expect("locate CLANNAD executable");
    if let Some(bin) = exe.parent() {
        if bin.file_name().and_then(|n| n.to_str()) == Some("MacOS") {
            if let Some(contents) = bin.parent() {
                return contents.join("Resources/clannad-assets.pack");
            }
        }
    }
    // Development builds outside an app bundle use the build-script output.
    PathBuf::from(env!("OUT_DIR")).join("clannad-assets.pack")
}

pub fn bytes(offset: usize, length: usize) -> &'static [u8] {
    let pack = PACK.get_or_init(|| {
        let path = pack_path();
        let file = File::open(&path).unwrap_or_else(|e| {
            panic!("Cannot open CLANNAD resource pack {}: {e}", path.display())
        });
        assert_eq!(file.metadata().expect("asset pack metadata").len(), PACK_LEN as u64,
            "Resource pack is incomplete or does not match this build");
        // SAFETY: The pack is an immutable application resource; never edit or
        // truncate it while CLANNAD is running. Packaging marks it read-only.
        let map = unsafe { memmap2::MmapOptions::new().map(&file) }
            .expect("map CLANNAD resource pack");
        assert_eq!(map.len(), PACK_LEN, "resource pack size mismatch");
        map
    });
    let end = offset.checked_add(length).expect("resource offset overflow");
    pack.get(offset..end).expect("resource offset outside pack")
}
