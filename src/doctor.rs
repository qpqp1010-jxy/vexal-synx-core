use std::fs;
use std::path::Path;

// 医生检查：工具链 exe/测试资源/权限/白名单/.synxdecl
// 真实检查每一类依赖项，失败则返回具体错误码

fn dir_exists(p: &str) -> bool {
    Path::new(p).exists()
}

// 从给定目录向上（含本级）搜索 synx-tool.exe
fn find_tool_exe(start: &str) -> Option<String> {
    let mut dir = start.to_string();
    loop {
        let p = format!("{}{}synx-tool.exe", dir, std::path::MAIN_SEPARATOR);
        if dir_exists(&p) {
            return Some(p);
        }
        // 向上走一级
        let parent = std::path::Path::new(&dir).parent();
        match parent {
            Some(pd) if !pd.display().to_string().is_empty() => dir = pd.display().to_string(),
            _ => break,
        }
    }
    None
}

pub fn doctor(dir: &str) -> Result<(), (String, String)> {
    let mut errors: Vec<(String, String)> = Vec::new();

    // 1. 检查工具链 exe
    let own_dir = std::env::current_exe()
        .map(|p| p.parent().unwrap().display().to_string())
        .unwrap_or_default();
    if find_tool_exe(&own_dir).is_none() && find_tool_exe(dir).is_none() {
        errors.push(("E6001".to_string(), "toolchain exe not found".to_string()));
    }

    // 2. 检查测试资源（examples/math_cuda.synx）
    let test_resource = format!("{}{}examples{}math_cuda.synx", dir, std::path::MAIN_SEPARATOR, std::path::MAIN_SEPARATOR);
    if !Path::new(&test_resource).exists() {
        errors.push(("E6002".to_string(), "test resource not found".to_string()));
    }

    // 3. 检查 .synxdecl 文件
    let decl_files = [
        "math_cuda",
        "data_cleaner",
    ];
    for decl_name in decl_files.iter() {
        let decl_path = format!("{}{}examples{}{}.synxdecl", dir, std::path::MAIN_SEPARATOR, std::path::MAIN_SEPARATOR, decl_name);
        if !Path::new(&decl_path).exists() {
            errors.push(("E6003".to_string(), format!("{}.synxdecl not found", decl_name)));
        }
    }

    // 4. 检查权限声明（kernel internal / exe external_bin / dll external_dll 均可）
    let example_file = format!("{}{}examples{}test_ok.ast.json", dir, std::path::MAIN_SEPARATOR, std::path::MAIN_SEPARATOR);
    if let Ok(text) = fs::read_to_string(&example_file) {
        if !text.contains("external_dll") && !text.contains("external_bin") && !text.contains("internal") {
            errors.push(("E6004".to_string(), "permission not declared".to_string()));
        }
        // 5. 检查导出的白名单（matmul）
        if !text.contains("matmul") {
            errors.push(("E6005".to_string(), "export whitelist function not found".to_string()));
        }
    } else {
        errors.push(("E6006".to_string(), "permission file not found".to_string()));
    }

    // 精确报告 E6003：依赖的 decl 检查先于资源检查
    if errors.iter().any(|(c, _)| c == "E6003") {
        let decl_path = format!("{}{}examples{}{}.synxdecl", dir, std::path::MAIN_SEPARATOR, std::path::MAIN_SEPARATOR, "math_cuda");
        if !Path::new(&decl_path).exists() {
            return Err(("E6003".to_string(), "math_cuda.synxdecl not found".to_string()));
        }
    }

    if !errors.is_empty() {
        return Err(errors[0].clone());
    }

    Ok(())
}
