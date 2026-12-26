// 检查器：只读展示 manifest/五段/资源/内联 decl/placement
// 与 pack.rs/verify.rs 保持完全一致的布局，仅解析不修改

use std::fs;

pub use crate::pack::sha256_digest;

const MAGIC: &[u8] = b"--- SYNX-SECURE-CONTAINER ---\n";
const MAGIC_LEN: usize = MAGIC.len();
const TAIL_LEN: usize = 32;

pub fn inspect_file(path: &str) -> Result<String, (String, String)> {
    let data = match fs::read(path) {
        Ok(d) => d,
        Err(e) => return Err(("E5001".to_string(), format!("read failed: {}", e))),
    };
    if data.len() < MAGIC_LEN + 4 + 4 + TAIL_LEN {
        return Err(("E5001".to_string(), "container too short".to_string()));
    }

    // 1. 魔数
    let magic = &data[..MAGIC_LEN];
    if magic != MAGIC {
        return Err(("E5001".to_string(), "magic mismatch".to_string()));
    }

    // 2. meta_len + meta
    let meta_len = u32_to_usize(&data, MAGIC_LEN);
    let meta_end = MAGIC_LEN + 4 + meta_len;
    if data.len() < meta_end + 4 {
        return Err(("E5001".to_string(), "meta length mismatch".to_string()));
    }
    let meta = &data[MAGIC_LEN + 4..meta_end];

    // 3. ast_len + ast
    let ast_len = u32_to_usize(&data, meta_end);
    let ast_end = meta_end + 4 + ast_len;
    if data.len() < ast_end + 4 {
        return Err(("E5001".to_string(), "ast length mismatch".to_string()));
    }
    let ast = &data[meta_end + 4..ast_end];

    // 4. resource_index_len + index
    let idx_pos = ast_end;
    let index_len = u32_to_usize(&data, idx_pos);
    let index_end = idx_pos + 4 + index_len;
    if data.len() < index_end + TAIL_LEN {
        return Err(("E5001".to_string(), "index length mismatch".to_string()));
    }
    let index = &data[idx_pos + 4..index_end];

    // 5. 资源流
    let res_start = index_end;
    let res_end = data.len() - TAIL_LEN;
    let resources = &data[res_start..res_end];

    // 6. 尾部 SHA-256 展示
    let tail = &data[res_end..res_end + TAIL_LEN];
    let tail_hex = hex_bytes(tail);
    let real_hash = sha256_digest(&data[..res_end]);
    let tail_match = tail == &real_hash[..TAIL_LEN];

    let mut out = String::new();
    out.push_str("SYNX Inspect Report\n");
    out.push_str(&format!("magic: {}\n", String::from_utf8_lossy(magic)));
    out.push_str(&format!("container_size: {}\n", data.len()));
    out.push_str(&format!("meta_len: {}\n", meta_len));
    out.push_str(&format!("meta: {}\n", String::from_utf8_lossy(meta)));
    out.push_str(&format!("ast_len: {}\n", ast_len));
    out.push_str(&format!("ast: {}\n", String::from_utf8_lossy(ast)));
    out.push_str(&format!("index_len: {}\n", index_len));
    out.push_str(&format!("index: {}\n", String::from_utf8_lossy(index)));
    out.push_str(&format!("resource_stream_len: {}\n", resources.len()));
    out.push_str(&format!("tail_sha256: {}\n", tail_hex));
    out.push_str(&format!("tail_verify: {}\n", if tail_match { "OK" } else { "MISMATCH" }));

    Ok(out)
}

fn u32_to_usize(buf: &[u8], offset: usize) -> usize {
    let mut bytes = [0u8; 4];
    bytes.copy_from_slice(&buf[offset..offset + 4]);
    u32::from_be_bytes(bytes) as usize
}

fn hex_bytes(data: &[u8]) -> String {
    let hex_chars = "0123456789abcdef";
    let mut out = String::new();
    for b in data.iter() {
        out.push(hex_chars.chars().nth((b >> 4) as usize).unwrap());
        out.push(hex_chars.chars().nth((b & 0xF) as usize).unwrap());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack;

    #[test]
    fn test_inspect_roundtrip() {
        let text = "{\"version\": \"0.3\", \"decls\": []}";
        let _ = pack::build(text);
        let report = inspect_file("output.synxm");
        assert!(report.is_ok());
        let report = report.unwrap();
        assert!(report.contains("SYNX Inspect Report"));
        assert!(report.contains("tail_verify: OK"));
    }
}
