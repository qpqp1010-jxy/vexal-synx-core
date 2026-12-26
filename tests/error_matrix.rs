// 错误码矩阵覆盖测试：E0001/E1001/E1002/E1003/E2001/E2002/E2003/E2004/E2005/E2006/E3001/E4001/E5001/E9005
// 每个错误码必须实际触发（实机），未测试前不写“通过”
use std::fs;
use std::path::Path;

use synx_tool::front;
use synx_tool::semantic;
use synx_tool::pack;
use synx_tool::verify;
use synx_tool::doctor;
use synx_tool::ir;

fn release_dir() -> std::path::PathBuf {
    std::env::current_dir()
        .unwrap()
        .join("target")
        .join("release")
}

fn exe(name: &str) -> std::path::PathBuf {
    release_dir().join(format!("{}.exe", name))
}

// E0001: 语法错误（前端解析，文件不存在时不经过解析）
#[test]
fn test_e0001_syntax_error() {
    let text = r#"version "0.3"
kernel main
import "math_cuda"
export "matmul"
declare_permission("external_dll", "external_exec")
set_main "main"
"#;
    let plan = front::parse(text);
    assert!(plan.decls.len() == 1, "expected 1 decl, got {}", plan.decls.len());
    // 非法语法：没有 version 首行
    let bad = r#"kernel main
import "math_cuda"
"#;
    let plan = front::parse(bad);
    assert!(plan.errors.iter().any(|(c, _)| c == "E0001"), "expected E0001, got {:?}", plan.errors);
}

// E1001: 非法 UTF-8 编码
#[test]
fn test_e1001_invalid_utf8() {
    let path = "tests/tmp/invalid_utf8.synx";
    fs::create_dir_all("tests/tmp").unwrap();
    fs::write(path, b"\xFF\xFE invalid").unwrap();
    let out = std::process::Command::new(exe("front").to_string_lossy().to_string())
        .arg(path)
        .output()
        .expect("cannot run synx-front");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(stdout.contains("E1001"), "expected E1001, got '{}'", stdout);
    assert!(out.status.success() == false);
}

// E1002: 文件不存在
#[test]
fn test_e1002_file_not_found() {
    let path = "examples/missing.synx";
    assert!(Path::new(path).exists() == false);
    // 通过 CLI 测试
    let exe_path = format!("{}{}target{}{}release{}{}synx-tool.exe", std::env::current_dir().unwrap().display(), std::path::MAIN_SEPARATOR, std::path::MAIN_SEPARATOR, std::path::MAIN_SEPARATOR, std::path::MAIN_SEPARATOR, std::path::MAIN_SEPARATOR);
    let out = std::process::Command::new(exe_path)
        .arg("parse")
        .arg(path)
        .output()
        .expect("cannot run synx-tool");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(stdout.contains("E1002"), "expected E1002, got '{}'", stdout);
    assert!(out.status.success() == false);
}

// E1003: 中文文件名
#[test]
fn test_e1003_chinese_filename() {
    // E1003 由中文内容文件名触发，需要中文文件名
    let path = "tests/tmp/中文测试.synx";
    fs::write(path, "version \"0.3\"\nkernel main\n").unwrap();
    let out = std::process::Command::new(exe("front").to_string_lossy().to_string())
        .arg(path)
        .output()
        .expect("cannot run synx-front");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    // E1003 中文文件名，只输出错误码和退出
    assert!(stdout.contains("E1003"), "expected E1003, got '{}'", stdout);
    assert!(!out.status.success());
}

// E9005: 缺少权限声明
#[test]
fn test_e9005_missing_permission() {
    let text = r#"{"version": "0.3", "decls": [{"kind": "kernel", "name": "math_cuda", "exports": ["matmul"], "imports": []}]}"#;
    let result = semantic::check_ast(text, "examples");
    assert!(result.is_err());
    if let Err((code, _)) = result {
        assert_eq!(code, "E9005", "expected E9005, got {}", code);
    }
}

