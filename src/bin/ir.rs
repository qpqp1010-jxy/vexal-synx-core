// synx-ir.exe — IR 生成器，独立 exe
// 用法: synx-ir.exe <file.ast.json>
// 输出 SYNQiR 文本，exit 101

use synx_tool::ir;
use std::env;
use std::io;
use std::process;

fn main() {
    let mut args = env::args();
    args.next(); // exe path
    let source = match args.next() {
        Some(s) => s,
        None => {
            println!("synx-ir.exe <file.ast.json>");
            process::exit(1);
        }
    };
    let text = match std::fs::read_to_string(&source) {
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
    match ir::ir_from_text(&text) {
        Ok(ir_json) => {
            if ir_json.contains("E2006") {
                println!("{}: {}", "E2006", "invalid device placement");
                process::exit(101);
            }
            println!("{}", ir_json);
        }
        Err((code, msg)) => {
            println!("{}: {}", code, msg);
            process::exit(101);
        }
    }
}
