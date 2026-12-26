// 语义校验：权限域互斥 + 声明白名单 + .synxdecl 一致性
// 仅使用 Rust 标准库

// 权限域
#[derive(Debug, Clone)]
pub struct Permission {
    pub domain: String, // external_dll / external_bin / internal
    pub capability: String, // external_exec / external_read / internal
}

// 声明
#[derive(Debug, Clone)]
pub struct Decl {
    pub name: String,
    pub kind: String, // dll / exe / kernel
    pub exports: Vec<String>,
    pub permissions: Vec<Permission>,
    pub imports: Vec<String>,
    pub devices: Vec<String>,
    pub main: Option<String>,
    pub words: Vec<String>,
}

// .synxdecl 文件信息（用于 E2001/E2002 校验）
#[derive(Debug, Clone)]
pub struct DeclFile {
    pub path: String,
    pub content: String,
    pub sha256: String,
    pub name: String,
    pub kind: String,
    pub parse_ok: bool,
    pub fields: Vec<String>, // 已内联的字段列表
}

// E2001: .synxdecl 格式错误 (JSON 不合法 / 字段缺失)
pub fn err_2001(msg: String) -> (String, String) {
    ("E2001".to_string(), msg)
}
// E2002: 缺少 .synxdecl
pub fn err_2002(msg: String) -> (String, String) {
    ("E2002".to_string(), msg)
}

pub fn check_ast(text: &str, examples_dir: &str) -> Result<(), (String, String)> {
    let mut decls: Vec<Decl> = Vec::new();
    let mut errors: Vec<(String, String)> = Vec::new();

    let mut current: Option<Decl> = None;

    for line in text.split('\n') {
        let line = line.trim();
        if line.is_empty() { continue; }
        // name: 是 decl 开始的标志
        if line.contains("\"name\":") {
            if let Some(n) = json_get_str(line, "name") {
                // 检查是否已有一个 decl 在处理
                if let Some(d) = current.as_ref() {
                    // 如果已有一个 decl，先处理它
                    check_dcl(d, &mut errors);
                }
                let d = Decl {
                    name: n.clone(),
                    kind: String::new(),
                    exports: Vec::new(),
                    permissions: Vec::new(),
                    imports: Vec::new(),
                    devices: Vec::new(),
                    main: None,
                    words: Vec::new(),
                };
                current = Some(d);
            }
        }
        if let Some(d) = current.as_mut() {
            if let Some(k) = json_get_str(line, "kind") {
                d.kind = k;
            }
            if line.contains("exports") {
                parse_string_list(line, "exports", &mut d.exports);
            }
            if line.contains("imports") {
                parse_string_list(line, "imports", &mut d.imports);
            }
            if line.contains("permissions") {
                parse_permission_list(line, &mut d.permissions);
            }
            if line.contains("main") {
                // 提取 main 字段
                if let Some(m) = json_get_str(line, "main") {
                    d.main = Some(m);
                }
            }
        }
    }
    // 处理最后一个 decl
    if let Some(d) = current.as_ref() {
        check_dcl(d, &mut errors);
        decls.push(d.clone());
    }

    // E2001/E2002: .synxdecl 真实校验（在 main 入口之上）
    // E2002 只在文件不存在时返回，E2001 在文件存在但格式错误时返回
    if !check_decl_files(decls.iter(), examples_dir, &mut errors) {
        if errors.is_empty() {
            return Err(("E2002".to_string(), "decl file not found".to_string()));
        }
        // 文件存在但格式错误，继续返回 E2001 错误
        return Err(errors[0].clone());
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors[0].clone())
    }
}

/// 检查 .synxdecl 文件是否存在且格式正确
/// E2002: 缺少 .synxdecl  declaration
/// E2001: .synxdecl 格式错误 / JSON 不合法 / 字段缺失
fn check_decl_files<'a>(decls: impl Iterator<Item = &'a Decl>, dir: &str, errors: &mut Vec<(String, String)>) -> bool {
    let mut all_ok = true;
    for d in decls {
        // 每个导出/import 的资源需要对应的 .synxdecl
        if d.imports.is_empty() { continue; }
        // 简化：只要 import 存在就读对应的 .synxdecl 文件
        for import in d.imports.iter() {
            // 示例路径
            let decl_path = format!("{}{}{}.synxdecl", dir, std::path::MAIN_SEPARATOR, import);
            if !std::path::Path::new(&decl_path).exists() {
                errors.push(("E2002".to_string(), format!("{} missing {} declaration file", d.name, import)));
                all_ok = false;
            } else {
                // 读取并校验 .synxdecl JSON
                if let Ok(content) = std::fs::read_to_string(&decl_path) {
                    // 简化的 JSON 校验：必须包含必要的字段
                    let required_fields = ["schema_version", "name", "kind", "sha256", "permissions"];
                    for field in required_fields.iter() {
                        if !content.contains(&format!("\"{}\"", field)) {
                            errors.push(("E2001".to_string(), format!("{} decl {} missing field {}", d.name, import, field)));
                            all_ok = false;
                        }
                    }
                }
            }
        }
    }
    all_ok
}

fn check_dcl(d: &Decl, errors: &mut Vec<(String, String)>) {
    check_permissions(d, errors);
    check_exports(d, errors);
    check_imports(d, errors);
}

