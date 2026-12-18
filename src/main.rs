//! colpiq: PowerToys-style toolbox for the COSMIC desktop.
//!
//! Launches the libcosmic GUI when invoked with no arguments, or runs a single
//! tool overlay directly in-process via `colpiq run <tool>`.

mod app;
mod capture;
mod color;
mod config;
mod find_mouse;
mod font;
mod i18n;
mod ocr;
mod overlay;
mod screen_ruler;
mod shortcut;
mod tools;

use std::env;
use std::io::Write;
use std::process::{Command, ExitCode, Stdio};

/// Best-effort one-time copy of pre-rename state from
/// `com.pyxyll.CosmicColorPicker` (v0.1 / v0.2.x) to `com.asapdotid.Colpiq`
/// namespace. Idempotent — bails if the new dir already exists.
fn migrate_legacy_state() {
    let xdg_config = config::xdg_config_home();
    let old_dir = xdg_config.join("cosmic/com.pyxyll.CosmicColorPicker/v1");
    let new_dir = xdg_config.join("cosmic/com.asapdotid.Colpiq/v1");
    if !new_dir.exists() && old_dir.exists() {
        let _ = std::fs::create_dir_all(&new_dir);
        if let Ok(entries) = std::fs::read_dir(&old_dir) {
            for entry in entries.flatten() {
                let _ = std::fs::copy(entry.path(), new_dir.join(entry.file_name()));
            }
        }
    }

    let old_autostart = xdg_config.join("autostart/com.pyxyll.CosmicColorPicker.desktop");
    if old_autostart.exists() {
        let _ = std::fs::remove_file(&old_autostart);
    }
}

#[derive(Debug, Default)]
struct CliFlags {
    /// If set, run the named tool one-shot and exit. `None` opens the GUI.
    run_tool: Option<String>,
    /// Color-picker-only: suppress clipboard + notify side effects, just print hex.
    quiet: bool,
}

fn parse_args() -> Result<CliFlags, ExitCode> {
    let mut flags = CliFlags::default();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "run" => match args.next() {
                Some(tool) => flags.run_tool = Some(tool),
                None => {
                    eprintln!("'run' requires a tool id (e.g. 'colpiq run color_picker')");
                    return Err(ExitCode::from(2));
                }
            },
            // Legacy aliases kept so v0.2.x shortcut bindings keep working.
            "--pick" => flags.run_tool = Some("color_picker".into()),
            "--quiet" | "-q" => {
                flags.quiet = true;
                if flags.run_tool.is_none() {
                    flags.run_tool = Some("color_picker".into());
                }
            }
            "-h" | "--help" => {
                print_help();
                return Err(ExitCode::SUCCESS);
            }
            "-V" | "--version" => {
                println!("colpiq {}", env!("CARGO_PKG_VERSION"));
                return Err(ExitCode::SUCCESS);
            }
            other => {
                eprintln!("unknown argument: {other}");
                print_help();
                return Err(ExitCode::from(2));
            }
        }
    }
    Ok(flags)
}

fn print_help() {
    println!("Usage: colpiq [run <tool> | --pick | --quiet]");
    println!();
    println!("  (no args)         Open the application window.");
    println!("  run <tool>        Trigger a tool one-shot (color_picker, find_mouse,");
    println!("                    screen_ruler, ocr).");
    println!("  --pick            Alias for `run color_picker`.");
    println!("  --quiet, -q       Like --pick but only prints hex on stdout.");
    println!();
    println!("Hotkeys: bind in-app under Settings, or point your shortcut config at");
    println!("`colpiq run <tool>` directly.");
}

fn main() -> ExitCode {
    let flags = match parse_args() {
        Ok(f) => f,
        Err(code) => return code,
    };

    migrate_legacy_state();

    if let Some(tool) = flags.run_tool {
        return run_tool(&tool, flags.quiet);
    }

    run_app()
}

fn run_tool(tool: &str, quiet: bool) -> ExitCode {
    match tool {
        "color_picker" => match overlay::pick_color() {
            Ok(Some(hex)) => {
                config::Config::push_history(&hex);
                println!("{hex}");
                if !quiet {
                    deliver(&hex);
                }
                ExitCode::SUCCESS
            }
            Ok(None) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("colpiq: {e}");
                ExitCode::from(1)
            }
        },
        "find_mouse" => match find_mouse::show() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("colpiq: find_mouse: {e}");
                ExitCode::from(1)
            }
        },
        "screen_ruler" => match screen_ruler::show() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("colpiq: screen_ruler: {e}");
                ExitCode::from(1)
            }
        },
        "ocr" => match ocr::show() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("colpiq: ocr: {e}");
                ExitCode::from(1)
            }
        },
        other => {
            eprintln!("colpiq: unknown tool '{other}'");
            ExitCode::from(2)
        }
    }
}

fn deliver(hex: &str) {
    if let Ok(mut child) = Command::new("wl-copy").stdin(Stdio::piped()).spawn()
        && let Some(mut stdin) = child.stdin.take()
    {
        let _ = stdin.write_all(hex.as_bytes());
        drop(stdin);
        let _ = child.wait();
    }

    let _ = Command::new("notify-send")
        .args([
            "--app-name",
            "Color Picker",
            "--icon",
            "color-select-symbolic",
            "--expire-time",
            "3000",
            hex,
            "Copied to clipboard",
        ])
        .status();
}

fn run_app() -> ExitCode {
    let requested_languages = i18n_embed::DesktopLanguageRequester::requested_languages();
    i18n::init(&requested_languages);

    let settings = cosmic::app::Settings::default()
        .size_limits(
            cosmic::iced::Limits::NONE
                .min_width(360.0)
                .min_height(300.0),
        )
        .size(cosmic::iced::Size::new(460.0, 560.0));

    match cosmic::app::run::<app::AppModel>(settings, ()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("colpiq: application failed: {e}");
            ExitCode::from(1)
        }
    }
}
