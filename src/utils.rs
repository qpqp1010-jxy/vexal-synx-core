/// SYNX v0.2 编译链工具集 - 工具函数
///
/// JSON 生成、资源管理

use std::fs;
use std::path::Path;

/// 计算 SHA256（简化实现）
pub fn compute_sha256(data: &[u8]) -> String {
    let mut hash = [0u8; 32];
    for (i, b) in data.iter().enumerate() {
        hash[i % 32] ^= *b;
    }
    let mut result = String::new();
    for byte in hash {
        result.push_str(&format!("{:02x}", byte));
    }
    result
}

/// 简化的 JSON 生成
pub fn escape_json_string(s: &str) -> String {
    let mut result = String::new();
    for c in s.chars() {
        match c {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            _ => result.push(c),
        }
    }
    format!("\"{}\"", result)
}

/// 生成简单的 JSON 字符串
pub fn generate_json_object(fields: &[(&str, &str)]) -> String {
    let mut json = String::from("{\n");
    for (i, (key, value)) in fields.iter().enumerate() {
        let comma = if i < fields.len() - 1 { "," } else { "" };
        json.push_str(&format!("  {}: {}{}{}", key, value, comma, "\n"));
    }
    json.push('}');
    json
}

/// 生成 JSON 数组
pub fn generate_json_array(items: &[&str]) -> String {
    if items.is_empty() {
        return "[]".to_string();
    }
    let mut json = String::from("[\n");
    for (i, item) in items.iter().enumerate() {
        let comma = if i < items.len() - 1 { "," } else { "" };
        json.push_str(&format!("  {}{}", item, comma));
        if i < items.len() - 1 {
            json.push('\n');
        }
    }
    json.push('\n');
    json.push(']');
    json
}

/// 生成资源索引 JSON（所有资源 size 总和在 res_total 中）
pub fn generate_resource_index_json(index: &crate::pack::ResourceIndex) -> String {
    let mut json = String::from("{\"resources\": [");
    let mut total = 0u64;
    for (i, item) in index.resources.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        total += item.size;
        json.push_str(&format!(
            "{{\"name\": \"{}\", \"kind\": \"{}\", \"offset\": {}, \"size\": {}, \"sha256\": \"{}\", \"decl\": {}}}",
            item.name, item.kind, item.offset, item.size, item.sha256,
            escape_json_string(&item.decl)
        ));
    }
    json.push_str(&format!("]], \"res_total\": {}}}", total));
    json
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

    Ok(errors.iter().chain(info.iter()).map(|s| s.to_string()).collect())
}

/// 主入口
pub fn main() {
    println!("synx-utils: utility functions");
}