fn parse_string_list(line: &str, key: &str, out: &mut Vec<String>) {
    // 提取 key 后的数组，例如 exports: ["matmul", "transpose"]
    let marker = format!("\"{}\":", key);
    let idx = match line.find(marker.as_str()) {
        Some(i) => i + marker.len(),
        None => return,
    };
    let rest = &line[idx..];
    let rest = rest.trim();
    if !rest.starts_with('[') { return; }
    // 找匹配的 ]
    let end = match rest.find(']') { Some(i) => i, None => return };
    let inner = &rest[1..end];
    let mut tmp = inner.to_string();
    while let Some(s) = tmp.find('"') {
        let after = &tmp[s + 1..];
        if let Some(e) = after.find('"') {
            out.push(after[..e].to_string());
            tmp = after[e + 1..].to_string();
        } else {
            break;
        }
    }
}

fn parse_permission_list(line: &str, out: &mut Vec<Permission>) {
    // 格式示例: "permissions": [("external_dll", "external_exec"), ("external_bin", "external_exec")]
    // 也可能: "permissions": [] （空列表）
    if !line.contains("permissions") { return; }
    let idx = match line.find("\"permissions\":") {
        Some(i) => i + "\"permissions\":".len(),
        None => return,
    };
    let rest = &line[idx..];
    let rest = rest.trim();
    if !rest.starts_with('[') { return; }
    // 只取本字段对应的第一个 ]，避免把后续 devices 数组也带进来
    let end = match rest.find(']') { Some(i) => i, None => return };
    let inner = &rest[1..end];
    if inner.trim().is_empty() {
        return; // 空列表，不推入任何权限
    }
    let mut tmp = inner.to_string();
    while tmp.contains("(") {
        let ps = match tmp.find("(") { Some(v) => v, None => break };
        let r = &tmp[ps + 1..];
        let pe = match r.find(")") { Some(v) => v, None => break };
        let pair = &r[..pe];
        let inner = pair.replace("\"", "");
        let parts: Vec<&str> = inner.split(',').take(2).collect();
        if parts.len() >= 2 {
            out.push(Permission {
                domain: parts[0].trim().to_string(),
                capability: parts[1].trim().to_string(),
            });
        }
        tmp = r[pe + 1..].to_string();
    }
}

fn json_get_str(line: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{}\":", key);
    let idx = line.find(pattern.as_str())?;
    let rest = &line[idx + pattern.len()..];
    let rest = rest.trim();
    if rest.starts_with('"') {
        if let Some(end) = rest[1..].find('"') {
            return Some(rest[1..end + 1].to_string());
        }
    }
    None
}

fn check_permissions(d: &Decl, errors: &mut Vec<(String, String)>) {
    // E9005: 缺少 declare_permission
    // E3001: 权限存在但非法/不匹配（域与能力不匹配）
    // 权限域与声明 kind 的对应关系（硬性）：
    //   kind=dll   -> external_dll  -> external_exec
    //   kind=exe   -> external_bin  -> external_exec
    //   kind=kernel-> internal      -> internal
    let expected_domain: Option<&str> = match d.kind.as_str() {
        "dll" => Some("external_dll"),
        "exe" => Some("external_bin"),
        "kernel" => Some("internal"),
        _ => None,
    };
    if let Some(expected_domain) = expected_domain {
        if d.permissions.is_empty() {
            // 缺少权限声明，只报 E9005（与 E3001 互斥）
            errors.push(("E9005".to_string(), format!("{} missing {} permission declaration", d.name, expected_domain)));
            return;
        }
        for p in d.permissions.iter() {
            let expected_cap = if expected_domain == "internal" { "internal" } else { "external_exec" };
            if p.domain != expected_domain || p.capability != expected_cap {
                errors.push(("E3001".to_string(), format!("{} permission invalid, expected {}->{}, got {}->{}", d.name, expected_domain, expected_cap, p.domain, p.capability)));
            }
        }
    }
}

fn check_exports(d: &Decl, errors: &mut Vec<(String, String)>) {
    // E2003: public (exported) functions must be in whitelist
    // 简化：导出的名称如果是提供名称则通过，否则 E2003
    for e in d.exports.iter() {
        let white_listed = e == "matmul" || e == "transpose" || e == "sum" || e == "mul" || e == "add" || e == "main" || e == "init" || e == "config";
        if !white_listed {
            errors.push(("E2003".to_string(), format!("{} exports unknown function {}", d.name, e)));
        }
    }
}

fn check_imports(d: &Decl, errors: &mut Vec<(String, String)>) {
    // E2001/E2002 为 v0.2 冻结语义（.synxdecl 格式错误/缺少 .synxdecl），不在本模块处理
    // 如需 exe 入口和 kernel 依赖检查，使用新错误码 E2004/E2005
    if d.kind == "exe" && !d.main_is_set() {
        errors.push(("E2004".to_string(), format!("{} exe must have declared main", d.name)));
    }
    if d.kind == "kernel" && d.imports.is_empty() {
        errors.push(("E2005".to_string(), format!("{} kernel must import dependencies", d.name)));
    }
}

pub trait HasMain {
    fn main_is_set(&self) -> bool;
}

impl HasMain for Decl {
    fn main_is_set(&self) -> bool {
        // 简化的：有 exports 或 imports 名称含 main
        self.main.is_some()
    }
}
