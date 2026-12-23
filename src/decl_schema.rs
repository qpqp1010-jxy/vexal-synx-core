/// SYNX .synxdecl schema 校验器

use std::path::Path;

/// 必填字段（DLL）
pub const DLL_REQUIRED_FIELDS: &[&str] = &[
    "schema_version",
    "name",
    "kind",
    "abi",
    "arch",
    "exports",
    "imports",
    "sha256",
    "permissions",
    "display_name",
    "reason",
    "guarantee",
];

/// 必填字段（EXE）
pub const EXE_REQUIRED_FIELDS: &[&str] = &[
    "schema_version",
    "name",
    "kind",
    "arch",
    "sha256",
    "permissions",
    "display_name",
    "reason",
    "guarantee",
];

/// 合法 kind 值
pub const VALID_KINDS: &[&str] = &["dll", "exe"];

/// 合法 abi 值
pub const VALID_ABIS: &[&str] = &["cdecl", "stdcall", "thiscall", "fastcall"];

/// 合法 arch 值
pub const VALID_ARCHS: &[&str] = &["x64", "arm64"];

/// .synxdecl 数据模型
#[derive(Debug, Clone)]
pub struct DeclSchema {
    pub schema_version: String,
    pub name: String,
    pub kind: String,
    pub abi: Option<String>,
    pub arch: String,
    pub exports: Vec<String>,
    pub imports: Vec<String>,
    pub sha256: String,
    pub permissions: Vec<String>,
    pub display_name: String,
    pub reason: String,
    pub guarantee: String,
    pub args_schema: Option<String>,
    pub stdio_protocol: Option<String>,
    pub timeout_ms: Option<u64>,
}

impl DeclSchema {
    /// 校验 .synxdecl 数据
    pub fn validate(&self, path: Option<&Path>) -> Vec<String> {
        let mut errors = Vec::new();

        if self.schema_version != "0.2" {
            errors.push(format!("schema_version must be '0.2', got: {}", self.schema_version));
        }

        let expected_name = match path {
            Some(p) => p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            None => String::new(),
        };
        if !expected_name.is_empty() && self.name != expected_name {
            errors.push(format!("name must be '{}' as physical file name, got: {}", expected_name, self.name));
        }

        if !VALID_KINDS.contains(&self.kind.as_str()) {
            errors.push(format!("kind must be 'dll' or 'exe', got: {}", self.kind));
        }

        if self.kind == "exe" {
            if self.abi.is_some() {
                errors.push("EXE does not need abi field".to_string());
            }
            if !self.exports.is_empty() {
                errors.push("EXE does not need exports field".to_string());
            }
        }

        if let Some(abi) = &self.abi {
            if !VALID_ABIS.contains(&abi.as_str()) {
                errors.push(format!("abi must be one of {:?}, got: {}", VALID_ABIS, abi));
            }
        }

        if !VALID_ARCHS.contains(&self.arch.as_str()) {
            errors.push(format!("arch must be one of {:?}, got: {}", VALID_ARCHS, self.arch));
        }

        if self.sha256.is_empty() || self.sha256.len() != 64 {
            errors.push("sha256 must be 64 characters".to_string());
        } else if !self.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
            errors.push("sha256 must be lowercase hex characters".to_string());
        }

        for perm in &self.permissions {
            if perm.is_empty() {
                errors.push("permissions must be non-empty strings".to_string());
            }
        }

        if self.display_name.is_empty() {
            errors.push("missing required field display_name".to_string());
        }
        if self.reason.is_empty() {
            errors.push("missing required field reason".to_string());
        }
        if self.guarantee.is_empty() {
            errors.push("missing required field guarantee".to_string());
        }

        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decl_schema_validation() {
        let decl = DeclSchema {
            schema_version: "0.2".to_string(),
            name: "math_cuda.dll".to_string(),
            kind: "dll".to_string(),
            abi: Some("cdecl".to_string()),
            arch: "x64".to_string(),
            exports: vec!["matmul".to_string(), "transpose".to_string()],
            imports: vec!["kernel32.dll".to_string()],
            sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string(),
            permissions: vec!["external_exec".to_string()],
            display_name: "矩阵加速库".to_string(),
            reason: "底层矩阵计算".to_string(),
            guarantee: "仅读取显存".to_string(),
            args_schema: None,
            stdio_protocol: None,
            timeout_ms: None,
        };

        let errors = decl.validate(Some(Path::new("math_cuda.dll")));
        assert!(errors.is_empty(), "expected no errors: {:?}", errors);

        let errors = decl.validate(Some(Path::new("math_cuda/dll")));
        assert!(!errors.is_empty(), "expected name mismatch");
    }
}
