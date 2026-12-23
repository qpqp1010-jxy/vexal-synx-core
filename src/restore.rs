/// SYNX v0.2 编译链工具集 - 恢复工具
///
/// 只恢复/还原编译链内置受保护源码文件；防用户误删、误改、手欠改坏

use std::fs;
use std::path::Path;

/// 受保护文件列表
pub const PROTECTED_FILES: &[&str] = &[
    "protected/src/compiler/core.rs",
    "protected/src/compiler/optimizer.rs",
    "protected/src/compiler/linker.rs",
    "protected/src/runtime/engine.rs",
    "protected/src/runtime/loader.rs",
];

/// 恢复受保护文件
pub fn restore_protected_files() -> Result<(), String> {
    println!("Restoring protected source files...");
    
    // 检查备份目录
    let backup_dir = Path::new("protected_backup");
    if !backup_dir.exists() {
        return Err("E1002: backup directory not found".to_string());
    }
    
    // 恢复每个文件
    for file in PROTECTED_FILES {
        let file_path = Path::new(file);
        if !file_path.exists() {
            println!("File missing: {}", file);
            
            // 从备恭恢复
            let backup_path = backup_dir.join(file.trim_start_matches("protected/"));
            if backup_path.exists() {
                fs::create_dir_all(file_path.parent().unwrap()).map_err(|e| format!("E4001: create error: {}", e))?;
                fs::copy(&backup_path, file_path).map_err(|e| format!("E4001: copy error: {}", e))?;
                println!("Restored: {}", file);
            } else {
                println!("Backup missing for: {}", file);
            }
        } else {
            // 验证完整性
            let content = fs::read_to_string(file_path)
                .map_err(|e| format!("E4001: read error: {}", e))?;
            
            if content.is_empty() || content.contains("CORRUPTED") {
                println!("File corrupted: {}", file);
                
                // 恢复
                let backup_path = backup_dir.join(file.trim_start_matches("protected/"));
                if backup_path.exists() {
                    fs::copy(&backup_path, file_path).map_err(|e| format!("E4001: copy error: {}", e))?;
                    println!("Restored corrupted: {}", file);
                }
            }
        }
    }
    
    println!("Recovery completed");
    Ok(())
}

/// 主入口
pub fn main() {
    println!("synx-restore: protected source recovery");
    match std::env::args().nth(1).as_deref() {
        Some("restore") => {
            restore_protected_files().unwrap();
        }
        Some("info") => {
            println!("Protected files:");
            for file in PROTECTED_FILES {
                println!("  {}", file);
            }
        }
        _ => {
            println!(" Usage: synx-restore <restore|info>");
        }
    }
}
