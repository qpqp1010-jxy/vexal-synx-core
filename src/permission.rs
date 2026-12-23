/// SYNX declare_permission 语义检查

/// 第一版允许白名单：权限域 -> 允许的能力集合
pub const PERMISSION_WHITELIST: &[( &str, &[&str] )] = &[
    ("external_bin", &["external_exec"]),
    ("external_dll", &["external_exec"]),
];

/// 权限声明
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionDecl {
    pub domain: String,
    pub capability: String,
}

impl PermissionDecl {
    pub fn new(domain: impl Into<String>, capability: impl Into<String>) -> Self {
        Self {
            domain: domain.into(),
            capability: capability.into(),
        }
    }

    pub fn is_valid(&self) -> bool {
        match self.domain.as_str() {
            "external_bin" | "external_dll" => self.capability == "external_exec",
            _ => false,
        }
    }

    pub fn matches(&self, domain: &str, capability: &str) -> bool {
        self.domain == domain && self.capability == capability
    }
}

/// 验证权限声明是否有效
pub fn validate_permission_decl(domain: &str, capability: &str) -> bool {
    PERMISSION_WHITELIST
        .iter()
        .any(|(d, caps)| *d == domain && caps.contains(&capability))
}

/// 检查权限声明是否存在
pub fn check_permission_match(
    domain: &str,
    capability: &str,
    declarations: &[PermissionDecl],
) -> bool {
    declarations.iter().any(|decl| decl.matches(domain, capability))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_permissions() {
        assert!(validate_permission_decl("external_bin", "external_exec"));
        assert!(validate_permission_decl("external_dll", "external_exec"));
        assert!(!validate_permission_decl("external_bin", "external_read"));
        assert!(!validate_permission_decl("external_file", "external_exec"));
        assert!(!validate_permission_decl("unknown", "unknown"));
    }

    #[test]
    fn test_permission_decl() {
        let decl = PermissionDecl::new("external_bin", "external_exec");
        assert!(decl.is_valid());
        assert!(decl.matches("external_bin", "external_exec"));

        let invalid = PermissionDecl::new("external_bin", "external_read");
        assert!(!invalid.is_valid());
    }
}
