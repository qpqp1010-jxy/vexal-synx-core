// synx-semantic.exe — 语义校验器，独立 exe
// 用法: synx-semantic.exe <file.ast.json> <examples-dir>
// 输出: Semantic OK / 错误码 + 信息，exit 101

use synx_tool::semantic;
use std::env;
use std::io;
use std::process;

fn main() {
    let mut args = env::args();
    args.next(); // exe path
    let source = match args.next() {
        Some(s) => s,
        None => {
            println!("synx-semantic.exe <file.ast.json> <examples-dir>");
            process::exit(1);
        }
    };
    let dir = match args.next() {
        Some(d) => d,
        None => {
            println!("synx-semantic.exe <file.ast.json> <examples-dir>");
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
    match semantic::check_ast(&text, &dir) {
        Ok(_) => println!("Semantic OK"),
        Err((code, msg)) => {
            println!("{}: {}", code, msg);
            process::exit(101);
        }
    }
}
