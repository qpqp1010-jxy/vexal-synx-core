/// SYNX v0.2 编译链工具集 - 统一入口
///
/// 统一入口/编排；pack/check/inspect/doctor/semantic/test；可调用上述 exe，各 exe 独立可用

use std::path::Path;

/// 执行工具
fn execute_tool(tool: &str, args: &[String]) -> Result<(), String> {
    match tool {
        "front" => println!("Running synx-front..."),
        "semantic" => {
            println!("Running synx-semantic...");
            if args.len() >= 2 {
                let ast_path = Path::new(&args[0]);
                let base_dir = Path::new(&args[1]);
                let result = synx_tool::semantic::run_semantic_check(ast_path, base_dir)?;
                // 打印依赖项表头
                println!("[semantic] dependency scan");
                for dep in &result.dependencies {
                    println!("  - name: {}, kind: {}, exports: {:?}, imports: {}, sha256: {}",
                        dep.name, dep.kind, dep.exports, dep.imports, dep.sha256);
                }
                if !result.errors.is_empty() {
                    // 实机错误：任意一个错误码均可触发非 0 退出
                    for e in &result.errors { println!("ERROR: {}", e); }
                    return Err("semantic check failed".to_string());
                }
                println!("[semantic] all checks passed");
            }
        }
        "ir" => println!("Running synx-ir..."),
        "pack" => {
            println!("Running synx-pack...");
            if args.len() >= 2 {
                synx_tool::pack::pack(Path::new(&args[0]), Path::new(&args[1]))?;
            }
        }
        "verify" => {
            println!("Running synx-verify...");
            if args.len() >= 1 {
                synx_tool::verify::verify_container(Path::new(&args[0]))?;
            }
        }
        "inspect" => println!("Running synx-inspect..."),
        "doctor" => {
            println!("Running synx-doctor...");
            synx_tool::doctor::check_toolchain()?;
            synx_tool::doctor::check_examples()?;
        }
        _ => println!("Unknown tool: {}", tool),
    }
    Ok(())
}

/// 主入口
pub fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() > 1 {
        let command = &args[1];
        match command.as_str() {
            "help" | "--help" | "-h" => {
                println!("SYNX Tool v0.2.0");
                println!("Usage: synx-tool <command> [options]");
                println!("Commands:");
                println!("  pack    Source Output");
                println!("  check   File");
                println!("  inspect File");
                println!("  doctor");
                println!("  semantic  AST BaseDir");
                println!("  test");
                println!("  help    Show this help");
            }
            "pack" => {
                if args.len() < 4 {
                    println!("Usage: synx-tool pack <source.synx> <output.synxm>");
                    return;
                }
                execute_tool("pack", &args[2..]).unwrap();
            }
            "check" => {
                if args.len() < 3 {
                    println!("Usage: synx-tool check <container.synxm>");
                    return;
                }
                execute_tool("verify", &args[2..]).unwrap();
            }
            "inspect" => {
                if args.len() < 3 {
                    println!("Usage: synx-tool inspect <container.synxm>");
                    return;
                }
                execute_tool("inspect", &args[2..]).unwrap();
            }
            "doctor" => {
                execute_tool("doctor", &args[2..]).unwrap();
            }
            "semantic" => {
                if args.len() < 4 {
                    println!("Usage: synx-tool semantic <ast.json> <examples-dir>");
                    return;
                }
                execute_tool("semantic", &args[2..]).unwrap();
            }
            "test" => {
                execute_tool("test", &args[2..]).unwrap();
            }
            _ => {
                println!("Unknown command: {}", command);
            }
        }
    } else {
        println!("SYNX Tool v0.2.0");
    }
}
