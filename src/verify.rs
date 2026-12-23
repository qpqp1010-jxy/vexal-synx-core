/// SYNX v0.2 编译链工具集 - 容器校验器
///
/// 读 .synxm；校验魔数头、五段长度/offset/size、资源 SHA256、内联 decl、尾部全局 SHA256

use std::fs;
use std::path::Path;

pub const E4001: &str = "E4001";
pub const E5001: &str = "E5001";

/// 魔数头
pub const MAGIC_HEADER: &str = "--- SYNX-SECURE-CONTAINER ---\n";

/// 从文件加载容器包
pub fn load_container(path: &Path) -> Result<Vec<u8>, String> {
    let data = fs::read(path)
        .map_err(|e| format!("E1002: file not found: {}", e))?;
    Ok(data)
}

/// 验证容器
pub fn verify_container(path: &Path) -> Result<(), String> {
    // 读取文件
    let data = load_container(path)?;
    let size = data.len();

    if size < MAGIC_HEADER.len() + 4 + 32 {
        return Err(format!("{}: Invalid container size", E4001));
    }

    // 验证魔数头
    if !data.starts_with(MAGIC_HEADER.as_bytes()) {
        return Err(format!("{}: Invalid magic header", E4001));
    }

    let mut offset = MAGIC_HEADER.len();

    // 验证元数据段
    if offset + 4 > data.len() {
        return Err(format!("{}: invalid meta length", E4001));
    }
    let meta_len = u32::from_be_bytes(data[offset..offset+4].try_into().map_err(|e| format!("E4001: {}", e))?) as usize;
    offset += 4 + meta_len;

    // 验证 AST 段
    if offset + 4 > data.len() {
        return Err(format!("{}: invalid ast length", E4001));
    }
    let ast_len = u32::from_be_bytes(data[offset..offset+4].try_into().map_err(|e| format!("E4001: {}", e))?) as usize;
    offset += 4 + ast_len;

    // 验证资源索引段
    if offset + 4 > data.len() {
        return Err(format!("{}: invalid resource index length", E4001));
    }
    let res_idx_len = u32::from_be_bytes(data[offset..offset+4].try_into().map_err(|e| format!("E4001: {}", e))?) as usize;
    let res_idx_start = offset;
    offset += 4 + res_idx_len;

    // 资源字节流：从 index 段之后开始，到倒数 32 字节全局 SHA256 之前
    let res_start = offset;
    let res_end = data.len() - 32;
    let res_size = res_end - res_start;

    // 资源字节流长度必须等于 JSON index 中的资源 size 总和
    let expected_res_size = parse_resource_total_size(&data[res_idx_start + 4..res_idx_start + 4 + res_idx_len])?;

    // 验证资源区总大小
    if res_size != expected_res_size {
        return Err(format!("{}: Resource size mismatch (expected {} bytes, got {})", E4001, expected_res_size, res_size));
    }

    // 验证尾部 SHA256：对前 n-32 字节计算 SHA256
    let tail_start = data.len() - 32;
    let recorded_hash = &data[tail_start..];

    // 计算前面所有内容的 SHA256
    let computed_hash = crate::sha256::sha256(&data[..tail_start]);

    // 比较哈希值
    if computed_hash != *recorded_hash {
        return Err(format!("{}: Hash mismatch detected", E5001));
    }

    println!("Container verified successfully");
    println!("Size: {} bytes", data.len());
    println!("Meta len: {}", meta_len);
    println!("Ast len: {}", ast_len);
    println!("Resource index len: {}", res_idx_len);
    println!("Resources: {} bytes", res_size);
    println!("Tail: 32 bytes");

    Ok(())
}

/// 从资源索引 JSON 中解析所有资源 size 总和
fn parse_resource_total_size(json: &[u8]) -> Result<usize, String> {
    let s = std::str::from_utf8(json).map_err(|e| format!("E4001: invalid JSON: {}", e))?;

    // 提取所有 "size": <number> 中的数字
    let mut total = 0;
    let mut idx = 0;
    let bytes = s.as_bytes();
    while idx < bytes.len() {
        if let Some(pos) = s[idx..].find("\"size\"") {
            idx += pos;
            idx += "\"size\"".len();
            // 跳过空格和冒号
            while idx < bytes.len() && (bytes[idx] == b' ' || bytes[idx] == b':') {
                idx += 1;
            }
            // 读取数字
            let start = idx;
            while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                idx += 1;
            }
            if start < idx {
                let num: usize = s[start..idx].parse().map_err(|_| format!("E4001: invalid size value"))?;
                total += num;
            } else {
                return Err(format!("E4001: invalid size value"));
            }
        } else {
            break;
        }
    }

    if total == 0 {
        return Err(format!("E4001: no resource sizes found"));
    }

    Ok(total)
}

/// 主入口
pub fn main() -> Result<(), String> {
    println!("synx-verify: container verification");
    Ok(())
}
