use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
// use std::time::{SystemTime, UNIX_EPOCH};
use std::time::{SystemTime};
use walkdir::WalkDir;

/// 1ファイル（or ディレクトリ）の情報
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    /// フルパス（UTF-8に変換できない部分は代替文字）
    pub path: String,
    /// ディレクトリかどうか
    pub is_dir: bool,
    /// ファイルサイズ（バイト）。ディレクトリの場合は 0
    pub size: u64,
    /// 作成時刻（UTC, ISO8601） 取れない場合は None
    pub created_utc: Option<String>,
    /// 更新時刻（UTC, ISO8601） 取れない場合は None
    pub modified_utc: Option<String>,
}

/// SystemTime → ISO8601（UTC）文字列に変換
fn system_time_to_iso8601(t: SystemTime) -> String {
    // ここは簡易実装（厳密なタイムゾーン処理はしていない）
    // let duration = t
    //     .duration_since(UNIX_EPOCH)
    //     .unwrap_or_else(|_| std::time::Duration::from_secs(0));
    // let secs = duration.as_secs();
    // let nanos = duration.subsec_nanos();

    // 適当なフォーマット: 2025-01-01T00:00:00.123456789Z
    // 本気でやるなら `time` crate や `chrono` を使う
    use std::fmt::Write as FmtWrite;
    let mut s = String::new();
    let _ = write!(&mut s, "{}", chrono::DateTime::<chrono::Utc>::from(t));
    s
}

/// ファイルメタデータから FileEntry を作る
fn build_file_entry(path: PathBuf, metadata: fs::Metadata) -> FileEntry {
    let path_str = path.to_string_lossy().into_owned();
    let is_dir = metadata.is_dir();
    let size = if metadata.is_file() { metadata.len() } else { 0 };

    let created_utc = metadata.created().ok().map(system_time_to_iso8601);
    let modified_utc = metadata.modified().ok().map(system_time_to_iso8601);

    FileEntry {
        path: path_str,
        is_dir,
        size,
        created_utc,
        modified_utc,
    }
}

/// ディレクトリ配下を再帰的に走査し、FileEntry の Vec を返す（メモリ版）
///
/// ※ ファイル数が数百万クラスになるとメモリを食うので、
///    本番はストリーミング版（scan_to_ndjson）推奨。
pub fn scan_dir_to_vec(root: impl AsRef<Path>) -> io::Result<Vec<FileEntry>> {
    let mut entries = Vec::new();

    for entry in WalkDir::new(root) {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                eprintln!("walkdir error: {}", e);
                continue;
            }
        };

        let path = entry.path().to_path_buf();

        // シンボリックリンクの扱いは、とりあえずそのままメタデータ取得を試みる
        let metadata = match fs::metadata(&path) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("metadata error for {:?}: {}", path, e);
                continue;
            }
        };

        entries.push(build_file_entry(path, metadata));
    }

    Ok(entries)
}

/// ディレクトリ配下を再帰的に走査し、
/// 各 FileEntry を 1行ずつ JSON（NDJSON）で writer に書き出す。
///
/// 例：
/// ```ignore
/// use std::fs::File;
/// use fs_indexer::scan_to_ndjson;
///
/// let file = File::create("files.ndjson")?;
/// scan_to_ndjson("E:\\", file)?;
/// ```
pub fn scan_to_ndjson(
    root: impl AsRef<Path>,
    mut writer: impl Write,
) -> io::Result<()> {
    for entry in WalkDir::new(root) {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                eprintln!("walkdir error: {}", e);
                continue;
            }
        };

        let path = entry.path().to_path_buf();

        let metadata = match fs::metadata(&path) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("metadata error for {:?}: {}", path, e);
                continue;
            }
        };

        let file_entry = build_file_entry(path, metadata);

        // 1行ごとに JSON を書き出し（NDJSON）
        serde_json::to_writer(&mut writer, &file_entry)?;
        writer.write_all(b"\n")?;
    }

    writer.flush()?;
    Ok(())
}
