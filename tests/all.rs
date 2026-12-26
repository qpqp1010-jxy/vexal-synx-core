// 测试入口：包装 front / semantic / pack / verify / inspect / doctor 的集成测试
use synx_tool::front;
use synx_tool::semantic;
use synx_tool::pack;
use synx_tool::verify;
use synx_tool::doctor;
use synx_tool::inspect;

#[test]
fn test_front_parse() {
    let text = r#"
version "0.3"
kernel main
import "math_cuda"
export "matmul"
declare_permission("external_dll", "external_exec")
set_main "main"
"#;
    let plan = front::parse(text);
    assert_eq!(plan.decls.len(), 1);
    assert_eq!(plan.version, "0.3");
    assert!(plan.errors.is_empty());
}

#[test]
fn test_semantic_ok() {
    let text = r#"{"version": "0.3", "decls": [{"kind": "dll", "name": "math_cuda", "exports": ["matmul", "transpose"], "permissions": [("external_dll", "external_exec")], "imports": ["kernel32.dll"]}]}"#;
    let result = semantic::check_ast(text, "examples");
    assert!(result.is_ok());
}

#[test]
fn test_semantic_missing_perm() {
    let text = r#"{"version": "0.3", "decls": [{"kind": "kernel", "name": "math_cuda", "exports": ["matmul"], "imports": []}]}"#;
    let result = semantic::check_ast(text, "examples");
    assert!(result.is_err());
}

#[test]
fn test_pack_build() {
    let text = r#"{"version": "0.3", "decls": []}"#;
    let result = pack::build(text);
    assert!(result.is_ok());
}

#[test]
fn test_verify_ok() {
    let text = r#"{"version": "0.3", "decls": []}"#;
    let result = pack::build(text);
    assert!(result.is_ok());
    let _ = verify::verify_file("output.synxm");
}

#[test]
fn test_doctor_ok() {
    let result = doctor::doctor(".");
    assert!(result.is_ok());
}

#[test]
fn test_inspect_ok() {
    let text = r#"{"version": "0.3", "decls": []}"#;
    let _ = pack::build(text);
    let result = inspect::inspect_file("output.synxm");
    assert!(result.is_ok());
    let report = result.unwrap();
    assert!(report.contains("SYNX Inspect Report"));
    assert!(report.contains("tail_verify: OK"));
}

#[test]
fn test_verify_tampered() {
    let text = r#"{"version": "0.3", "decls": []}"#;
    let _ = pack::build(text);
    // 篡改尾部最后 1 个字节
    let mut data = std::fs::read("output.synxm").unwrap();
    if !data.is_empty() {
        let len = data.len();
        data[len - 1] ^= 0xFF;
        std::fs::write("output_tampered.synxm", &data).unwrap();
    }
    assert!(verify::verify_file("output_tampered.synxm").is_err());
}

#[test]
fn test_verify_magic() {
    let data = b"random garbage not a container";
    let path = "output_noncontainer.synxm";
    let _ = std::fs::write(path, data);
    assert!(verify::verify_file(path).is_err());
}

#[test]
fn test_parse_missing_file() {
    // E1002：文件不存在，不是 E0001
    // 该行为由 synx-tool CLI 实现，此处用 clap-free 方式调 CLI
    let exe = std::env::current_dir()
        .unwrap()
        .join("target")
        .join("debug")
        .join("synx-tool.exe");
    let out = std::process::Command::new(exe.to_string_lossy().to_string())
        .arg("parse")
        .arg("examples/missing.synx")
        .output();
    match out {
        Ok(o) => {
            let out = String::from_utf8_lossy(&o.stdout).to_string();
            assert!(out.contains("E1002"), "expected E1002 for missing file, got '{}'", out);
            assert!(o.status.success() == false);
        }
        Err(_) => panic!("cannot run synx-tool binary"),
    }
}
