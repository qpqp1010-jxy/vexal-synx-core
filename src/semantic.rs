/// SYNX v0.2 编译链工具集 - 语义/权限/白名单校验器
///
/// 读 AST + .synxdecl，进行权限/声明/白名单校验
/// E9005 缺 declare_permission；E3001 权限非法/不匹配；E2003 函数不在白名单
/// 三者互斥，不同时上报

use std::fs;
use std::path::Path;

/// 错误码
pub const E9005: &str = "E9005";
pub const E3001: &str = "E3001";
pub const E2002: &str = "E2002";
pub const E2003: &str = "E2003";

/// 权限声明
#[derive(Debug, Clone)]
pub struct PermissionDecl {
    pub domain: String,
    pub capability: String,
    pub line: usize,
}

/// 依赖项
#[derive(Debug, Clone)]
pub struct DependencyItem {
    pub name: String,
    pub kind: String,
    pub display_name: String,
    pub reason: String,
    pub guarantee: String,
    pub sha256: String,
    pub decl: String,
    pub imports: String,
    pub exports: Vec<String>,
    pub has_permission: bool,
    pub permission_valid: bool,
    pub errors: Vec<String>,
}

/// 语义结果
#[derive(Debug, Clone)]
pub struct SemanticResult {
    pub valid: bool,
    pub errors: Vec<String>,
    pub dependencies: Vec<DependencyItem>,
}

/// 从 JSON 中提取字段值（标量）
fn extract_json_field(json: &str, field: &str) -> String {
    let key = format!("\"{}\":", field);
    if let Some(pos) = json.find(&key) {
        let start = pos + key.len();
        let end = json[start..].find(',').map(|x| start + x).unwrap_or(json.len());
        let value = &json[start..end];
        value.trim().trim_matches('"').to_string()
    } else {
        String::new()
    }
}

/// 从 JSON 中提取字段值（数组）
fn extract_json_array(json: &str, field: &str) -> Vec<String> {
    let key = format!("\"{}\":", field);
    let mut result = Vec::new();
    if let Some(pos) = json.find(&key) {
        let start = pos + key.len();
        let end = match json[start..].find(']') {
            Some(x) => start + x,
            None => json.len(),
        };
        let array = &json[start..end];
        let mut idx = 0;
        while idx < array.len() {
            if let Some(p) = array[idx..].find('"') {
                idx += p + 1;
                if idx >= array.len() { break; }
                let end2 = match array[idx..].find('"') {
                    Some(x) => idx + x,
                    None => break,
                };
                let item = array[idx..end2].trim().trim_matches('"').to_string();
                if !item.is_empty() {
                    result.push(item);
                }
                idx = end2 + 1;
            } else {
                break;
            }
        }
    }
    result
}

/// 加载 .synxdecl 文件
pub fn load_decls(base_dir: &Path) -> Result<Vec<DependencyItem>, String> {
    let mut decls = Vec::new();

    let entries = fs::read_dir(base_dir)
        .map_err(|e| format!("E1002: directory not found: {}", e))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("E1002: {}", e))?;
        let path = entry.path();
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if ext == "synxdecl" {
                let content = fs::read_to_string(&path)
                    .map_err(|e| format!("E1001: read error: {}", e))?;
                let name = extract_json_field(&content, "name");
                let kind = extract_json_field(&content, "kind");
                let sha256 = extract_json_field(&content, "sha256");
                let imports = extract_json_field(&content, "imports");
                let exports = extract_json_array(&content, "exports");

                decls.push(DependencyItem {
                    name,
                    kind,
                    display_name: extract_json_field(&content, "display_name"),
                    reason: extract_json_field(&content, "reason"),
                    guarantee: extract_json_field(&content, "guarantee"),
                    sha256,
                    decl: content,
                    imports,
                    exports,
                    has_permission: false,
                    permission_valid: false,
                    errors: Vec::new(),
                });
            }
        }
    }
    Ok(decls)
}