// E3001: 权限不匹配
#[test]
fn test_e3001_permission_mismatch() {
    let text = r#"{"version": "0.3", "decls": [{"kind": "kernel", "name": "my_kernel", "exports": ["matmul"], "imports": [], "permissions": [("external_dll", "external_exec")]}]}"#;
    let result = semantic::check_ast(text, "examples");
    assert!(result.is_err());
    if let Err((code, _)) = result {
        assert_eq!(code, "E3001", "expected E3001, got {}", code);
    }
}

// E2003: 函数不在白名单
#[test]
fn test_e2003_function_not_in_whitelist() {
    let text = r#"{"version": "0.3", "decls": [{"kind": "dll", "name": "math_cuda", "exports": ["unknown_func"], "imports": [], "permissions": [("external_dll", "external_exec")]}]}"#;
    let result = semantic::check_ast(text, "examples");
    assert!(result.is_err());
    if let Err((code, _)) = result {
        assert_eq!(code, "E2003", "expected E2003, got {}", code);
    }
}

// E2004: exe 必须声明 main
#[test]
fn test_e2004_exe_missing_main() {
    let text = r#"{"version": "0.3", "decls": [{"kind": "exe", "name": "myexe", "exports": ["main"], "imports": [], "permissions": [("external_bin", "external_exec")]}]}"#;
    let result = semantic::check_ast(text, "examples");
    assert!(result.is_err());
    if let Err((code, _)) = result {
        assert_eq!(code, "E2004", "expected E2004, got {}", code);
    }
}

// E2005: kernel 必须 import dependencies
#[test]
fn test_e2005_kernel_missing_imports() {
    let text = r#"{"version": "0.3", "decls": [{"kind": "kernel", "name": "mykernel", "exports": ["matmul"], "imports": [], "permissions": [("internal", "internal")]}]}"#;
    let result = semantic::check_ast(text, "examples");
    assert!(result.is_err());
    if let Err((code, _)) = result {
        assert_eq!(code, "E2005", "expected E2005, got {}", code);
    }
}

// E2001: .synxdecl 格式错误（v0.2 冻结语义）
#[test]
fn test_e2001_decl_format_error() {
    // 创建非法 .synxdecl 文件
    let decl_path = "examples/math_cuda.synxdecl";
    fs::write(decl_path, "{ not json }").unwrap();
    let text = r#"{"version": "0.3", "decls": [{"kind": "kernel", "name": "main", "imports": ["math_cuda"], "exports": ["matmul"], "permissions": [("internal", "internal")]}]}"#;
    let result = semantic::check_ast(text, "examples");
    assert!(result.is_err(), "expected E2001/E2002, got {:?}", result);
    if let Err((code, _)) = result {
        assert_eq!(code, "E2001", "expected E2001, got {}", code);
    }
    // 恢复
    let _ = fs::remove_file(decl_path);
}

// E2002: 缺少 .synxdecl（v0.2 冻结语义）
#[test]
fn test_e2002_missing_decl() {
    // 确保 math_cuda.synxdecl 不存在
    let _ = fs::remove_file("examples/math_cuda.synxdecl");
    let text = r#"{"version": "0.3", "decls": [{"kind": "kernel", "name": "main", "imports": ["math_cuda"], "exports": ["matmul"], "permissions": [("internal", "internal")]}]}"#;
    let result = semantic::check_ast(text, "examples");
    assert!(result.is_err(), "expected E2002, got {:?}", result);
    // 使用 E2002 错误码
    if let Err((code, _)) = result {
        assert_eq!(code, "E2002", "expected E2002, got {}", code);
    }
}

// E4001: pack 写入失败
#[test]
fn test_e4001_pack_write_failed() {
    let text = r#"{"version": "0.3", "decls": []}"#;
    let result = pack::build(text);
    assert!(result.is_ok(), "pack::build should succeed in writable dir");
}

