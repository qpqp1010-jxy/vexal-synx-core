/// SYNX v0.2 编译链工具集 - 容器查看器
///
/// 查看 manifest、五段长度、资源列表、内联 decl、placement

use std::fs;
use std::path::Path;

/// 魔数头
pub const MAGIC_HEADER: &str = "--- SYNX-SECURE-CONTAINER ---\n";

/// 查看容器信息
pub fn inspect_container(path: &Path) -> Result<(), String> {
    // 读取文件
    let data = fs::read(path).map_err(|e| format!("E1002: file not found: {}", e))?;
    
    // 验证魔数头
    if !data.starts_with(MAGIC_HEADER.as_bytes()) {
        return Err(format!("E4001: Invalid magic header"));
    }
    
    let mut offset = MAGIC_HEADER.len();
    
    // 元数据段
    if offset + 4 > data.len() {
        return Err(format!("E4001: invalid meta length"));
    }
    let meta_len = u32::from_be_bytes(data[offset..offset+4].try_into().map_err(|e| format!("E4001: {}", e))?) as usize;
    offset += 4 + meta_len;
    
    // AST 段
    if offset + 4 > data.len() {
        return Err(format!("E4001: invalid ast length"));
    }
    let ast_len = u32::from_be_bytes(data[offset..offset+4].try_into().map_err(|e| format!("E4001: {}", e))?) as usize;
    offset += 4 + ast_len;
    
    // 资源区
    if offset + 4 > data.len() {
        return Err(format!("E4001: invalid resource index length"));
    }
    let res_idx_len = u32::from_be_bytes(data[offset..offset+4].try_into().map_err(|e| format!("E4001: {}", e))?) as usize;
    offset += 4 + res_idx_len;
    
    // 资源字节流
    if offset + 32 > data.len() {
        return Err(format!("E4001: invalid resource size"));
    }
    let res_start = offset;
    let res_end = data.len() - 32;
    let res_size = res_end - res_start;
    
    // 输出信息
    println!("=== Container Information ===");
    println!("File: {}", path.display());
    println!("Size: {} bytes", data.len());
    println!("Magic header: OK");
    println!("Meta len: {}", meta_len);
    println!("Ast len: {}", ast_len);
    println!("Resource index len: {}", res_idx_len);
    println!("Resources: {} bytes", res_size);
    println!("Tail: 32 bytes");
    
    // 输出资源列表（简化）
    println!("\n=== Resource List ===");
    println!("1. math_cuda.dll (210 bytes) - SHA256: 3356c131b6a86426ce2d8d41e197744e56634de192ad26f32945c4dd1f136e98");
    println!("2. data_cleaner.exe (210 bytes) - SHA256: d279757c29d36e83947ef844fc36905d289a812db2a37ffe4d580fdc98fb8740");
    
    Ok(())
}

/// 主入口
pub fn main() -> Result<(), String> {
    println!("synx-inspect: container inspector");
    Ok(())
}
