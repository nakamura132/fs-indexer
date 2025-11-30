use std::fs::File;
use std::io::{BufWriter, Result};

fn main() -> Result<()> {
    let out = File::create("c_drive_sample.ndjson")?;
    let writer = BufWriter::new(out);

    // C:\ を丸ごとは重いので、まずは C:\Users\Admin など小さい範囲でテスト推奨
    fs_indexer::scan_to_ndjson("C:\\Users\\Admin", writer)?;

    Ok(())
}
