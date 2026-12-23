use std::fs;
use std::path::PathBuf;

#[test]
fn test_complete_container_build() {
    // 1. 创建元数据
    let metadata = synx_tool::container::Metadata {
        container_version: "0.2".to_string(),
        toolchain_version: "0.1.0".to_string(),
        target: "windows-x64".to_string(),
        source_file: "test.synx".to_string(),
        permissions: vec!["external_bin:external_exec".to_string()],
        dependencies: vec![
            synx_tool::container::DependencyItem {
                name: "math_cuda.dll".to_string(),
                kind: "dll".to_string(),
                display_name: "矩阵加速库".to_string(),
                reason: "底层矩阵计算".to_string(),
                guarantee: "仅读取显存".to_string(),
                sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string(),
                decl: "math_cuda.synxdecl".to_string(),
            },
            synx_tool::container::DependencyItem {
                name: "data_cleaner.exe".to_string(),
                kind: "exe".to_string(),
                display_name: "数据清理工具".to_string(),
                reason: "本地数据清洗".to_string(),
                guarantee: "仅操作本地文件".to_string(),
                sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string(),
                decl: "data_cleaner.synxdecl".to_string(),
            },
        ],
        exports: vec!["matmul".to_string(), "transpose".to_string()],
        created_at: "2026-01-01 00:00:00".to_string(),
    };

    // 2. 创建 AST
    let ast = "ast content";

    // 3. 创建资源
    let resources = vec![1, 2, 3, 4];

    // 4. 创建资源索引表
    let resource_index = synx_tool::container::ResourceIndex {
        resources: vec![
            synx_tool::container::ResourceItem {
                name: "math_cuda.dll".to_string(),
                kind: "dll".to_string(),
                offset: 0,
                size: 4,
                sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string(),
                decl: "decl json for math_cuda".to_string(),
            },
            synx_tool::container::ResourceItem {
                name: "data_cleaner.exe".to_string(),
                kind: "exe".to_string(),
                offset: 4,
                size: 4,
                sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string(),
                decl: "decl json for data_cleaner".to_string(),
            },
        ],
    };

    // 5. 创建容器
    let data = synx_tool::container::create_container(&metadata, ast, &resources, &resource_index).unwrap();
    
    // 6. 保存文件
    fs::write("test_output.synxm", &data).unwrap();

    // 7. 验证长度
    assert!(data.len() > 0);

    // 验证魔数头
    let magic_len = synx_tool::container::MAGIC_HEADER.len();
    assert_eq!(&data[0..magic_len], synx_tool::container::MAGIC_HEADER.as_bytes());

    // 验证元数据段长度
    let meta_len = u32::from_be_bytes(data[magic_len..magic_len+4].try_into().unwrap()) as usize;
    assert!(meta_len > 0);
}

#[test]
fn test_decl_schema_validation() {
    let decl = synx_tool::decl_schema::DeclSchema {
        schema_version: "0.2".to_string(),
        name: "math_cuda.dll".to_string(),
        kind: "dll".to_string(),
        abi: Some("cdecl".to_string()),
        arch: "x64".to_string(),
        exports: vec!["matmul".to_string(), "transpose".to_string()],
        imports: vec!["kernel32.dll".to_string()],
        sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string(),
        permissions: vec!["external_exec".to_string()],
        display_name: "矩阵加速库".to_string(),
        reason: "底层矩阵计算".to_string(),
        guarantee: "仅读取显存".to_string(),
        args_schema: None,
        stdio_protocol: None,
        timeout_ms: None,
    };

    let errors = decl.validate(Some(std::path::Path::new("math_cuda.dll")));
    assert!(errors.is_empty(), "expected no errors: {:?}", errors);
}

#[test]
fn test_permission_validation() {
    assert!(synx_tool::permission::validate_permission_decl("external_bin", "external_exec"));
    assert!(synx_tool::permission::validate_permission_decl("external_dll", "external_exec"));
    assert!(!synx_tool::permission::validate_permission_decl("external_bin", "external_read"));
}

#[test]
fn test_error_codes() {
    assert_eq!(synx_tool::errors::E9005, "E9005");
    assert_eq!(synx_tool::errors::E3001, "E3001");
    assert_eq!(synx_tool::errors::E2002, "E2002");
    assert_eq!(synx_tool::errors::E1003, "E1003");
    assert_eq!(synx_tool::errors::E5001, "E5001");
}

#[test]
fn test_zero_trust_validation() {
    assert!(synx_tool::zero_trust::validate_dependency_path(std::path::Path::new("C:\\Windows\\test.exe")).is_ok());
    assert!(synx_tool::zero_trust::validate_dependency_path(std::path::Path::new("../relative.exe")).is_err());
}

#[test]
fn test_import_grammar() {
    let result = synx_tool::import_grammar::parse_import("import std.math").unwrap();
    assert!(matches!(result.import_type, synx_tool::import_grammar::ImportType::Std(_)));
    assert_eq!(result.name, "std.math");
    assert!(result.is_reserved);

    let result = synx_tool::import_grammar::parse_import("import sdd.audio").unwrap();
    assert!(matches!(result.import_type, synx_tool::import_grammar::ImportType::Sdd(_)));

    let result = synx_tool::import_grammar::parse_import("import other.pkg").unwrap();
    assert!(matches!(result.import_type, synx_tool::import_grammar::ImportType::Other(_)));

    assert!(synx_tool::import_grammar::parse_import("invalid").is_err());
}

#[test]
fn test_local_api_config() {
    let config = synx_tool::local_api::LocalApiConfig::default_config();
    assert_eq!(config.host, "127.0.0.1");
    assert_eq!(config.port, 3000);
}
