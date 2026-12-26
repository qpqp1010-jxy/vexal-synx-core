/// SYNX 错误码表

pub const E0001: &str = "E0001";
pub const E1001: &str = "E1001";
pub const E1002: &str = "E1002";
pub const E1003: &str = "E1003";
pub const E2001: &str = "E2001";
pub const E2002: &str = "E2002";
pub const E2003: &str = "E2003";
pub const E3001: &str = "E3001";
pub const E4001: &str = "E4001";
pub const E5001: &str = "E5001";
pub const E9005: &str = "E9005";

/// 所有有效的错误码
pub const SYNX_ERROR_CODES: [&str; 14] = [
    E0001, E1001, E1002, E1003, E2001, E2002, E2003, E2004, E2005, E2006, E3001, E4001, E5001, E9005,
];

/// 错误码含义表
pub const SYNX_ERROR_MEANINGS: [(&str, &str); 14] = [
    (E0001, "语法错误"),
    (E1001, "非法后缀/编码"),
    (E1002, "文件不存在"),
    (E1003, "物理文件名含中文"),
    (E2001, ".synxdecl 格式错误"),
    (E2002, "缺少 .synxdecl"),
    (E2003, "函数不在白名单"),
    (E2004, "exe 未声明 main"),
    (E2005, "kernel 未导入依赖"),
    (E2006, "IR 非法 placement/设备"),
    (E3001, "权限声明非法或不匹配"),
    (E4001, "容器写入/解析失败"),
    (E5001, "哈希校验失败"),
    (E9005, "缺少权限声明"),
];

/// 获取错误码含义
pub fn error_code_name(code: &str) -> Result<&str, String> {
    for (c, name) in &SYNX_ERROR_MEANINGS {
        if *c == code {
            return Ok(*name);
        }
    }
    Err(format!("Unknown error code: {}", code))
}

/// 检查错误码是否有效
pub fn error_code_exists(code: &str) -> bool {
    SYNX_ERROR_CODES.contains(&code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_code_exists() {
        assert!(error_code_exists(E0001));
        assert!(error_code_exists(E9005));
        assert!(!error_code_exists("E9999"));
    }

    #[test]
    fn test_error_code_name() {
        assert_eq!(error_code_name(E0001).unwrap(), "语法错误");
        assert_eq!(error_code_name(E9005).unwrap(), "缺少权限声明");
        assert!(error_code_name("unknown").is_err());
    }

    #[test]
    fn test_all_error_codes() {
        assert_eq!(SYNX_ERROR_CODES.len(), 14);
        for code in &SYNX_ERROR_CODES {
            assert!(error_code_exists(code));
        }
    }
}
