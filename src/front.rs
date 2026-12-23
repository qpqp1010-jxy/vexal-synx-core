/// SYNX v0.2 编译链工具集 - 前端词法/语法/AST 解析器
///
/// 读 .synx 源码，输出 AST JSON

use std::fs;
use std::path::Path;

/// 源代码行
#[derive(Debug, Clone)]
pub struct Line {
    pub num: usize,
    pub content: String,
}

/// token 类型
#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    Keyword,
    String,
    Identifier,
    Number,
    Operator,
    Punctuation,
    Comment,
    Import,
    Declare,
    Func,
    Main,
    Other,
}

/// token
#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenType,
    pub value: String,
    pub line: usize,
}

/// import 声明
#[derive(Debug, Clone)]
pub struct ImportDecl {
    pub kind: String, // dll / exe / std / sdd
    pub path: String,
    pub line: usize,
}

/// declare_permission
#[derive(Debug, Clone)]
pub struct PermissionDecl {
    pub domain: String,
    pub capability: String,
    pub line: usize,
}

/// 函数声明
#[derive(Debug, Clone)]
pub struct FuncDecl {
    pub name: String,
    pub body: Vec<String>,
    pub line: usize,
}

/// AST 节点
#[derive(Debug, Clone)]
pub struct AST {
    pub lines: Vec<Line>,
    pub tokens: Vec<Token>,
    pub imports: Vec<ImportDecl>,
    pub permissions: Vec<PermissionDecl>,
    pub funcs: Vec<FuncDecl>,
    pub errors: Vec<String>,
}

/// 词法分析：将源代码转换为 tokens
pub fn tokenize(source: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    for (line_num, line) in source.lines().enumerate() {
        let line_content = line.trim();
        if line_content.is_empty() || line_content.starts_with('#') {
            continue;
        }
        // 简单分词
        for word in line_content.split_whitespace() {
            let kind = if word.starts_with("import") {
                TokenType::Import
            } else if word.starts_with("declare") {
                TokenType::Declare
            } else if word.starts_with("func") {
                TokenType::Func
            } else if word.starts_with("main") {
                TokenType::Main
            } else if word.starts_with('"') || word.starts_with('\'') {
                TokenType::String
            } else {
                TokenType::Other
            };
            tokens.push(Token {
                kind,
                value: word.to_string(),
                line: line_num + 1,
            });
        }
    }
    tokens
}

/// 解析 import 语句
pub fn parse_imports(tokens: &[Token]) -> Vec<ImportDecl> {
    let mut imports = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if tokens[i].kind == TokenType::Import {
            if i + 2 < tokens.len() {
                let kind = if tokens[i + 1].value == "dll" {
                    "dll".to_string()
                } else if tokens[i + 1].value == "exe" {
                    "exe".to_string()
                } else {
                    "unknown".to_string()
                };
                let path = tokens[i + 2].value.trim_matches('"').to_string();
                imports.push(ImportDecl {
                    kind,
                    path,
                    line: tokens[i].line,
                });
                i += 3;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    imports
}

/// 解析 declare_permission
pub fn parse_permissions(tokens: &[Token]) -> Vec<PermissionDecl> {
    let mut permissions = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if tokens[i].kind == TokenType::Declare && tokens[i].value.starts_with("declare_permission") {
            // 查找括号中的参数
            if i + 3 < tokens.len() {
                let domain = tokens[i + 1].value.trim_matches('"').to_string();
                let capability = tokens[i + 3].value.trim_matches('"').to_string();
                permissions.push(PermissionDecl {
                    domain,
                    capability,
                    line: tokens[i].line,
                });
                i += 4;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    permissions
}

/// 解析函数
pub fn parse_funcs(tokens: &[Token]) -> Vec<FuncDecl> {
    let mut funcs = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if tokens[i].kind == TokenType::Func {
            let name = tokens[i + 1].value.trim_end_matches(')');
            let mut body = Vec::new();
            i += 2;
            while i < tokens.len() && tokens[i].value != "}" {
                body.push(tokens[i].value.clone());
                i += 1;
            }
            funcs.push(FuncDecl {
                name: name.to_string(),
                body,
                line: tokens[i].line,
            });
        } else {
            i += 1;
        }
    }
    funcs
}

/// 构建 AST
pub fn build_ast(source: &str) -> Result<AST, String> {
    let tokens = tokenize(source);
    let imports = parse_imports(&tokens);
    let permissions = parse_permissions(&tokens);
    let funcs = parse_funcs(&tokens);

    // 检查基本语法错误
    let mut errors = Vec::new();
    if imports.is_empty() && funcs.is_empty() {
        errors.push("E0001: no import or func found".to_string());
    }
    
    // 检查 import 格式
    for import in &imports {
        if import.kind == "unknown" {
            errors.push(format!("E0001: invalid import type for {}", import.path));
        }
    }

    Ok(AST {
        lines: Vec::new(),
        tokens,
        imports,
        permissions,
        funcs,
        errors,
    })
}

/// 输出 AST JSON
pub fn to_json(ast: &AST) -> Result<String, String> {
    // 简化输出为 JSON
    let mut json = String::new();
    json.push_str("{\n");
    json.push_str(&format!("  \"imports\": [\n"));
    for import in &ast.imports {
        json.push_str(&format!("    {{\"kind\": \"{}\", \"path\": \"{}\", \"line\": {}}},\n", import.kind, import.path, import.line));
    }
    json.push_str("  ],\n");
    json.push_str(&format!("  \"permissions\": [\n"));
    for perm in &ast.permissions {
        json.push_str(&format!("    {{\"domain\": \"{}\", \"capability\": \"{}\", \"line\": {}}},\n", perm.domain, perm.capability, perm.line));
    }
    json.push_str("  ],\n");
    json.push_str(&format!("  \"funcs\": [\n"));
    for func in &ast.funcs {
        json.push_str(&format!("    {{\"name\": \"{}\", \"body\": [", func.name));
        for body in &func.body {
            json.push_str(&format!("\"{}\", ", body));
        }
        json.push_str(&format!("], \"line\": {}}},\n", func.line));
    }
    json.push_str("  ],\n");
    json.push_str(&format!("  \"errors\": [\n"));
    for error in &ast.errors {
        json.push_str(&format!("    \"{}\",\n", error));
    }
    json.push_str("  ]\n");
    json.push_str("}\n");
    Ok(json)
}

/// 读取 .synx 文件并生成 AST
pub fn read_source(path: &Path) -> Result<String, String> {
    if !path.exists() {
        return Err(format!("E1002: file not found: {}", path.display()));
    }
    fs::read_to_string(path).map_err(|e| format!("E1001: read error: {}", e))
}

/// 主入口
pub fn main() -> Result<(), String> {
    println!("synx-front: lex/parse/AST");
    Ok(())
}
