// 验证器：校验 .synxm 容器格式
// 仅使用 Rust 标准库；与 pack.rs 保持完全一致的三段/五段布局：
//   [1] 魔数头 30B
//   [2] meta_len + meta JSON
//   [3] ast_len + ast JSON（Base64 编码前文本，规范写法）
//   [4] resource_index_len + index JSON
//   [5] 资源流（按索引连续排列，本段只读布局）
//   [6] 尾部 32B 全局 SHA256
// E5001: 魔数/长度/段/哈希校验失败
// E4001: 段长度/偏移/索引异常

use std::fs;

pub use crate::pack::sha256_digest;

// 魔数头：与 pack.rs 严格一致，30 bytes
const MAGIC: &[u8] = b"--- SYNX-SECURE-CONTAINER ---\n";
const MAGIC_LEN: usize = MAGIC.len();
const TAIL_LEN: usize = 32;

// E5001: 容器结构或哈希不匹配
pub fn verify_file(bin_path: &str) -> Result<(), (String, String)> {
    let data = match fs::read(bin_path) {
        Ok(d) => d,
        Err(e) => return Err(("E5001".to_string(), format!("read failed: {}", e))),
    };
    if data.len() < MAGIC_LEN + 4 + 4 + TAIL_LEN {
        return Err(("E5001".to_string(), "container too short".to_string()));
    }

    // 1. 魔数校验
    if &data[..MAGIC_LEN] != MAGIC {
        return Err(("E5001".to_string(), "magic mismatch".to_string()));
    }

    // 2. meta_len + 元数据段
    let meta_len = read_u32(&data, MAGIC_LEN) as usize;
    let meta_end = MAGIC_LEN + 4 + meta_len;
    if data.len() < meta_end + 4 {
        return Err(("E4001".to_string(), "meta length mismatch".to_string()));
    }
    let meta = &data[MAGIC_LEN + 4..meta_end];

    // 3. ast_len + AST 段
    let ast_len = read_u32(&data, meta_end) as usize;
    let ast_end = meta_end + 4 + ast_len;
    if data.len() < ast_end + 4 {
        return Err(("E4001".to_string(), "ast length mismatch".to_string()));
    }
    let ast = &data[meta_end + 4..ast_end];

    // 4. resource_index_len + 资源索引段
    let idx_pos = ast_end;
    let index_len = read_u32(&data, idx_pos) as usize;
    let index_end = idx_pos + 4 + index_len;
    if data.len() < index_end + TAIL_LEN {
        return Err(("E4001".to_string(), "index length mismatch".to_string()));
    }
    let index = &data[idx_pos + 4..index_end];

    // 5. 资源流 = index_end .. 尾部起点
    let res_start = index_end;
    let res_end = data.len() - TAIL_LEN;
    if res_end < res_start {
        return Err(("E4001".to_string(), "resource stream overflow".to_string()));
    }
    let _resources = &data[res_start..res_end];

    // 6. 尾部 SHA256：覆盖前面所有字节
    let tail = &data[res_end..res_end + TAIL_LEN];
    let hashed = sha256_digest(&data[..res_end]);
    if tail != &hashed[..TAIL_LEN] {
        return Err(("E5001".to_string(), "tail hash mismatch".to_string()));
    }

    // 7. 校验元数据/索引内 key 存在性（不依赖 serde_json）
    let meta_ok = meta_str_has(meta, "container_version")
        && meta_str_has(meta, "toolchain_version")
        && meta_str_has(meta, "target");
    if !meta_ok {
        return Err(("E5001".to_string(), "meta JSON missing key".to_string()));
    }
    let idx_ok = index_str_has(index, "resources");
    if !idx_ok {
        return Err(("E5001".to_string(), "index JSON missing key".to_string()));
    }

    // 8. 资源内联 decl 基本结构
    let decl_ok = index_str_has(index, "decl") && index_str_has(index, "sha256");
    if !decl_ok {
        return Err(("E5001".to_string(), "index decl missing".to_string()));
    }

    Ok(())
}

fn read_u32(buf: &[u8], offset: usize) -> u32 {
    let mut bytes = [0u8; 4];
    bytes.copy_from_slice(&buf[offset..offset + 4]);
    u32::from_be_bytes(bytes)
}

fn meta_str_has(data: &[u8], key: &str) -> bool {
    let payload = std::str::from_utf8(data).unwrap_or("");
    let needle = format!("\"{}\"", key);
    payload.find(needle.as_str()).is_some()
}

fn index_str_has(data: &[u8], key: &str) -> bool {
    let payload = std::str::from_utf8(data).unwrap_or("");
    let needle = format!("\"{}\"", key);
    payload.find(needle.as_str()).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_magic_len() {
        assert_eq!(MAGIC.len(), 30);
        assert_eq!(TAIL_LEN, 32);
    }
}
