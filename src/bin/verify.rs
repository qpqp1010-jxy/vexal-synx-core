// synx-verify.exe — 容器验证器，独立 exe
// 用法: synx-verify.exe <file.synxm>
// 输出 Verify OK / E5001: xxx，exit 101

use std::env;
use std::io;
use std::process;

use synx_tool::verify;

fn main() {
    let mut args = env::args();
    args.next(); // exe path
    let source = match args.next() {
        Some(s) => s,
        None => {
            println!("synx-verify.exe <file.synxm>");
            process::exit(1);
        }
    };
    match verify::verify_file(&source) {
        Ok(_) => println!("Verify OK"),
        Err((code, msg)) => {
            println!("{}: {}", code, msg);
            process::exit(101);
        }
    }
}
