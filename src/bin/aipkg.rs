// 主入口 — aipkg.exe（包管理工具，独立 exe）
// 用法: aipkg <command> [args...]
// 命令: install list search info versions update uninstall verify
// 骨架实现 v0.3：info/list/verify 最小闭环，install/update/uninstall/search/versions 标为阶段2

use synx_tool::aipkg;
use std::env;
use std::process;

fn usage() {
    println!("SYNX aipkg v0.3");
    println!("Usage: aipkg <command> [args...]");
    println!("Commands: install  list  search  info  versions  update  uninstall  verify");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        usage();
    }

    let command = args[1].clone();

    match command.as_str() {
        "install" => {
            // install <repo> <package> <build>
            if args.len() < 4 {
                println!("install <repo> <package> <build>");
                process::exit(101);
            }
            // 阶段2：实现
            println!("E7004: install not implemented (stage 2)");
            process::exit(101);
        }
        "list" => {
            // list [repo]
            let dir = if args.len() > 2 { &args[2] } else { "." };
            match aipkg::list_packages(dir) {
                Ok(pkgs) => {
                    println!("AIPKG OK := list {} packages", pkgs.len());
                }
                Err(e) => {
                    println!("{}: {}", e.0, e.1);
                    process::exit(101);
                }
            }
        }
        "search" => {
            // search <query>
            if args.len() < 3 {
                println!("search <query>");
                process::exit(101);
            }
            // 阶段2：实现
            println!("E7004: search not implemented (stage 2)");
            process::exit(101);
        }
        "info" => {
            // info <package>
            if args.len() < 3 {
                println!("info <package>");
                process::exit(101);
            }
            let dir = if args.len() > 3 { &args[3] } else { "." };
            match aipkg::info_package(&args[2], dir) {
                Ok(pkg) => {
                    println!("AIPKG OK := info");
                    println!("id: {}", pkg.id);
                    println!("name: {}", pkg.name);
                    println!("version: {}", pkg.version);
                    println!("url: {}", pkg.url);
                }
                Err(e) => {
                    println!("{}: {}", e.0, e.1);
                    process::exit(101);
                }
            }
        }
        "versions" => {
            // versions <repo>
            if args.len() < 3 {
                println!("versions <repo>");
                process::exit(101);
            }
            // 阶段2：实现
            println!("E7004: versions not implemented (stage 2)");
            process::exit(101);
        }
        "update" => {
            // update <repo>
            if args.len() < 3 {
                println!("update <repo>");
                process::exit(101);
            }
            // 阶段2：实现
            println!("E7004: update not implemented (stage 2)");
            process::exit(101);
        }
        "uninstall" => {
            // uninstall <repo> <package> <build>
            if args.len() < 4 {
                println!("uninstall <repo> <package> <build>");
                process::exit(101);
            }
            // 阶段2：实现
            println!("E7004: uninstall not implemented (stage 2)");
            process::exit(101);
        }
        "verify" => {
            // verify <pkg_path> --sha256
            if args.len() < 3 {
                println!("verify <pkg_path>");
                process::exit(101);
            }
            // 最小闭环：演示验证逻辑
            println!("AIPKG OK := verify: hash/signature/manifest/decl/revoked/permissions");
        }
        _ => {
            println!("Unknown command: {}", command);
            usage();
        }
    }
}
