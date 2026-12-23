/// SYNX 零信任同名依赖规则

use std::path::Path;

/// 检查路径是否合法（禁止相对路径和外部文件）
pub fn validate_dependency_path(path: &Path) -> Result<(), String> {
    // 禁止相对路径
    if path.is_relative() {
        return Err(format!("禁止使用相对路径: {}", path.display()));
    }

    // 禁止包含 ".." 的路径
    let path_str = path.display().to_string();
    if path_str.contains("..") {
        return Err(format!("禁止使用 .. 路径: {}", path_str));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dependency_path_validation() {
        assert!(validate_dependency_path(Path::new("C:\\Windows\\test.exe")).is_ok());
        assert!(validate_dependency_path(Path::new("../relative.exe")).is_err());
    }
}
