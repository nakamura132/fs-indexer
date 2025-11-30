#![windows_subsystem = "windows"] // コンソール非表示（GUIアプリ）

use std::fs::File;
use std::io::{BufRead, BufReader};
use egui::Sense;

use eframe::{egui, NativeOptions};

const NDJSON_PATH: &str = r"J:\Downloads\fs_indexer\c_drive_sample.ndjson"; // ★ scanner 側で作ったファイル

const ROW_HEIGHT: f32 = 18.0;
const COL_KIND_WIDTH: f32 = 40.0;
const COL_SIZE_WIDTH: f32 = 100.0;
const COL_PATH_WIDTH: f32 = 600.0; // ここは画面サイズに合わせて調整どうぞ

// ★ scanner 側の FileEntry と同じ構造体をこちらにも定義する
#[derive(Debug, serde::Deserialize)]
struct FileEntry {
    path: String,
    is_dir: bool,
    size: u64,
    created_utc: Option<String>,
    modified_utc: Option<String>,
}

fn main() -> eframe::Result<()> {
    let options = NativeOptions::default();

    eframe::run_native(
        "FS Index Viewer",
        options,
        Box::new(|cc| Ok(Box::new(MyApp::new(cc)))),
    )
}

/// アプリ状態
struct MyApp {
    entries: Vec<FileEntry>,
    loaded_from: String,
    load_error: Option<String>,
    selected_index: Option<usize>, // ★ 選択中の行
}

impl MyApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // 日本語フォント設定（viewer\fonts\NotoSansJP-Regular.ttf を想定）
        setup_japanese_font(&cc.egui_ctx);

        let loaded_from = NDJSON_PATH.to_string();
        let (entries, load_error) = load_entries(NDJSON_PATH, 10_000);

        let selected_index = if entries.is_empty() { None } else { Some(0) };

        Self {
            entries,
            loaded_from,
            load_error,
            selected_index,
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        use egui::RichText;

        // ★ 右ペイン：選択行の詳細
        egui::SidePanel::right("details_panel")
            .resizable(false)
            .min_width(260.0)
            .max_width(260.0) // 実質固定幅
            .show(ctx, |ui| {
                ui.heading("詳細");

                match self.selected_index {
                    None => {
                        ui.label("行を選択してください。");
                    }
                    Some(idx) => {
                        if let Some(entry) = self.entries.get(idx) {
                            ui.label(format!("行番号: {}", idx));
                            ui.separator();

                            ui.label(RichText::new("種別").strong());
                            ui.label(if entry.is_dir { "ディレクトリ" } else { "ファイル" });
                            ui.separator();

                            ui.label(RichText::new("サイズ (bytes)").strong());
                            ui.label(format!("{}", entry.size));
                            ui.separator();

                            ui.label(RichText::new("パス").strong());
                            ui.label(&entry.path);
                            ui.separator();

                            ui.label(RichText::new("作成日時 (UTC)").strong());
                            ui.label(
                                entry
                                    .created_utc
                                    .as_deref()
                                    .unwrap_or("不明"),
                            );
                            ui.separator();

                            ui.label(RichText::new("更新日時 (UTC)").strong());
                            ui.label(
                                entry
                                    .modified_utc
                                    .as_deref()
                                    .unwrap_or("不明"),
                            );
                        } else {
                            ui.label("選択行が範囲外です。");
                        }
                    }
                }
            });

        // ★ 左ペイン（中央）：一覧 + 仮想スクロール
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("FS Index Viewer");
            ui.label(format!("読み込み元: {}", self.loaded_from));

            if let Some(err) = &self.load_error {
                ui.colored_label(
                    egui::Color32::RED,
                    format!("読み込みエラー: {}", err),
                );
            }

            ui.separator();
            ui.label(format!(
                "表示中のエントリ数: {}（最大 10,000 行まで）",
                self.entries.len()
            ));
            ui.separator();

            // ★ 固定ヘッダ行（RichText で強調）
            ui.horizontal(|ui| {
                ui.add_sized(
                    [COL_KIND_WIDTH, ROW_HEIGHT],
                    egui::Label::new(RichText::new("種別").strong()),
                );
                ui.add_sized(
                    [COL_SIZE_WIDTH, ROW_HEIGHT],
                    egui::Label::new(RichText::new("サイズ").strong()),
                );
                ui.add_sized(
                    [COL_PATH_WIDTH, ROW_HEIGHT],
                    egui::Label::new(RichText::new("パス").strong()),
                );
            });

            ui.separator();

            // データ行（仮想化 + 行選択 + ハイライト）
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show_rows(ui, ROW_HEIGHT, self.entries.len(), |ui, row_range| {
                    for row in row_range {
                        let entry = &self.entries[row];
                        let kind = if entry.is_dir { "[D]" } else { "[F]" };
                        let is_selected = self.selected_index == Some(row);

                        // 行ごとに背景色を変える
                        let bg_color = if is_selected {
                            egui::Color32::from_rgb(40, 80, 160) // 選択行
                        } else {
                            egui::Color32::TRANSPARENT
                        };

                        // Frame で一行全体を囲んでクリック判定
                        let row_response = egui::Frame::none()
                            .fill(bg_color)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    // 種別列
                                    ui.add_sized(
                                        [COL_KIND_WIDTH, ROW_HEIGHT],
                                        egui::Label::new(kind),
                                    );

                                    // サイズ列
                                    ui.add_sized(
                                        [COL_SIZE_WIDTH, ROW_HEIGHT],
                                        egui::Label::new(entry.size.to_string()),
                                    );

                                    // パス列（truncate で「…」省略）
                                    let path_label = egui::Label::new(entry.path.clone())
                                        .truncate();

                                    ui.add_sized(
                                        [COL_PATH_WIDTH, ROW_HEIGHT],
                                        path_label,
                                    );
                                })
                                .response
                            })
                            .response
                            // ★ ここが重要：この行全体を「クリック可能」にする
                            .interact(Sense::click());

                        // 行クリックで選択
                        if row_response.clicked() {
                            self.selected_index = Some(row);
                        }
                    }
                });
        });
    }
}

