// synx-pack.exe — 打包器，独立 exe
// 用法: synx-pack.exe <file.ast.json>
// 输出 Packed: output.synxm，exit 101

use std::env;
use std::io;
use std::process;

use synx_tool::pack;

fn main() {
    let mut args = env::args();
    args.next(); // exe path
    let source = match args.next() {
        Some(s) => s,
        None => {
            println!("synx-pack.exe <file.ast.json>");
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
    match pack::build(&text) {
        Ok(path) => println!("Packed: {}", path),
        Err((code, msg)) => {
            println!("{}: {}", code, msg);
            process::exit(101);
        }
    }
}
