use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{exit, Command};

const CONFIG_FILE: &str = "obsidian_sync_config.txt";

fn is_admin() -> bool {
    let output = Command::new("fltmc")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    output
}

fn elevate_self() {
    let exe_path = std::env::current_exe().unwrap();
    let exe_str = exe_path.to_string_lossy().to_string();

    let _ = Command::new("powershell")
        .args([
            "-Command",
            &format!("Start-Process '{}' -Verb RunAs", exe_str),
        ])
        .spawn();

    exit(0);
}

fn read_line() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn load_main_config() -> Option<PathBuf> {
    if let Ok(content) = fs::read_to_string(CONFIG_FILE) {
        let path = Path::new(content.trim());
        if path.exists() {
            return Some(path.to_path_buf());
        }
    }
    None
}

fn save_main_config(path: &str) {
    let _ = fs::write(CONFIG_FILE, path);
}

fn is_junction(path: &Path) -> bool {
    let parent = match path.parent() {
        Some(p) => p,
        None => return false,
    };
    let name = match path.file_name() {
        Some(n) => n.to_string_lossy().into_owned(),
        None => return false,
    };

    let output = match Command::new("cmd")
        .args(["/C", &format!("dir /adl \"{}\"", parent.display())])
        .output()
    {
        Ok(o) => o,
        Err(_) => return false,
    };

    if !output.status.success() {
        return false;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .any(|line| line.contains(&name) && line.contains("<JUNCTION>"))
}

fn create_junction(target: &Path, source: &Path) -> bool {
    let output = Command::new("cmd")
        .args([
            "/C",
            "mklink",
            "/J",
            &target.to_string_lossy(),
            &source.to_string_lossy(),
        ])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    output
}

fn process_vault(vault_path: &Path, main_config: &Path) {
    let obsidian_path = vault_path.join(".obsidian");

    println!("\nProcessing: {}", vault_path.display());

    if !vault_path.is_dir() {
        println!("❌ Target folder does not exist, skipped");
        return;
    }

    if obsidian_path.exists() {
        if is_junction(&obsidian_path) {
            println!("Old junction detected, removing...");
            let _ = fs::remove_dir(&obsidian_path);
        } else {
            let backup_path = vault_path.join(".obsidian_backup");
            if backup_path.exists() {
                println!("Backup already exists, removing original config");
                let _ = fs::remove_dir_all(&obsidian_path);
            } else {
                println!("Backing up original config to .obsidian_backup");
                let _ = fs::rename(&obsidian_path, &backup_path);
            }
        }
    }

    if create_junction(&obsidian_path, main_config) {
        println!("✅ Junction created successfully");
    } else {
        println!("❌ Creation failed. Check path and ensure Obsidian is closed.");
    }
}

fn main() {
    if !is_admin() {
        elevate_self();
    }

    println!("==============================================");
    println!("  Obsidian Config Sync (Junction Edition)");
    println!("==============================================\n");

    let main_config = match load_main_config() {
        Some(path) => {
            println!("Saved main config loaded:");
            println!("  {}", path.display());
            print!("\nKeep this path? (Y/n): ");
            io::stdout().flush().unwrap();

            let ans = read_line().to_lowercase();
            if ans.is_empty() || ans == "y" {
                path
            } else {
                print!("\nEnter full path to main vault .obsidian folder: ");
                io::stdout().flush().unwrap();
                let input = read_line();
                save_main_config(&input);
                PathBuf::from(input)
            }
        }
        None => {
            print!("Enter full path to main vault .obsidian folder: ");
            io::stdout().flush().unwrap();
            let input = read_line();
            save_main_config(&input);
            PathBuf::from(input)
        }
    };

    if !main_config.is_dir() {
        println!("\nMain config path does not exist. Please check and try again.");
        println!("Press Enter to exit...");
        let _ = read_line();
        return;
    }

    println!("\n----------------------------------------------");
    println!("  Add Target Vaults");
    println!("  Enter vault root path, press Enter to create junction");
    println!("  Enter q to quit");
    println!("----------------------------------------------\n");

    loop {
        print!("Vault path > ");
        io::stdout().flush().unwrap();

        let input = read_line();
        let input_lower = input.to_lowercase();

        if input_lower == "q" || input_lower == "exit" {
            break;
        }

        if input.is_empty() {
            continue;
        }

        process_vault(Path::new(&input), &main_config);
        println!();
    }

    println!("\nDone. Press Enter to exit...");
    let _ = read_line();
}
