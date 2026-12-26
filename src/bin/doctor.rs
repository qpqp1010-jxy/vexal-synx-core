// synx-doctor.exe — 环境检查器，独立 exe
// 用法: synx-doctor.exe [dir]
// 输出 Doctor OK / E600x: xxx，exit 101

use std::env;
use std::process;

use synx_tool::doctor;

fn main() {
    let mut args = env::args();
    args.next(); // exe path
    let dir = args.next().unwrap_or_else(|| ".".to_string());
    match doctor::doctor(&dir) {
        Ok(()) => println!("Doctor OK"),
        Err((code, msg)) => {
            println!("{}: {}", code, msg);
            process::exit(101);
        }
    }
}
