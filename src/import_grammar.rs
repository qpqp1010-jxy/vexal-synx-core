/// SYNX import std.* / sdd.* 语法占位
///
/// 第一版只留语法位，不实现包管理

/// 导入类型
#[derive(Debug, Clone)]
pub enum ImportType {
    /// std.* 官方保留
    Std(String),
    /// sdd.* 第三方导入前缀
    Sdd(String),
    /// 其他
    Other(String),
}

/// 导入解析结果
#[derive(Debug, Clone)]
pub struct ImportResult {
    pub import_type: ImportType,
    pub name: String,
    pub is_reserved: bool,
    pub message: String,
}

/// 解析 import 语句
pub fn parse_import(line: &str) -> Result<ImportResult, String> {
    if !line.starts_with("import ") {
        return Err(format!("无效的 import 语句: {}", line));
    }

    let target = line.trim_start_matches("import ").trim();
    if target.is_empty() {
        return Err("import 语句后无目标".to_string());
    }

    let (prefix, name) = match target.split_once('.') {
        Some((p, n)) => (p, n),
        None => ("", target),
    };

    match prefix {
        "std" => Ok(ImportResult {
            import_type: ImportType::Std(name.to_string()),
            name: target.to_string(),
            is_reserved: true,
            message: "标准库预留，暂未实现".to_string(),
        }),
        "sdd" => Ok(ImportResult {
            import_type: ImportType::Sdd(name.to_string()),
            name: target.to_string(),
            is_reserved: false,
            message: "第三方导入预留，暂未实现".to_string(),
        }),
        _ => Ok(ImportResult {
            import_type: ImportType::Other(name.to_string()),
            name: target.to_string(),
            is_reserved: false,
            message: "其他导入，暂未实现".to_string(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_import_parsing() {
        let result = parse_import("import std.math").unwrap();
        assert!(matches!(result.import_type, ImportType::Std(_)));
        assert_eq!(result.name, "std.math");
        assert!(result.is_reserved);

        let result = parse_import("import sdd.audio").unwrap();
        assert!(matches!(result.import_type, ImportType::Sdd(_)));

        let result = parse_import("import other.pkg").unwrap();
        assert!(matches!(result.import_type, ImportType::Other(_)));

        assert!(parse_import("invalid").is_err());
    }
}
