// E1003 测试用例：中文文件名/路径

use std::fs;

#[test]
fn test_e1003_chinese_filename() {
    // 中文内容注入到 .synx 文本中
    let text = "
version \"0.3\"
kernel 中文文件名
";
    let plan = synx_tool::front::parse(text);
    assert!(plan.errors.iter().any(|(c, _m)| c == "E1003"), "expected E1003 for Chinese filename, got {:?}", plan.errors);
}

#[test]
fn test_e1003_no_chinese() {
    let text = "
version \"0.3\"
kernel main
";
    let plan = synx_tool::front::parse(text);
    assert!(plan.errors.is_empty(), "expected no errors, got {:?}", plan.errors);
}

#[test]
fn test_e1003_file_in_example() {
    // 创建中文文件名并存入示例目录
    let path = "examples/中文测试.synx";
    let content = "version \"0.3\"\nkernel 中文文件名\n";
    let _ = fs::write(path, content);
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            assert!(false, "cannot read chinese file: {}", e);
            return;
        }
    };
    let plan = synx_tool::front::parse(&text);
    assert!(plan.errors.iter().any(|(c, _m)| c == "E1003"), "expected E1003 for Chinese filename, got {:?}", plan.errors);
    // 清理
    let _ = fs::remove_file(path);
}
