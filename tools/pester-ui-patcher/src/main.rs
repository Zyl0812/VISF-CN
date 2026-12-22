//! Standalone 1-click Pester & Fappages UI Art Patcher (`Pester-UI-Patcher.exe`).
//!
//! Double-click (GUI mode):
//!   - Auto-detects the the Xbox title folder from a sibling `game-dir.txt` (LARP) or `launcher-config.json`
//!     (VODKA) if present, otherwise opens a native Windows folder picker for your `the Xbox title` folder.
//!   - If stock: backs up `data\ttdb\ui\ttdb_ui.ttpf.bbc-orig` and patches ONLY the 22 unused UI
//!     slots (20 Pester portraits + custom Pester Tinder-flame & Fappages "FP" app icons).
//!   - If already patched: offers 1-click Restore to stock.
//!
//! CLI mode:
//!   Pester-UI-Patcher.exe --status <game-folder-or-ttpf>
//!   Pester-UI-Patcher.exe --patch <game-folder-or-ttpf>
//!   Pester-UI-Patcher.exe --restore <game-folder-or-ttpf>
//!   Pester-UI-Patcher.exe --patch-copy <src-game-folder-or-ttpf> <dst-ttpf>

use std::path::{Path, PathBuf};
use std::time::Instant;

use pester_ui_patcher::{
    PatchState, apply_patch_in_place, inspect, restore_original, write_patched_copy,
};

fn read_vodka_game_dir(cfg_path: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(cfg_path).ok()?;
    let key = "\"gameDir\"";
    let idx = text.find(key)?;
    let rest = &text[idx + key.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = after[1..].chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(esc) = chars.next() {
                out.push(esc);
            }
        } else if c == '"' {
            break;
        } else {
            out.push(c);
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(PathBuf::from(out))
    }
}

fn auto_detect_game_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let dirs = [Some(dir), dir.parent()];
    for d in dirs.into_iter().flatten() {
        // VODKA launcher-config.json
        if let Some(p) = read_vodka_game_dir(&d.join("launcher-config.json")) {
            if inspect(&p).state != PatchState::NotFound {
                return Some(p);
            }
        }
        // LARP game-dir.txt
        if let Ok(text) = std::fs::read_to_string(d.join("game-dir.txt")) {
            if let Some(line) = text
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty() && !l.starts_with('#'))
            {
                let p = PathBuf::from(line.trim_matches('"'));
                if inspect(&p).state != PatchState::NotFound {
                    return Some(p);
                }
            }
        }
    }
    if inspect(dir).state != PatchState::NotFound {
        return Some(dir.to_path_buf());
    }
    None
}

fn run_cli(args: &[String]) -> i32 {
    let cmd = args[0].as_str();
    match cmd {
        "--status" if args.len() >= 2 => {
            let info = inspect(Path::new(&args[1]));
            println!("State: {:?}", info.state);
            println!("File: {}", info.ttpf_path.display());
            println!("Backup: {}", info.backup_exists);
            if let Some(h) = info.chunks_sha256 {
                println!("52-Slot SHA-256: {h}");
            }
            println!("Detail: {}", info.detail);
            0
        }
        "--patch" if args.len() >= 2 => {
            let t0 = Instant::now();
            match apply_patch_in_place(Path::new(&args[1]), |msg| println!("[patch] {msg}")) {
                Ok(rep) => {
                    if rep.already_patched {
                        println!("Already patched (sha256={}).", rep.chunks_sha256);
                    } else {
                        println!(
                            "Patched {} slots in {:.2}s (delta={} bytes, backup_created={}, sha256={}).",
                            rep.slots_patched,
                            t0.elapsed().as_secs_f64(),
                            rep.delta_bytes,
                            rep.backup_created,
                            rep.chunks_sha256
                        );
                    }
                    0
                }
                Err(e) => {
                    eprintln!("ERROR: {e}");
                    1
                }
            }
        }
        "--restore" if args.len() >= 2 => {
            match restore_original(Path::new(&args[1]), |msg| println!("[restore] {msg}")) {
                Ok(()) => {
                    println!("Restored stock ttdb_ui.ttpf.");
                    0
                }
                Err(e) => {
                    eprintln!("ERROR: {e}");
                    1
                }
            }
        }
        "--patch-copy" if args.len() >= 3 => {
            let t0 = Instant::now();
            match write_patched_copy(
                Path::new(&args[1]),
                Path::new(&args[2]),
                |msg| println!("[patch-copy] {msg}"),
            ) {
                Ok(rep) => {
                    println!(
                        "Wrote patched copy ({} slots) in {:.2}s (delta={} bytes, sha256={}).",
                        rep.slots_patched,
                        t0.elapsed().as_secs_f64(),
                        rep.delta_bytes,
                        rep.chunks_sha256
                    );
                    0
                }
                Err(e) => {
                    eprintln!("ERROR: {e}");
                    1
                }
            }
        }
        _ => {
            eprintln!("Usage:");
            eprintln!("  Pester-UI-Patcher.exe                     (interactive folder picker)");
            eprintln!("  Pester-UI-Patcher.exe --status <dir>");
            eprintln!("  Pester-UI-Patcher.exe --patch <dir>");
            eprintln!("  Pester-UI-Patcher.exe --restore <dir>");
            eprintln!("  Pester-UI-Patcher.exe --patch-copy <src> <dst>");
            2
        }
    }
}

