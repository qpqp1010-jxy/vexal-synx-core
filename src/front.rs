// 词法/语法解析器：将 .synx 文本解析为方案（Plan）
// 仅使用 Rust 标准库

// ===== 方案模型 =====

#[derive(Debug, Clone, PartialEq)]
pub struct Decl {
    pub kind: String,       // dll / exe / kernel / other
    pub name: String,
    pub ops: Vec<Op>,
    pub imports: Vec<String>,
    pub exports: Vec<String>,
    pub permissions: Vec<(String, String)>,
    pub devices: Vec<(String, String)>, // (-, @cpu) 科学记号组
    pub main: Option<String>,
    pub words: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Op {
    pub name: String,
    pub args: Vec<String>,
    pub kind: String,
}

#[derive(Debug, Clone)]
pub struct Plan {
    pub version: String,
    pub source: String,
    pub decls: Vec<Decl>,
    pub packets: Vec<(String, Vec<u8>)>,
    pub errors: Vec<(String, String)>,
}

// ===== 错误码 =====

pub fn err_0001(msg: String) -> (String, String) {
    ("E0001".to_string(), msg)
}
pub fn err_1001(msg: String) -> (String, String) {
    ("E1001".to_string(), msg)
}
pub fn err_1002(msg: String) -> (String, String) {
    ("E1002".to_string(), msg)
}
pub fn err_1003(msg: String) -> (String, String) {
    ("E1003".to_string(), msg)
}

// ===== 词法分析 =====

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tok {
    Ident,
    Punct(char),
    Str,
    Number,
    End,
}

#[derive(Debug, Clone)]
struct Token {
    kind: Tok,
    val: String,
    line: usize,
    col: usize,
}

fn is_id_start(c: char) -> bool {
    c == '_' || c.is_ascii_alphabetic()
}

fn is_id_continue(c: char) -> bool {
    c == '_' || c.is_ascii_alphanumeric()
}

pub fn lex(text: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut line = 1;
    let mut col = 1;

    while i < chars.len() {
        let c = chars[i];

        if c.is_whitespace() {
            if c == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            i += 1;
            continue;
        }

        if c == '#' && (i + 1 < chars.len() && chars[i + 1] == '#') {
            // 空标记
            let _ = std::cmp::min(i + 2, chars.len());
            i += 2;
            col += 2;
            continue;
        }

        if c == ':' || c == '=' || c == '(' || c == ')' || c == ',' || c == '[' || c == ']' || c == '{' || c == '}' || c == '<' || c == '>' || c == '+' || c == '-' {
            tokens.push(Token { kind: Tok::Punct(c), val: c.to_string(), line, col });
            i += 1;
            col += 1;
            continue;
        }

        if c.is_ascii_digit() {
            let start = i;
            let mut val = String::new();
            while i < chars.len() && chars[i].is_ascii_digit() {
                val.push(chars[i]);
                i += 1;
            }
            tokens.push(Token { kind: Tok::Number, val, line, col });
            col = i - start + 1;
            continue;
        }

        if c == '"' || c == '\'' {
            let quote = c;
            let start = i;
            let mut val = String::new();
            i += 1;
            while i < chars.len() && chars[i] != quote {
                val.push(chars[i]);
                i += 1;
            }
            if i < chars.len() {
                i += 1;
            }
            tokens.push(Token { kind: Tok::Str, val, line, col });
            col = i - start + 1;
            continue;
        }

        if is_id_start(c) {
            let start = i;
            let mut val = String::new();
            while i < chars.len() && is_id_continue(chars[i]) {
                val.push(chars[i]);
                i += 1;
            }
            tokens.push(Token { kind: Tok::Ident, val, line, col });
            col = i - start + 1;
            continue;
        }

        // 未识别字符 — E1001 非法字符/编码
        tokens.push(Token { kind: Tok::Punct(c), val: c.to_string(), line, col });
        i += 1;
        col += 1;
    }

    tokens.push(Token { kind: Tok::End, val: String::new(), line, col });
    tokens
}

// ===== 语法解析 =====

fn peek(tokens: &[Token], idx: usize) -> Option<&Token> {
    tokens.get(idx)
}

fn expect_punct(tokens: &[Token], idx: usize, c: char) -> Option<usize> {
    match tokens.get(idx) {
        Some(t) if t.kind == Tok::Punct(c) => Some(idx + 1),
        _ => None,
    }
}
fn expect_ident(tokens: &[Token], idx: usize, name: &str) -> Option<usize> {
    match tokens.get(idx) {
        Some(t) if t.kind == Tok::Ident && t.val == name => Some(idx + 1),
        _ => None,
    }
}
fn expect_str(tokens: &[Token], idx: usize) -> Option<(usize, String)> {
    match tokens.get(idx) {
        Some(t) if t.kind == Tok::Str => Some((idx + 1, t.val.clone())),
        _ => None,
    }
}

pub fn parse(text: &str) -> Plan {
    let tokens = lex(text);
    let mut decls: Vec<Decl> = Vec::new();
    let packets: Vec<(String, Vec<u8>)> = Vec::new();
    let mut errors: Vec<(String, String)> = Vec::new();

    let mut idx = 0;

    // 1. 验证文件编码（E1001 非 UTF-8）
    if !is_utf8(text.as_bytes()) {
        errors.push(err_1001("invalid UTF-8 encoding".to_string()));
        return Plan { version: String::new(), source: text.to_string(), decls, packets, errors };
    }

    // 2. 检查中文文件名/路径（E1003）
    if has_chinese(text) {
        errors.push(err_1003("file name or path contains Chinese characters".to_string()));
    }

    // 3. 解析版本头
    let version = match expect_ident(&tokens, idx, "version") {
        Some(next) => {
            idx = next;
            if let Some((_, v)) = expect_str(&tokens, idx) {
                idx += 1;
                v
            } else {
                errors.push(err_0001("version value missing".to_string()));
                return Plan { version: String::new(), source: text.to_string(), decls, packets, errors };
            }
        }
        _ => {
            errors.push(err_0001("version syntax error".to_string()));
            return Plan { version: String::new(), source: text.to_string(), decls, packets, errors };
        }
    };

    // 4. 扫描 decls
    let mut i = idx;
    let mut current: Option<Decl> = None;
    let pending = String::new();

    while i < tokens.len() {
        let t = tokens[i].clone();

        match t.kind {
            Tok::Ident => {
                match t.val.as_str() {
                    "kernel" => {
                        // 声明开始
                        let decl = Decl {
                            kind: "kernel".to_string(),
                            name: String::new(),
                            ops: Vec::new(),
                            imports: Vec::new(),
                            exports: Vec::new(),
                            permissions: Vec::new(),
                            devices: Vec::new(),
                            main: None,
                            words: Vec::new(),
                        };
                        current = Some(decl);
                    }
                    "import" => {
                        // import "path"
                        if let Some(from) = current.as_mut() {
                            if i + 1 < tokens.len() {
                                if let Some((next, s)) = expect_str(&tokens, i + 1) {
                                    from.imports.push(s);
                                    i = next;
                                    continue;
                                }
                            }
                        }
                    }
                    "export" => {
                        if let Some(from) = current.as_mut() {
                            if i + 1 < tokens.len() {
                                if let Some((next, s)) = expect_str(&tokens, i + 1) {
                                    from.exports.push(s);
                                    i = next;
                                    continue;
                                }
                            }
                        }
                    }
                    "declare_permission" => {
                        if let Some(from) = current.as_mut() {
                            if i + 1 < tokens.len() {
                                if let Some((next, s)) = expect_str(&tokens, i + 1) {
                                    if next + 1 < tokens.len() {
                                        if let Some((next2, s2)) = expect_str(&tokens, next + 1) {
                                            from.permissions.push((s, s2));
                                            i = next2;
                                            continue;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    "set_main" => {
                        if let Some(from) = current.as_mut() {
                            if i + 1 < tokens.len() {
                                if let Some((next, s)) = expect_str(&tokens, i + 1) {
                                    from.main = Some(s);
                                    i = next;
                                    continue;
                                }
                            }
                        }
                    }
                    "nop" => {
                        // 空操作
                    }
                    "cpu" | "gpu0" | "gpu1" | "igpu" | "remote" => {
                        // @cpu @gpu0 ... 设备标记在 Punct @ 分支处理，这里保留 word
                        if let Some(from) = current.as_mut() {
                            from.words.push(t.val.clone());
                        }
                    }
                    _ => {
                        // 保留为 word
                        if let Some(from) = current.as_mut() {
                            from.words.push(t.val.clone());
                        }
                    }
                }
            }
            Tok::Punct(c) => {
                if c == '@' {
                    // 设备标记 @cpu @gpu0 @gpu1 @igpu @remote
                    if let Some(from) = current.as_mut() {
                        if i + 1 < tokens.len() {
                            if let Some(t2) = tokens.get(i + 1) {
                                if t2.kind == Tok::Ident {
                                    from.devices.push(("".to_string(), format!("@{}", t2.val)));
                                    i += 1;
                                    continue;
                                }
                            }
                        }
                    }
                }
            }
            Tok::Str => {
                // 字符串字面量 — 可能是 op 参数
                if let Some(from) = current.as_mut() {
                    from.words.push(t.val.clone());
                }
            }
            _ => {}
        }

        i += 1;
    }

    if let Some(d) = current {
        decls.push(d);
    }

    Plan { version, source: text.to_string(), decls, packets, errors }
}

fn is_utf8(data: &[u8]) -> bool {
    // 简化的 UTF-8 验证
    let mut i = 0;
    while i < data.len() {
        let b = data[i];
        let mut len = if b < 0x80 { 1 } else if b >> 5 == 0b110 { 2 } else if b >> 4 == 0b1110 { 3 } else if b >> 3 == 0b11110 { 4 } else { return false };
        if i + len > data.len() { return false; }
        for j in 1..len {
            let c = data[i + j];
            if c >> 6 != 0b10 { return false; }
        }
        i += len;
    }
    true
}

// ===== 中文文件名检测（E1003） =====
// 扫描文本中是否出现中文汉字，若在 .synx 路径/文件名中出现，则报 E1003
fn has_chinese(s: &str) -> bool {
    for c in s.chars() {
        if ('\u{4e00}'..='\u{9fff}').contains(&c) {
            return true;
        }
    }
    false
}

// ===== 输出 JSON-ish =====

pub fn to_ast_json(plan: &Plan) -> String {
    let mut out = String::new();
    out.push_str("{\n");
    out.push_str(&format!("  \"version\": \"{}\",\n", escape_json(&plan.version)));
    out.push_str(&format!("  \"source\": \"{}\",\n", escape_json(&plan.source.replace('\n', "\\n"))));
    out.push_str("  \"decls\": [\n");

    for (di, decl) in plan.decls.iter().enumerate() {
        out.push_str("    {\n");
        out.push_str(&format!("      \"kind\": \"{}\",\n", escape_json(&decl.kind)));
        out.push_str(&format!("      \"name\": \"{}\",\n", escape_json(&decl.name)));
        out.push_str("      \"ops\": [\n");
        for op in decl.ops.iter() {
            out.push_str("        {\n");
            out.push_str(&format!("          \"name\": \"{}\",\n", escape_json(&op.name)));
            out.push_str(&format!("          \"args\": [{}\n", " ".repeat(12).trim()));
            out.push_str("          ],\n");
            out.push_str(&format!("          \"kind\": \"{}\"\n", escape_json(&op.kind)));
            out.push_str("        },\n");
        }
        out.push_str("      ],\n");
        out.push_str("      \"imports\": [\n");
        for imp in decl.imports.iter() {
            out.push_str(&format!("        \"{}\",\n", escape_json(imp)));
        }
        out.push_str("      ],\n");
        out.push_str("      \"exports\": [\n");
        for exp in decl.exports.iter() {
            out.push_str(&format!("        \"{}\",\n", escape_json(exp)));
        }
        out.push_str("      ],\n");
        out.push_str("      \"permissions\": [");
        for (d, a) in decl.permissions.iter() {
            out.push_str(&format!("(\"{}\", \"{}\") ", escape_json(d), escape_json(a)));
        }
        out.push_str("],\n");
        out.push_str("      \"devices\": [");
        for dev in decl.devices.iter() {
            out.push_str(&format!("({}, {}) ", escape_json(&dev.0), escape_json(&dev.1)));
        }
        out.push_str("],\n");
        out.push_str(&format!("      \"main\": {}", match decl.main { Some(ref m) => format!("\"{}\"", escape_json(m)), None => "null".to_string() }));
        out.push_str("\n    }");
        if di < plan.decls.len() - 1 {
            out.push_str(",\n");
        }
        out.push_str("\n");
    }

    out.push_str("  ],\n");
    out.push_str("  \"errors\": [\n");
    for (code, msg) in plan.errors.iter() {
        out.push_str(&format!("    [\"{}\", \"{}\"],\n", escape_json(code), escape_json(msg)));
    }
    out.push_str("  ]\n");
    out.push_str("}\n");

    out
}

fn escape_json(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out
}
