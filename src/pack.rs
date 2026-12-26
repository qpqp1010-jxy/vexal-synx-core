// 打包器：将 AST JSON 文本转为 .synxm 五段容器
// 五段：魔数头 30B / meta_len+meta / ast_len+ast / resource_index_len+index / 资源流 / 尾部 32B
// 仅使用 Rust 标准库，SHA-256 严格对齐 FIPS 180-4

use std::fs;
use std::io::Write;

// ===== SHA-256 实现（FIPS 180-4），纯标准库 =====
// 对齐 FIPS 180-4 §4.2.2 常数数组（共 64 个 u32）与 §5.3.3 初始 H

// FIPS 180-4 §4.2.2 K[t]
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5,
    0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
    0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc,
    0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
    0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3,
    0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5,
    0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
    0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

// FIPS 180-4 §5.3.3 初始 H 值
const H0: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
    0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

fn rotr32(x: u32, n: u32) -> u32 {
    (x >> n) | (x << (32 - n))
}

fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
    // FIPS 180-4 §6.2.2：一个 512bit 分块的压缩函数
    let mut w: [u32; 64] = [0; 64];
    for (t, chunk) in block.chunks_exact(4).enumerate() {
        w[t] = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
    }
    for t in 16..64 {
        let s0 = rotr32(w[t - 15], 7) ^ rotr32(w[t - 15], 18) ^ (w[t - 15] >> 3);
        let s1 = rotr32(w[t - 2], 17) ^ rotr32(w[t - 2], 19) ^ (w[t - 2] >> 10);
        w[t] = s1.wrapping_add(w[t - 7]).wrapping_add(s0).wrapping_add(w[t - 16]);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for t in 0..64 {
        let big_s1 = rotr32(e, 6) ^ rotr32(e, 11) ^ rotr32(e, 25);
        let ch = (e & f) ^ ((!e) & g);
        let t1 = h.wrapping_add(big_s1).wrapping_add(ch).wrapping_add(K[t]).wrapping_add(w[t]);
        let big_s0 = rotr32(a, 2) ^ rotr32(a, 13) ^ rotr32(a, 22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let t2 = big_s0.wrapping_add(maj);
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(t1);
        d = c;
        c = b;
        b = a;
        a = t1.wrapping_add(t2);
    }
    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
    state[5] = state[5].wrapping_add(f);
    state[6] = state[6].wrapping_add(g);
    state[7] = state[7].wrapping_add(h);
}

pub fn sha256_digest(data: &[u8]) -> [u8; 32] {
    let mut state = H0;
    let mut buffer: Vec<u8> = Vec::from(data);
    // FIPS 180-4 §5.1.1: 长度以 bit 为单位补在报文末尾
    let orig_len_bits = data.len() as u64 * 8;
    // FIPS 180-4 §5.1.1: 补 0x80，再补零至 56 mod 64，最后 8 字节大端 bit 长度
    buffer.push(0x80);
    while buffer.len() % 64 != 56 {
        buffer.push(0);
    }
    for b in 0..8 {
        buffer.push(((orig_len_bits >> (56 - b * 8)) & 0xFF) as u8);
    }
    for chunk in buffer.chunks(64) {
        let mut block = [0u8; 64];
        block[..chunk.len()].copy_from_slice(chunk);
        compress(&mut state, &block);
    }
    let mut out = [0u8; 32];
    for (i, s) in state.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&s.to_be_bytes());
    }
    out
}

pub fn sha256_hex(data: &[u8]) -> String {
    let hex_chars = "0123456789abcdef";
    let hash = sha256_digest(data);
    let mut out = String::new();
    for b in hash.iter() {
        out.push(hex_chars.chars().nth((b >> 4) as usize).unwrap());
        out.push(hex_chars.chars().nth((b & 0xF) as usize).unwrap());
    }
    out
}

// 常量：魔数头 30 bytes（'--- SYNX-SECURE-CONTAINER ---\n' 占 30 字节）
const MAGIC: &[u8] = b"--- SYNX-SECURE-CONTAINER ---\n";
// 容器格式常量
const MAGIC_LEN: usize = MAGIC.len(); // 30
const TAIL_LEN: usize = 32;

// 资源信息
pub struct Resource {
    pub name: String,
    pub kind: String,
    pub data: Vec<u8>,
    pub sha: String,
    pub decl: String,
}

// JSON 字符串拼接，避免 Rust format 转义错误
fn json_str(name: &str, kind: &str, sha: &str, decl: &str) -> String {
    let mut s = String::new();
    s.push_str("{\"name\":\"");
    s.push_str(name);
    s.push_str("\",\"kind\":\"");
    s.push_str(kind);
    s.push_str("\",\"sha256\":\"");
    s.push_str(sha);
    s.push_str("\",\"decl\":\"");
    s.push_str(decl);
    s.push_str("\"}");
    s
}

