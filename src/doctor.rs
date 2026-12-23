/// SYNX v0.2 编译链工具集 - 环境检查工具
///
/// 检查工具链 exe、测试目录/DLL/EXE/.synxdecl、权限声明/白名单

use std::fs;

/// 检查工具链
pub fn check_toolchain() -> Result<Vec<String>, String> {
    let mut errors = Vec::new();
    let mut info = Vec::new();
    
    // 检查工具列表
    let tools = vec![
        "synx-front.exe",
        "synx-semantic.exe",
        "synx-ir.exe",
        "synx-pack.exe",
        "synx-verify.exe",
        "synx-inspect.exe",
        "synx-doctor.exe",
        "aipkg.exe",
        "synx-model.exe",
        "synx-restore.exe",
        "synx-tool.exe",
    ];
    
    for tool in tools {
        if let Ok(_) = fs::metadata(tool) {
            info.push(format!("{}: found", tool));
        } else {
            errors.push(format!("{}: not found", tool));
        }
    }
    
    Ok(errors.iter().chain(info.iter()).map(|s| s.to_string()).collect())
}

/// 检查示例文件
pub fn check_examples() -> Result<Vec<String>, String> {
    let mut errors = Vec::new();
    let mut info = Vec::new();
    
    // 检查示例文件
    let files = vec![
        "examples/test.synx",
        "examples/math_cuda.dll",
        "examples/math_cuda.synxdecl",
        "examples/data_cleaner.exe",
        "examples/data_cleaner.synxdecl",
    ];
    
    for file in files {
        if let Ok(_) = fs::metadata(file) {
            info.push(format!("{}: found", file));
        } else {
            errors.push(format!("{}: not found", file));
        }
    }
    
    // 检查权限声明
    let perm_files = vec!["examples/math_cuda.synxdecl", "examples/data_cleaner.synxdecl"];
    for file in perm_files {
        let content = fs::read_to_string(file).unwrap_or_default();
        if content.contains("external_dll") || content.contains("external_bin") {
            info.push(format!("{}: permission declared", file));
        } else {
            errors.push(format!("{}: permission missing", file));
        }
    }
    
    Ok(errors.iter().chain(info.iter()).map(|s| s.to_string()).collect())
}

/// 主入口
pub fn main() -> Result<(), String> {
    println!("synx-doctor: environment checker");
    Ok(())
}
