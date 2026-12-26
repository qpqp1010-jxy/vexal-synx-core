// synx-inspect.exe — 检查器（只读），独立 exe
// 用法: synx-inspect.exe <file.synxm>
// 输出 SYNX Inspect Report，exit 101

use std::env;
use std::io;
use std::process;

use synx_tool::inspect;

fn main() {
    let mut args = env::args();
    args.next(); // exe path
    let source = match args.next() {
        Some(s) => s,
        None => {
            println!("synx-inspect.exe <file.synxm>");
            process::exit(1);
        }
    };
    match inspect::inspect_file(&source) {
        Ok(report) => println!("{}", report),
        Err((code, msg)) => {
            println!("{}: {}", code, msg);
            process::exit(101);
        }
    }
}