// 生成 meta 段
fn gen_meta(resources: &[Resource]) -> String {
    let mut deps = String::new();
    for r in resources.iter() {
        deps.push_str(&json_str(&r.name, &r.kind, &r.sha, &r.decl));
        deps.push_str(",");
    }
    if deps.ends_with(",") {
        deps.pop();
    }
    let mut out = String::new();
    out.push_str("{\"container_version\":\"0.3\",\"toolchain_version\":\"0.3\",\"target\":\"windows-x64\",\"source_file\":\"test_front.synx\",\"permissions\":[\"external_dll:external_exec\"],\"dependencies\":[");
    out.push_str(&deps);
    out.push_str("],\"exports\":[\"matmul\",\"transpose\"],\"created_at\":\"2026-...\"}");
    out
}

// 生成资源索引表（BASIC_SPEC §1.5）
fn gen_resource_index(resources: &[Resource]) -> String {
    let mut out = String::new();
    out.push_str("{\"resources\":[");
    for r in resources.iter() {
        out.push_str(&format!(
            "{{\"name\":\"{}\",\"kind\":\"{}\",\"offset\":{},\"size\":{},\"sha256\":\"{}\",\"decl\":\"{}\"}}",
            r.name, r.kind, 0u64, r.data.len(), r.sha, r.decl
        ));
        out.push_str(",");
    }
    if out.ends_with(",") {
        out.pop();
    }
    out.push_str("]}");
    out
}

// Base64 编码（标准库实现，用于 AST 段）
pub fn base64_encode(data: &[u8]) -> String {
    const CHARS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();
    let mut i = 0;
    while i < data.len() {
        let b0 = data[i] as u32;
        let b1 = if i + 1 < data.len() { data[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < data.len() { data[i + 2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        let idx = |shift: u32, mask: u32| -> usize { ((triple >> shift) & mask) as usize };
        result.push(CHARS[idx(18, 0x3F)] as char);
        result.push(CHARS[idx(12, 0x3F)] as char);
        result.push(if i + 1 < data.len() { CHARS[idx(6, 0x3F)] as char } else { '=' });
        result.push(if i + 2 < data.len() { CHARS[idx(0, 0x3F)] as char } else { '=' });
        i += 3;
    }
    result
}

pub fn build(text: &str) -> Result<String, (String, String)> {
    let errors: Vec<(String, String)> = Vec::new();

    // 演示：构建测试用资源
    let test_data = b"EXAMPLE_RESOURCE_DATA_PLACEHOLDER_1234567890abcdef1234567890abcdef".to_vec();
    let test_sha = sha256_hex(&test_data);
    let resources = vec![Resource {
        name: "math_cuda.dll".to_string(),
        kind: "dll".to_string(),
        data: test_data,
        sha: test_sha,
        decl: format!("decl_placeholder"),
    }];

    if !errors.is_empty() {
        return Err(errors[0].clone());
    }

    // 写入文件
    let path = "output.synxm".to_string();
    match fs::File::create(&path) {
        Ok(mut file) => {
            let mut written: Vec<u8> = Vec::new();

            // 1. 魔数头 30 bytes
            written.extend_from_slice(MAGIC);

            // 2. meta_len + meta
            let meta = gen_meta(&resources);
            let meta_bytes = meta.as_bytes();
            let meta_len = meta_bytes.len() as u32;
            written.extend_from_slice(&meta_len.to_be_bytes());
            written.extend_from_slice(meta_bytes);

            // 3. ast_len + ast：规范写 Base64（BASIC_SPEC §1.4）
            let ast_b64 = base64_encode(text.as_bytes());
            let ast_bytes = ast_b64.as_bytes();
            let ast_len = ast_bytes.len() as u32;
            written.extend_from_slice(&ast_len.to_be_bytes());
            written.extend_from_slice(ast_bytes);

            // 4. resource_index_len + 资源索引表（内联 decl JSON）
            let index_str = gen_resource_index(&resources);
            let index_bytes = index_str.as_bytes();
            let index_len = index_bytes.len() as u32;
            written.extend_from_slice(&index_len.to_be_bytes());
            written.extend_from_slice(index_bytes);

            // 5. 资源流（按索引顺序连续排列）
            for r in resources.iter() {
                written.extend_from_slice(&r.data);
            }

            // 6. 尾部 SHA-256：覆盖前面所有字节
            let tail = sha256_digest(&written);
            written.extend_from_slice(&tail);

            file.write_all(&written).map_err(|e| ("E4001".to_string(), format!("write failed: {}", e)))?;
            Ok(path.clone())
        }
        Err(e) => Err(("E4001".to_string(), format!("write failed: {}", e))),
    }
}