/// 从 AST 文本中解析 declare_permission / export
pub fn parse_ast(ast_path: &Path) -> Result<(Vec<PermissionDecl>, Vec<String>), String> {
    let content = fs::read_to_string(ast_path)
        .map_err(|e| format!("E1001: read error: {}", e))?;
    let mut permissions = Vec::new();
    let mut funcs = Vec::new();
    let mut idx = 0;
    while let Some(perm_pos) = content[idx..].find("declare_permission") {
        let start = idx + perm_pos;
        let end = match content[start..].find(')') {
            Some(x) => start + x,
            None => content.len(),
        };
        let decl_str = &content[start..end];
        permissions.push(PermissionDecl {
            domain: extract_domain_from_decl(decl_str),
            capability: extract_capability_from_decl(decl_str),
            line: 0,
        });
        idx = end + 1;
    }
    let mut res_idx = 0;
    while let Some(exp_pos) = content[res_idx..].find("export ") {
        let start = res_idx + exp_pos + "export ".len();
        let end = match content[start..].find(';') {
            Some(x) => start + x,
            None => content.len(),
        };
        if start < end {
            let name = content[start..end].trim().to_string();
            if !name.is_empty() {
                funcs.push(name);
            }
        }
        res_idx = end + 1;
    }
    Ok((permissions, funcs))
}

/// 检查权限声明 (E9005/E3001 互斥)
pub fn check_permissions(decls: &[DependencyItem], ast_permissions: &[PermissionDecl]) -> Option<String> {
    for decl in decls {
        if decl.kind != "dll" && decl.kind != "exe" {
            continue;
        }
        let required = if decl.kind == "dll" {
            "external_dll"
        } else {
            "external_bin"
        };
        let needed = format!("{} -> {}", required, decl.name);
        let target = ast_permissions.iter().find(|p| p.domain == required);
        match target {
            Some(_p) => {
                // 权限存在但非法 (capability/能力不匹配)
                let valid = _p.domain == required && _p.capability == "external_exec";
                if !valid {
                    return Some(format!("E3001: invalid permission declaration for {} ({})", decl.name, needed));
                }
            }
            None => {
                return Some(format!("E9005: missing permission declaration for {} ({})", decl.name, needed));
            }
        }
    }
    None
}

/// 检查exports白名单 (E2003)
pub fn check_exports(decls: &[DependencyItem], funcs: &[String]) -> Option<String> {
    for decl in decls {
        if decl.kind == "dll" {
            for func in funcs {
                if !decl.exports.contains(&func) {
                    return Some(format!("E2003: function {} not in exports whitelist for {}", func, decl.name));
                }
            }
        }
    }
    None
}

/// 从权限声明中提取 domain
fn extract_domain_from_decl(decl: &str) -> String {
    let start = match decl.find('"') {
        Some(x) => x + 1,
        None => return String::new(),
    };
    let end = match decl[start..].find('"') {
        Some(x) => start + x,
        None => return String::new(),
    };
    decl[start..end].to_string()
}

/// 从权限声明中提取 capability
fn extract_capability_from_decl(decl: &str) -> String {
    let mut rest = decl;
    if let Some(pos) = rest.find(',') {
        rest = &rest[pos + 1..];
    }
    let start = match rest.find('"') {
        Some(x) => x + 1,
        None => return String::new(),
    };
    let end = match rest[start..].find('"') {
        Some(x) => start + x,
        None => return String::new(),
    };
    rest[start..end].to_string()
}

/// 执行语义检查
pub fn run_semantic_check(ast_path: &Path, base_dir: &Path) -> Result<SemanticResult, String> {
    if !ast_path.exists() {
        return Err(format!("E1002: AST file not found: {}", ast_path.display()));
    }

    let decls = load_decls(base_dir)?;
    if decls.is_empty() {
        return Ok(SemanticResult {
            valid: false,
            errors: vec![format!("E2002: missing .synxdecl files")],
            dependencies: Vec::new(),
        });
    }

    let (ast_permissions, funcs) = parse_ast(ast_path)?;

    let decls_mut = decls;

    // E9005/E3001 互斥：先检查权限
    if !ast_permissions.is_empty() {
        if let Some(err) = check_permissions(&decls_mut, &ast_permissions) {
            return Ok(SemanticResult {
                valid: false,
                errors: vec![err],
                dependencies: decls_mut,
            });
        }
    } else {
        return Ok(SemanticResult {
            valid: false,
            errors: vec!["E9005: missing declare_permission statement in AST".to_string()],
            dependencies: decls_mut,
        });
    }

    // E2003：exports 白名单检查（仅在 funcs 非空时检查）
    if !funcs.is_empty() {
        if let Some(err) = check_exports(&decls_mut, &funcs) {
            return Ok(SemanticResult {
                valid: false,
                errors: vec![err],
                dependencies: decls_mut,
            });
        }
    }

    Ok(SemanticResult {
        valid: true,
        errors: Vec::new(),
        dependencies: decls_mut,
    })
}

/// 主入口
pub fn main() {
    println!("synx-semantic: permission/declaration/whitelist validation");
}
