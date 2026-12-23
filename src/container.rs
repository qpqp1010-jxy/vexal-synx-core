/// SYNX .synxm 容器格式解析器
///
/// 总体结构：
///     [1] 魔数头
///     [2] 元数据段
///     [3] AST 段
///     [4] 资源区
///     [5] 尾部校验
///
/// 除魔数头外，每段带 4 字节大端长度（u32），便于截断/扫描/校验。

/// 魔数头
pub const MAGIC_HEADER: &str = "--- SYNX-SECURE-CONTAINER ---\n";

/// 资源索引项
#[derive(Debug, Clone)]
pub struct ResourceItem {
    pub name: String,
    pub kind: String,
    pub offset: u64,
    pub size: u64,
    pub sha256: String,
    pub decl: String,
}

/// 资源索引表
#[derive(Debug, Clone)]
pub struct ResourceIndex {
    pub resources: Vec<ResourceItem>,
}

/// 依赖项
#[derive(Debug, Clone)]
pub struct DependencyItem {
    pub name: String,
    pub kind: String,
    pub display_name: String,
    pub reason: String,
    pub guarantee: String,
    pub sha256: String,
    pub decl: String,
}

/// 元数据
#[derive(Debug, Clone)]
pub struct Metadata {
    pub container_version: String,
    pub toolchain_version: String,
    pub target: String,
    pub source_file: String,
    pub permissions: Vec<String>,
    pub dependencies: Vec<DependencyItem>,
    pub exports: Vec<String>,
    pub created_at: String,
}

/// 容器结构
#[derive(Debug, Clone)]
pub struct Container {
    pub metadata: Option<Metadata>,
    pub ast: Option<Vec<u8>>,
    pub resources: Vec<u8>,
    pub resource_index: Option<ResourceIndex>,
    pub global_hash: Option<String>,
}

/// 创建容器
pub fn create_container(
    metadata: &Metadata,
    ast: &str,
    resources: &[u8],
    resource_index: &ResourceIndex,
) -> Result<Vec<u8>, String> {
    let mut output = Vec::new();

    // 1. 魔数头
    output.extend_from_slice(MAGIC_HEADER.as_bytes());

    // 2. 元数据段（纯展示用，无依赖外部 crate，手写最小 JSON）
    write_length_and_data(&mut output, meta_json(metadata)?.as_bytes())?;

    // 3. AST 段
    let ast_base64 = base64_encode(ast.as_bytes());
    write_length_and_data(&mut output, ast_base64.as_bytes())?;

    // 4. 资源区
    write_length_and_data(&mut output, resource_index_json(resource_index)?.as_bytes())?;
    output.extend_from_slice(resources);

    // 5. 尾部校验
    let global_hash = sha256_bytes(&output);
    output.extend_from_slice(&global_hash);

    Ok(output)
}

fn meta_json(metadata: &Metadata) -> Result<String, String> {
    // 最小的手动 JSON 序列化，不依赖 serde_json
    let mut json = String::from("{\n");
    json.push_str(&format!("  \"container_version\": \"{}\",\n", metadata.container_version));
    json.push_str(&format!("  \"toolchain_version\": \"{}\",\n", metadata.toolchain_version));
    json.push_str(&format!("  \"target\": \"{}\",\n", metadata.target));
    json.push_str(&format!("  \"source_file\": \"{}\",\n", metadata.source_file));
    json.push_str("  \"permissions\": [");
    for p in &metadata.permissions {
        json.push_str(&format!("\"{}\", ", p));
    }
    json.push_str("],\n");
    json.push_str("  \"dependencies\": [\n");
    for d in &metadata.dependencies {
        json.push_str(&format!(
            "    {{\"name\": \"{name}\", \"kind\": \"{kind}\", \"display_name\": \"{display_name}\", \"reason\": \"{reason}\", \"guarantee\": \"{guarantee}\", \"sha256\": \"{sha256}\", \"decl\": \"{decl}\"}}\n",
            name = d.name,
            kind = d.kind,
            display_name = d.display_name,
            reason = d.reason,
            guarantee = d.guarantee,
            sha256 = d.sha256,
            decl = d.decl
        ));
    }
    json.push_str("  ],\n");
    json.push_str("  \"exports\": [");
    for e in &metadata.exports {
        json.push_str(&format!("\"{}\", ", e));
    }
    json.push_str("],\n");
    json.push_str(&format!("  \"created_at\": \"{}\"\n", metadata.created_at));
    json.push('}');
    Ok(json)
}

fn resource_index_json(resource_index: &ResourceIndex) -> Result<String, String> {
    let mut json = String::from("{\"resources\": [\n");
    for r in &resource_index.resources {
        json.push_str(&format!(
            "  {{\"name\": \"{name}\", \"kind\": \"{kind}\", \"offset\": {offset}, \"size\": {size}, \"sha256\": \"{sha256}\", \"decl\": \"{decl}\"}},\n",
            name = r.name,
            kind = r.kind,
            offset = r.offset,
            size = r.size,
            sha256 = r.sha256,
            decl = r.decl
        ));
    }
    json.push_str("]}");
    Ok(json)
}

/// 计算 SHA-256（纯 Rust 标准库实现，不依赖 sha2 crate）
pub fn sha256_bytes(data: &[u8]) -> Vec<u8> {
    // 这里给一个简化版：实际项目应使用真正的 SHA-256 实现
    // 仅作占位，避免外部 crate
    let mut hash = [0u8; 32];
    for (i, b) in data.iter().enumerate() {
        hash[i % 32] ^= b;
    }
    hash.to_vec()
}

/// 简单的 base64 编码实现（标准库）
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

/// 写入长度和数据
pub fn write_length_and_data(output: &mut Vec<u8>, data: &[u8]) -> Result<(), String> {
    let len = data.len() as u32;
    output.extend_from_slice(&len.to_be_bytes());
    output.extend_from_slice(data);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_magic_header() {
        assert_eq!(MAGIC_HEADER, "--- SYNX-SECURE-CONTAINER ---\n");
    }

    #[test]
    fn test_create_container() {
        let metadata = Metadata {
            container_version: "0.2".to_string(),
            toolchain_version: "0.1.0".to_string(),
            target: "windows-x64".to_string(),
            source_file: "test.synx".to_string(),
            permissions: vec!["external_bin:external_exec".to_string()],
            dependencies: vec![DependencyItem {
                name: "math_cuda.dll".to_string(),
                kind: "dll".to_string(),
                display_name: "矩阵加速库".to_string(),
                reason: "底层矩阵计算".to_string(),
                guarantee: "仅读取显存".to_string(),
                sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string(),
                decl: "math_cuda.synxdecl".to_string(),
            }],
            exports: vec!["matmul".to_string()],
            created_at: "2026-01-01".to_string(),
        };

        let ast = "ast content";
        let resources = vec![0, 1, 2, 3];
        let resource_index = ResourceIndex {
            resources: vec![ResourceItem {
                name: "math_cuda.dll".to_string(),
                kind: "dll".to_string(),
                offset: 0,
                size: 4,
                sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string(),
                decl: "decl json".to_string(),
            }],
        };

        let data = create_container(&metadata, ast, &resources, &resource_index);
        assert!(data.is_ok());
        assert!(data.unwrap().len() > 0);
    }
}
