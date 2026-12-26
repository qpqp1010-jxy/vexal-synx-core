/// 工具函数：文件路径操作、字符串处理等

/// 判断路径是否包含中文/非 ASCII 字符
pub fn has_non_ascii_path(path: &str) -> bool {
    for c in path.chars() {
        if c > '\u{007F}' {
            return true;
        }
    }
    false
}

/// 判断路径是否合法（不含控制字符）
pub fn is_valid_path(path: &str) -> bool {
    !path.is_empty() && !path.contains('\0')
}

/// 判断字符串是否是有效的 UTF-8
pub fn is_valid_utf8(data: &[u8]) -> bool {
    std::str::from_utf8(data).is_ok()
}