fn run_gui() -> i32 {
    let picked = match auto_detect_game_dir() {
        Some(p) => {
            let ans = rfd::MessageDialog::new()
                .set_title("VISF — Pester & Fappages 界面美术补丁工具")
                .set_description(&format!(
                    "检测到游戏目录：\n{}\n\n是否使用此目录？（点击“否”可手动选择其他目录）",
                    p.display()
                ))
                .set_buttons(rfd::MessageButtons::YesNoCancel)
                .show();
            match ans {
                rfd::MessageDialogResult::Yes => p,
                rfd::MessageDialogResult::No => match rfd::FileDialog::new()
                    .set_title("请选择游戏目录（包含 data\\ttdb\\ui\\ttdb_ui.ttpf）")
                    .pick_folder()
                {
                    Some(d) => d,
                    None => return 0,
                },
                _ => return 0,
            }
        }
        None => match rfd::FileDialog::new()
            .set_title("请选择游戏目录（包含 data\\ttdb\\ui\\ttdb_ui.ttpf）")
            .pick_folder()
        {
            Some(d) => d,
            None => return 0,
        },
    };

    let info = inspect(&picked);
    match info.state {
        PatchState::Stock => {
            let ok = rfd::MessageDialog::new()
                .set_title("应用 Pester & Fappages 界面美术补丁？")
                .set_description(&format!(
                    "已找到原版界面资源包：\n{}\n\n本操作将会：\n• 备份原文件至 ttdb_ui.ttpf.bbc-orig\n• 仅替换 52 个闲置槽位（50 张 Pester 交友头像 + Pester 与 Fappages 手机应用图标）\n• 保持原版界面、任务与 HUD 贴图完好无损\n\n请确保游戏已关闭。是否继续？",
                    info.ttpf_path.display()
                ))
                .set_buttons(rfd::MessageButtons::YesNo)
                .show();
            if ok != rfd::MessageDialogResult::Yes {
                return 0;
            }
            println!("Patching {} ...", info.ttpf_path.display());
            let t0 = Instant::now();
            match apply_patch_in_place(&picked, |m| println!("  {m}")) {
                Ok(rep) => {
                    rfd::MessageDialog::new()
                        .set_title("Pester & Fappages 补丁安装完成")
                        .set_description(&format!(
                            "已成功修补 {} 个槽位，耗时 {:.1} 秒！\n\n文件：{}\n原文件备份已保存为 ttdb_ui.ttpf.bbc-orig。\n\n正常启动游戏即可在手机上看到 Pester 头像和自定义应用图标。",
                            rep.slots_patched,
                            t0.elapsed().as_secs_f64(),
                            info.ttpf_path.display(),
                        ))
                        .set_buttons(rfd::MessageButtons::Ok)
                        .show();
                    0
                }
                Err(e) => {
                    rfd::MessageDialog::new()
                        .set_level(rfd::MessageLevel::Error)
                        .set_title("补丁应用失败")
                        .set_description(&e)
                        .set_buttons(rfd::MessageButtons::Ok)
                        .show();
                    1
                }
            }
        }
        PatchState::Patched => {
            if info.backup_exists {
                let ans = rfd::MessageDialog::new()
                    .set_title("已安装补丁")
                    .set_description(&format!(
                        "Pester & Fappages 界面美术补丁已安装在：\n{}\n\n是否从备份还原原版 ttdb_ui.ttpf？",
                        info.ttpf_path.display()
                    ))
                    .set_buttons(rfd::MessageButtons::YesNo)
                    .show();
                if ans == rfd::MessageDialogResult::Yes {
                    match restore_original(&picked, |m| println!("  {m}")) {
                        Ok(()) => {
                            rfd::MessageDialog::new()
                                .set_title("已还原原版界面包")
                                .set_description("已成功还原原版 ttdb_ui.ttpf。")
                                .set_buttons(rfd::MessageButtons::Ok)
                                .show();
                        }
                        Err(e) => {
                            rfd::MessageDialog::new()
                                .set_level(rfd::MessageLevel::Error)
                                .set_title("还原失败")
                                .set_description(&e)
                                .set_buttons(rfd::MessageButtons::Ok)
                                .show();
                            return 1;
                        }
                    }
                }
            } else {
                rfd::MessageDialog::new()
                    .set_title("已安装补丁")
                    .set_description(&format!(
                        "Pester & Fappages 界面美术补丁已安装在：\n{}",
                        info.ttpf_path.display()
                    ))
                    .set_buttons(rfd::MessageButtons::Ok)
                    .show();
            }
            0
        }
        PatchState::NotFound | PatchState::Unknown => {
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("无法修补此目录")
                .set_description(&format!(
                    "{}\n\n请选择正确的游戏目录（包含 data\\ttdb\\ui\\ttdb_ui.ttpf）。",
                    info.detail
                ))
                .set_buttons(rfd::MessageButtons::Ok)
                .show();
            1
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = if args.is_empty() { run_gui() } else { run_cli(&args) };
    std::process::exit(code);
}
