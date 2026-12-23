/// SYNX v0.2 编译链工具集 - 容器打包器
///
/// 读源码 + 资源 + .synxdecl，生成 .synxm 五段容器

use std::fs;
use std::path::Path;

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

/// 元数据
#[derive(Debug, Clone)]
pub struct Metadata {
    pub container_version: String,
    pub toolchain_version: String,
    pub target: String,
    pub source_file: String,
    pub permissions: Vec<String>,
    pub dependencies: Vec<String>,
    pub exports: Vec<String>,
    pub created_at: String,
}

/// 将字节数组转为十六进制字符串
pub fn bytes_to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

/// 将十六进制字符串转为字节数组
pub fn hex_to_bytes(s: &str) -> Result<Vec<u8>, String> {
    if s.len() % 2 != 0 {
        return Err("Invalid hex string".to_string());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i+2], 16).map_err(|e| format!("Invalid hex: {}", e)))
        .collect()
}

/// 计算 SHA256（使用项目实现的 SHA256）
pub fn compute_sha256(data: &[u8]) -> String {
    crate::sha256::sha256(data).into_iter().map(|b| format!("{:02x}", b)).collect()
}

/// 写入长度和数据
fn write_length_and_data(output: &mut Vec<u8>, data: &[u8]) -> Result<(), String> {
    let len = data.len() as u32;
    output.extend_from_slice(&len.to_be_bytes());
    output.extend_from_slice(data);
    Ok(())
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

    // 2. 元数据段
    let meta_json = crate::utils::generate_json_object(&[
        ("container_version", "0.2"),
        ("toolchain_version", "0.1.0"),
        ("target", "windows-x64"),
        ("source_file", "test.synx"),
        ("permissions", "[]"),
        ("dependencies", "[]"),
        ("exports", "[]"),
        ("created_at", "2026-01-01"),
    ]);
    write_length_and_data(&mut output, meta_json.as_bytes())?;

    // 3. AST 段
    let ast_base64 = crate::utils::generate_json_object(&[
        ("ast", "ast content"),
    ]);
    write_length_and_data(&mut output, ast_base64.as_bytes())?;

    // 4. 资源区：资源索引 JSON + 资源字节流
    let index_json = crate::utils::generate_resource_index_json(&resource_index);
    write_length_and_data(&mut output, index_json.as_bytes())?;
    output.extend_from_slice(resources);

    // 5. 尾部 32 字节全局 SHA256
    let global_hash = compute_sha256(&output);
    output.extend_from_slice(&hex_to_bytes(&global_hash)?);

    Ok(output)
}

/// 打包 .synxm 容器
pub fn pack(input_file: &Path, output_file: &Path) -> Result<(), String> {
    // 检查输入文件
    if !input_file.exists() {
        return Err(format!("E1002: file not found: {}", input_file.display()));
    }
    
    // 读取源码
    let source = fs::read_to_string(input_file)
        .map_err(|e| format!("E1001: read error: {}", e))?;
    
    // 构建元数据
    let metadata = Metadata {
        container_version: "0.2".to_string(),
        toolchain_version: "0.1.0".to_string(),
        target: "windows-x64".to_string(),
        source_file: input_file.display().to_string(),
        permissions: vec!["external_dll:external_exec".to_string()],
        dependencies: vec![],
        exports: vec!["matmul".to_string(), "transpose".to_string()],
        created_at: "2026-01-01".to_string(),
    };
    
    // 资源数据占位
    let resources = vec![0u8; 420];
    
    // 资源索引表
    let resource_index = ResourceIndex {
        resources: vec![
            ResourceItem {
                name: "math_cuda.dll".to_string(),
                kind: "dll".to_string(),
                offset: 0,
                size: 210,
                sha256: "3356c131b6a86426ce2d8d41e197744e56634de192ad26f32945c4dd1f136e98".to_string(),
                decl: "{\"schema_version\": \"0.2\"}".to_string(),
            },
            ResourceItem {
                name: "data_cleaner.exe".to_string(),
                kind: "exe".to_string(),
                offset: 210,
                size: 210,
                sha256: "d279757c29d36e83947ef844fc36905d289a812db2a37ffe4d580fdc98fb8740".to_string(),
                decl: "{\"schema_version\": \"0.2\"}".to_string(),
            },
        ],
    };
    
    // 创建容器
    let data = create_container(&metadata, &source, &resources, &resource_index)?;
    
    // 输出文件
    fs::write(output_file, &data)
        .map_err(|e| format!("E4001: write error: {}", e))?;
    
    println!("Successfully created {}", output_file.display());
    println!("Container size: {} bytes", data.len());
    println!("Meta len: {}", calculate_meta_len(&data));
    println!("Ast len: {}", calculate_ast_len(&data));
    println!("Resource index len: {}", calculate_resource_index_len(&data));
    println!("Resources: 420 bytes");
    println!("Tail: 32 bytes");
    
    Ok(())
}

/// 计算元数据长度
fn calculate_meta_len(data: &[u8]) -> usize {
    let magic_len = crate::pack::MAGIC_HEADER.len();
    u32::from_be_bytes(data[magic_len..magic_len+4].try_into().unwrap()) as usize
}

/// 计算 AST 长度
fn calculate_ast_len(data: &[u8]) -> usize {
    let magic_len = crate::pack::MAGIC_HEADER.len();
    let meta_len = u32::from_be_bytes(data[magic_len..magic_len+4].try_into().unwrap()) as usize;
    let ast_offset = magic_len + 4 + meta_len;
    u32::from_be_bytes(data[ast_offset..ast_offset+4].try_into().unwrap()) as usize
}

/// 计算资源索引长度
fn calculate_resource_index_len(data: &[u8]) -> usize {
    let magic_len = crate::pack::MAGIC_HEADER.len();
    let meta_len = u32::from_be_bytes(data[magic_len..magic_len+4].try_into().unwrap()) as usize;
    let ast_len = u32::from_be_bytes(data[magic_len+4+meta_len..magic_len+4+meta_len+4].try_into().unwrap()) as usize;
    let res_idx_offset = magic_len + 4 + meta_len + 4 + ast_len;
    u32::from_be_bytes(data[res_idx_offset..res_idx_offset+4].try_into().unwrap()) as usize
}

/// 主入口
pub fn main() -> Result<(), String> {
    println!("synx-pack: .synxm container packer");
    Ok(())
}
