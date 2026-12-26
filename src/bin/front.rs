// synx-front.exe — 词法/语法解析器，独立 exe
// 用法: synx-front.exe <file.synx>
// 输出 AST JSON（到 stdout），错误码 E0001/E1001/E1002/E1003 输出到 stdout，exit 101

use synx_tool::front;
use std::env;
use std::io;
use std::process;

fn main() {
    let mut args = env::args();
    args.next(); // exe path
    let source = match args.next() {
        Some(s) => s,
        None => {
            println!("synx-front.exe <file.synx>");
            process::exit(1);
        }
    };
    // 先读原始字节，以便区分 E1001/E1002
    let bytes = match std::fs::read(&source) {
        Ok(t) => t,
        Err(e) => {
            if e.kind() == std::io::ErrorKind::NotFound {
                // E1002 文件/字段不存在
                println!("E1002: file not found: {}", source);
                process::exit(101);
            }
            println!("E0001 read failed: {}", e);
            process::exit(101);
        }
    };
    // 检查 UTF-8 合法性（E1001 非法编码）
    let text = match std::str::from_utf8(&bytes) {
        Ok(t) => t.to_string(),
        Err(_) => {
            println!("E1001: invalid UTF-8 encoding: {}", source);
            process::exit(101);
        }
    };
    // 检查中文文件名/路径（E1003）
    if synx_tool::front::has_non_ascii(&source) {
        println!("E1003: file name or path contains non-ASCII characters");
        process::exit(101);
    }
    let plan = front::parse(&text);
    let ast = front::to_ast_json(&plan);
    if plan.errors.iter().any(|(c, _)| c == "E1003") {
        // E1003 中文文件名，只输出错误码和退出
        for (code, msg) in plan.errors.iter() {
            println!("{}: {}", code, msg);
        }
        process::exit(101);
    }
    println!("{}", ast);
    if !plan.errors.is_empty() {
        for (code, msg) in plan.errors.iter() {
            println!("{}: {}", code, msg);
        }
        process::exit(101);
    }
}
