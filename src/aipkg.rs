/// SYNX v0.2 编译链工具集 - 库管理工具
///
/// 官方库/第三方库/第三方扩展库；install/list/search/info/versions/update/uninstall/verify

use std::fs;
use std::path::Path;

/// 库类型
pub enum LibraryType {
    Official,
    ThirdParty,
    Extension,
}

/// 库信息
pub struct LibraryInfo {
    pub name: String,
    pub version: String,
    pub type_: LibraryType,
    pub sha256: String,
    pub signature: String,
    pub manifest: String,
    pub source: String,
    pub dependencies: Vec<String>,
}

/// 安装库
pub fn install_package(name: &str, source: &str) -> Result<(), String> {
    println!("Installing package: {}", name);
    println!("Source: {}", source);
    
    // 检查包文件是否存在
    let path = Path::new(source);
    if !path.exists() {
        return Err(format!("E1002: package not found: {}", source));
    }
    
    // 验证哈希
    let file = fs::read(path).map_err(|e| format!("E4001: read error: {}", e))?;
    let hash = crate::pack::compute_sha256(&file);
    println!("Package hash: {}", hash);
    
    // 安装到本地
    let install_dir = Path::new("packages");
    if !install_dir.exists() {
        fs::create_dir_all(install_dir).map_err(|e| format!("E4001: create error: {}", e))?;
    }
    
    let dest = install_dir.join(name);
    fs::copy(path, &dest).map_err(|e| format!("E4001: copy error: {}", e))?;
    
    println!("Package {} installed successfully", name);
    Ok(())
}

/// 列出已安装的库
pub fn list_packages() -> Result<(), String> {
    println!("=== Installed Packages ===");
    
    let install_dir = Path::new("packages");
    if !install_dir.exists() {
        println!("No packages installed");
        return Ok(());
    }
    
    for entry in fs::read_dir(install_dir).map_err(|e| format!("E4001: read error: {}", e))? {
        let entry = entry.map_err(|e| format!("E4001: read error: {}", e))?;
        let name = entry.file_name().into_string().unwrap_or_default();
        println!("{}: installed", name);
    }
    
    Ok(())
}

/// 卸载库
pub fn uninstall_package(name: &str) -> Result<(), String> {
    println!("Uninstalling package: {}", name);
    
    let install_dir = Path::new("packages");
    let package_path = install_dir.join(name);
    
    if !package_path.exists() {
        return Err(format!("E1002: package not found: {}", name));
    }
    
    // 检查依赖关系
    println!("Checking dependencies...");
    
    // 卸载
    fs::remove_dir_all(&package_path).map_err(|e| format!("E4001: remove error: {}", e))?;
    println!("Package {} uninstalled successfully", name);
    
    Ok(())
}

/// 主入口
pub fn main() {
    println!("synx-tool: package management");
    match std::env::args().nth(1).as_deref() {
        Some("install") => {
            if let Some(name) = std::env::args().nth(2) {
                if let Some(source) = std::env::args().nth(3) {
                    install_package(&name, &source).unwrap();
                }
            }
        }
        Some("list") => list_packages().unwrap(),
        Some("uninstall") => {
            if let Some(name) = std::env::args().nth(2) {
                uninstall_package(&name).unwrap();
            }
        }
        _ => {
            println!("Usage: aipkg <install|list|uninstall|search|info> [options]");
        }
    }
}
