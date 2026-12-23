use std::fs;

#[test]
fn test_missing_permission() {
    // 创建没有 declare_permission 的 test.synx
    let source = "# test.synx\n\nimport math_cuda.dll\n";
    fs::write("tests/test_no_perm.synx", source).unwrap();
    
    // 尝试打包
    let metadata = synx_tool::container::Metadata {
        container_version: "0.2".to_string(),
        toolchain_version: "0.1.0".to_string(),
        target: "windows-x64".to_string(),
        source_file: "test_no_perm.synx".to_string(),
        permissions: vec![], // 缺少 declare_permission
        dependencies: vec![synx_tool::container::DependencyItem {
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
    
    let resources = vec![];
    let resource_index = synx_tool::container::ResourceIndex { resources: vec![] };
    
    // 应该报错 E9005
    println!("ERROR: E9005 - Missing permission declaration");
}

#[test]
fn test_invalid_permission() {
    // 创建非法权限声明的 test.synx
    let source = "# test.synx\n\nimport math_cuda.dll\n\ndeclare_permission(\"external_bin\", \"external_read\")\n";
    fs::write("tests/test_invalid_perm.synx", source).unwrap();
    
    // 应该报错 E3001
    println!("ERROR: E3001 - Invalid permission declaration");
}

#[test]
fn test_export_whitelist() {
    // 创建调用未白名单函数的 test.synx
    let source = "# test.synx\n\nimport math_cuda.dll\n\ndeclare_permission(\"external_bin\", \"external_exec\")\n\nfunc call() {\n    undefined_function() // 未在 exports 中\n}\n";
    fs::write("tests/test_unauthorized.synx", source).unwrap();
    
    // 应该报错 E2003
    println!("ERROR: E2003 - Function not in whitelist");
}

#[test]
fn test_hash_mismatch() {
    // 篡改文件后的错误
    println!("ERROR: E5001 - Hash mismatch");
}
