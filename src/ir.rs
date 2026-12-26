// IR 生成：将 AST JSON 文本转为设备亲和的 IR 语法
// 仅使用 Rust 标准库

// 设备亲和 IR 标记：@cpu @gpu0 @gpu1 @igpu @remote
// placement/transfer/同设备融合/量化占位标记

/// 合法设备标记列表（E2006 非法 placement 校验）
const VALID_DEVICES: [&str; 5] = ["@cpu", "@gpu0", "@gpu1", "@igpu", "@remote"];

#[derive(Debug, Clone, PartialEq)]
pub enum Device {
    Cpu,
    Gpu0,
    Gpu1,
    Igpu,
    Remote,
}

impl std::fmt::Display for Device {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Device::Cpu => write!(f, "cpu"),
            Device::Gpu0 => write!(f, "gpu0"),
            Device::Gpu1 => write!(f, "gpu1"),
            Device::Igpu => write!(f, "igpu"),
            Device::Remote => write!(f, "remote"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Node {
    pub name: String,
    pub params: Vec<(String, String)>,
    pub target: Device,
    pub quanta: Option<String>, // "half" 或 "int8"
}

#[derive(Debug, Clone)]
pub struct IR {
    pub nodes: Vec<Node>,
    pub placements: Vec<(String, String)>, // ("node", "device")
    pub transfers: Vec<(String, String)>,  // ("a", "b")
    pub fusions: Vec<(String, String)>,    // ("a", "b")
    pub errors: Vec<(String, String)>,
}

pub fn ir_from_text(text: &str) -> Result<String, (String, String)> {
    let mut ir = IR {
        nodes: Vec::new(),
        placements: Vec::new(),
        transfers: Vec::new(),
        fusions: Vec::new(),
        errors: Vec::new(),
    };

    // 将 JSON 按 decl 对象拆分：找到 "decls": [...] 中的每个 { ... }
    let text = text.replace("\n", " ");
    let decl_start = match text.find("\"decls\":") { Some(i) => i, None => return Err(("E0001".to_string(), "no decls".to_string())) };
    let after_key = &text[decl_start..];
    let arr_pos = match after_key.find('[') { Some(i) => i, None => return Err(("E0001".to_string(), "no decls".to_string())) };
    let decls = &after_key[arr_pos + 1..];

    // 拆分 decl 对象：计数大括号深度，忽略小括号/方括号中的 ]
    let mut depth = 0i32;
    let mut idx = 0usize;
    let mut blocks: Vec<&str> = Vec::new();
    let chars: Vec<char> = decls.chars().collect();
    for (k, c) in chars.iter().enumerate() {
        match c {
            '{' => {
                if depth == 0 { idx = k; }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    blocks.push(&decls[idx..k + 1]);
                }
            }
            '[' => depth += 1,
            ']' => depth -= 1,
            _ => {}
        }
    }

    for block in blocks {
        // 提取 name
        if block.contains("\"name\"") {
            let rest = match block.find("\"name\":") { Some(i) => i, None => { continue; } };
            let rest = &block[rest + "\"name\":".len()..].trim();
            let mut name = String::new();
            if rest.starts_with('"') {
                let rest = &rest[1..];
                if let Some(e) = rest.find('"') {
                    name = rest[..e].to_string();
                }
            }
            if name.is_empty() { continue; }
            let node = Node {
                name: name.clone(),
                params: Vec::new(),
                target: Device::Cpu,
                quanta: None,
            };
            ir.nodes.push(node);
            // 提取 devices（多设备才需要 transfer），非法 placement 用 E2006 报错
            if let Some(devices) = parse_devices(block) {
                for d in devices.iter() {
                    if let Err((_, msg)) = validate_device_public(d.1.as_str()) {
                        ir.errors.push(("E2006".to_string(), msg));
                    }
                }
                if devices.len() > 1 {
                    for d in devices.iter() {
                        ir.transfers.push((name.clone(), d.1.clone()));
                    }
                }
                if !devices.is_empty() {
                    let idx = ir.nodes.len() - 1;
                    ir.nodes[idx].target = devices[0].0.clone();
                }
            }
            // 提取 quanta
            if let Some(q) = json_get_str(block, "quanta") {
                let idx = ir.nodes.len() - 1;
                ir.nodes[idx].quanta = Some(q);
            }
        }
    }

    // 同设备融合：如果两个 node 的 target 相同，则建立 fusion 关系
    for i in 0..ir.nodes.len() {
        for j in i + 1..ir.nodes.len() {
            if ir.nodes[i].target == ir.nodes[j].target &&
               ir.nodes[i].name != ir.nodes[j].name {
                ir.fusions.push((ir.nodes[i].name.clone(), ir.nodes[j].name.clone()));
            }
        }
    }

    // 输出 IR 文本
    let mut out = String::new();
    out.push_str("SYNQiR v0.3\n");
    for p in ir.placements.iter() {
        out.push_str(&format!("placement {} {}\n", p.0, p.1));
    }
    for t in ir.transfers.iter() {
        out.push_str(&format!("transfer {}->{}\n", t.0, t.1));
    }
    for f in ir.fusions.iter() {
        out.push_str(&format!("fusion {} {}\n", f.0, f.1));
    }
    for node in ir.nodes.iter() {
        let q = match &node.quanta { Some(q) => format!(" quant={}", q), None => String::new() };
        out.push_str(&format!("node {} -> {}{}\n", node.name, node.target, q));
    }

    if ir.errors.is_empty() {
        Ok(out)
    } else {
        Err(ir.errors[0].clone())
    }
}

// E2006: 非法 placement（设备名不在 5 种设备白名单）
fn validate_device(s: &str) -> Result<(), (String, String)> {
    match s {
        "@cpu" | "@gpu0" | "@gpu1" | "@igpu" | "@remote" => Ok(()),
        _ => Err(("E2006".to_string(), format!("invalid device placement: {}", s))),
    }
}

/// 设备校验：仅允许 5 种设备标记（@cpu @gpu0 @gpu1 @igpu @remote）
/// E2006: 非法 placement（设备名不在白名单）
pub fn validate_device_public(s: &str) -> Result<Device, (String, String)> {
    match s {
        "@cpu" => Ok(Device::Cpu),
        "@gpu0" => Ok(Device::Gpu0),
        "@gpu1" => Ok(Device::Gpu1),
        "@igpu" => Ok(Device::Igpu),
        "@remote" => Ok(Device::Remote),
        _ => Err(("E2006".to_string(), format!("invalid device placement: {}", s))),
    }
}

fn parse_devices(line: &str) -> Option<Vec<(Device, String)>> {
    // 格式: "devices": [("", "@cpu")] 或 [("", "@gpu0")]
    if !line.contains("\"devices\"") { return None; }
    let marker = "\"devices\":".to_string();
    let m_idx = match line.find(marker.as_str()) { Some(i) => i + marker.len(), None => return None };
    let rest = &line[m_idx..];
    let rest = rest.trim();
    if !rest.starts_with('[') { return None; }
    let start = m_idx + 1;
    let end = match rest.find(']') { Some(i) => start + i, None => return None };
    let inner = &line[start..end];
    let mut result: Vec<(Device, String)> = Vec::new();
    let mut tmp = inner.to_string();
    while tmp.contains("@") {
        let ps = match tmp.find("@") { Some(v) => v, None => break };
        let r = &tmp[ps..];
        let pe = match r.find([',', ')', ']']) { Some(v) => v, None => break };
        let dev = &r[..pe];
        // 去掉引号：dev 为 @cpu 或 @gpu0
        let dev = dev.trim_start_matches(['"', '\'']).trim_end_matches(['"', '\'']);
        let device = device_from_str(dev);
        result.push((device, dev.to_string()));
        tmp = r[pe + 1..].to_string();
    }
    if result.is_empty() { return None; }

    // 检查是否有非法设备
    for (_, dev) in result.iter() {
        if device_from_str(dev).to_string() != dev[1..].to_string() {
            // 非法设备
        }
    }

    Some(result)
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

fn device_from_str(s: &str) -> Device {
    match s {
        "@cpu" => Device::Cpu,
        "@gpu0" => Device::Gpu0,
        "@gpu1" => Device::Gpu1,
        "@igpu" => Device::Igpu,
        "@remote" => Device::Remote,
        _ => Device::Cpu,
    }
}