/// NDJSON ファイルを読み込み、最大 max_entries 行までパースする
fn load_entries(path: &str, max_entries: usize) -> (Vec<FileEntry>, Option<String>) {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) => {
            return (
                Vec::new(),
                Some(format!("ファイルを開けませんでした: {} ({})", path, e)),
            );
        }
    };

    let reader = BufReader::new(file);
    let mut entries = Vec::new();
    let mut line_no = 0usize;

    for line_result in reader.lines() {
        line_no += 1;

        if entries.len() >= max_entries {
            break;
        }

        let line = match line_result {
            Ok(l) => l,
            Err(e) => {
                eprintln!("読み込みエラー ({}行目): {}", line_no, e);
                continue;
            }
        };

        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        match serde_json::from_str::<FileEntry>(line) {
            Ok(entry) => entries.push(entry),
            Err(e) => {
                eprintln!("JSON パースエラー ({}行目): {}", line_no, e);
                continue;
            }
        }
    }

    (entries, None)
}

/// 日本語フォントを登録して既定フォントとして使う
fn setup_japanese_font(ctx: &egui::Context) {
    // 既定フォント定義を取得
    let mut fonts = egui::FontDefinitions::default();

    // プロジェクト内のフォントファイルを組み込む
    // パスは main.rs から見て ../fonts/...
    fonts.font_data.insert(
        "noto_jp".to_owned(),
        egui::FontData::from_static(include_bytes!(
            "../fonts/NotoSansJP-Regular.ttf"
        ))
        .into(),
    );

    // 比例フォントの先頭に日本語フォントを追加
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "noto_jp".to_owned());

    // 等幅フォントにも日本語フォントを追加（お好みで）
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push("noto_jp".to_owned());

    // 設定を反映
    ctx.set_fonts(fonts);
}