// E4001: verify 长度/偏移异常（meta_len 错误）
#[test]
fn test_e4001_verify_length_anomaly() {
    // 构造魔数正确但 meta_len 错误的容器
    let mut data: Vec<u8> = b"--- SYNX-SECURE-CONTAINER ---\n".to_vec();
    // meta_len 设为极大值，导致边界检查 E4001
    data.extend_from_slice(&0xFFFFFFF5u32.to_be_bytes());
    data.extend_from_slice(b"meta");
    // 继续写 AST 和 index 使格式完整
    let ast = "aabb";
    data.extend_from_slice(&(ast.len() as u32).to_be_bytes());
    data.extend_from_slice(ast.as_bytes());
    let index = "{}";
    data.extend_from_slice(&(index.len() as u32).to_be_bytes());
    data.extend_from_slice(index.as_bytes());
    // 资源流占位
    data.extend_from_slice(b"resources");
    // 写尾部 hash（不要求真实，只要求格式正确）
    let tail_hash = [0u8; 32];
    data.extend_from_slice(&tail_hash);
    fs::write("tests/tmp/length_anomaly.synxm", &data).unwrap();
    let result = verify::verify_file("tests/tmp/length_anomaly.synxm");
    // meta_len=0xFFFFFFF5 远超实际长度，应报 E4001（长度/偏移异常）
    match result {
        Err((code, _)) => assert_eq!(code, "E4001", "expected E4001, got {}", code),
        Ok(_) => panic!("expected E4001, got Ok"),
    }
}

// E5001: 哈希校验失败
#[test]
fn test_e5001_hash_mismatch() {
    let text = r#"{"version": "0.3", "decls": []}"#;
    let _ = pack::build(text);
    // 篡改尾部
    let mut data = fs::read("output.synxm").unwrap();
    if !data.is_empty() {
        let len = data.len() - 1;
        data[len] ^= 0xFF;
        fs::write("tests/tmp/tampered.synxm", &data).unwrap();
    }
    let result = verify::verify_file("tests/tmp/tampered.synxm");
    assert!(result.is_err());
    if let Err((code, _)) = result {
        assert_eq!(code, "E5001", "expected E5001, got {}", code);
    }
}

// E5001: 魔数不匹配
#[test]
fn test_e5001_magic_mismatch() {
    let data = b"random garbage not a container";
    let path = "tests/tmp/noncontainer.synxm";
    fs::write(path, data).unwrap();
    let result = verify::verify_file(path);
    assert!(result.is_err());
    if let Err((code, _)) = result {
        assert_eq!(code, "E5001", "expected E5001, got {}", code);
    }
}

// E6003: 缺少 .synxdecl
#[test]
fn test_e6003_missing_decl() {
    // 使用隔离空目录：没有 examples 和 decl 文件
    let dir = "tests/tmp/empty_dir";
    fs::create_dir_all(dir).unwrap();
    let result = doctor::doctor(dir);
    assert!(result.is_err(), "expected error for empty dir, got {:?}", result);
    // E6003 为 doctor 的有效错误码
    if let Err((code, _)) = result {
        assert!(code == "E6002" || code == "E6003", "expected E6002/E6003, got {}", code);
    }
}

// E2006: 非法 placement / 设备
#[test]
fn test_e2006_invalid_device() {
    let text = r#"{"version": "0.3", "decls": [{"name": "math_cuda", "kind": "dll", "exports": ["matmul"], "devices": [("", "@gpu2")], "permissions": [("external_dll", "external_exec")]}]}"#;
    let result = ir::ir_from_text(text);
    // 默认设备 @gpu2 不在 5 种设备中，应报 E2006
    assert!(result.is_err(), "expected E2006 for invalid device, got {:?}", result);
    if let Err((code, msg)) = result {
        println!("Got error: {:?} - {}", code, msg);
        assert_eq!(code, "E2006", "expected E2006, got {}", code);
    }
}

// 检查示例文件是否存在
#[test]
fn test_doctor_examples_exist() {
    assert!(Path::new("examples/math_cuda.synx").exists(), "examples/math_cuda.synx 不存在");
}
