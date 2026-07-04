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

    println!("\n处理中：{}", vault_path.display());

    if !vault_path.is_dir() {
        println!("❌ 目标文件夹不存在，跳过");
        return;
    }

    if obsidian_path.exists() {
        if is_junction(&obsidian_path) {
            println!("检测到旧联接，正在删除...");
            let _ = fs::remove_dir(&obsidian_path);
        } else {
            let backup_path = vault_path.join(".obsidian_backup");
            if backup_path.exists() {
                println!("已存在备份，直接删除原有配置");
                let _ = fs::remove_dir_all(&obsidian_path);
            } else {
                println!("正在备份原有配置为 .obsidian_backup");
                let _ = fs::rename(&obsidian_path, &backup_path);
            }
        }
    }

    if create_junction(&obsidian_path, main_config) {
        println!("✅ 联接创建成功");
    } else {
        println!("❌ 创建失败，请检查路径是否正确、Obsidian 是否已关闭");
    }
}

fn main() {
    if !is_admin() {
        elevate_self();
    }

    println!("==============================================");
    println!("  Obsidian 配置同步工具（目录联接版）");
    println!("==============================================\n");

    let main_config = match load_main_config() {
        Some(path) => {
            println!("已读取保存的主配置：");
            println!("  {}", path.display());
            print!("\n是否沿用？(Y/n)：");
            io::stdout().flush().unwrap();

            let ans = read_line().to_lowercase();
            if ans.is_empty() || ans == "y" {
                path
            } else {
                print!("\n请输入主仓库 .obsidian 完整路径：");
                io::stdout().flush().unwrap();
                let input = read_line();
                save_main_config(&input);
                PathBuf::from(input)
            }
        }
        None => {
            print!("请输入主仓库 .obsidian 完整路径：");
            io::stdout().flush().unwrap();
            let input = read_line();
            save_main_config(&input);
            PathBuf::from(input)
        }
    };

    if !main_config.is_dir() {
        println!("\n主配置路径不存在，请检查后重试");
        println!("按回车键退出...");
        let _ = read_line();
        return;
    }

    println!("\n----------------------------------------------");
    println!("  开始添加目标仓库");
    println!("  输入仓库根路径，回车创建联接");
    println!("  输入 q 退出程序");
    println!("----------------------------------------------\n");

    loop {
        print!("目标仓库路径 > ");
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

    println!("\n操作完成，按回车键退出...");
    let _ = read_line();
}
