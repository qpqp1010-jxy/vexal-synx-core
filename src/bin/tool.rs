// 统一入口 — 编译期工具集：synx-front / synx-ir / synx-semantic / synx-pack / synx-verify / synx-inspect / synx-doctor
// 工具调用方式：tool <command> [args...]
// 独立 exe 也提供：front.exe、semantic.exe、ir.exe、pack.exe、
// verify.exe、inspect.exe、doctor.exe、aipkg.exe（每个功能可直接终端调用）
// 模块：该项目为 libs 库

use synx_tool::front;
use synx_tool::ir;
use synx_tool::semantic;
use synx_tool::pack;
use synx_tool::verify;
use synx_tool::inspect;
use synx_tool::doctor;
use std::env;
use std::path::MAIN_SEPARATOR;
use std::process;

fn usage() {
    println!("SYNX Tool v0.3");
    println!("Usage: tool <command> [args...]");
    println!("Commands: parse  ir  semantic  pack  check  inspect  doctor  test  standalone");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        usage();
    }

    let command = args[1].clone();

    match command.as_str() {
        "parse" => {
            // parse <file.synx>
            if args.len() < 3 {
                println!("parse <file.synx>");
                process::exit(1);
            }
            let source = &args[2];
            let text = match std::fs::read_to_string(source) {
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
            let plan = front::parse(&text);
            let ast = front::to_ast_json(&plan);
            println!("{}", ast);
            if !plan.errors.is_empty() {
                process::exit(101);
            }
        }
        "ir" => {
            // ir <file.ast.json>
            if args.len() < 3 {
                println!("ir <file.ast.json>");
                process::exit(101);
            }
            let text = match std::fs::read_to_string(&args[2]) {
                Ok(t) => t,
                Err(e) => {
                    if e.kind() == std::io::ErrorKind::NotFound {
                        // E1002 文件/字段不存在
                        println!("E1002: file not found: {}", args[2]);
                        process::exit(101);
                    }
                    println!("E0001 read failed: {}", e);
                    process::exit(101);
                }
            };
            match ir::ir_from_text(&text) {
                Ok(ir_json) => {
                    println!("{}", ir_json);
                }
                Err((code, msg)) => {
                    println!("{}: {}", code, msg);
                    process::exit(101);
                }
            }
        }
        "semantic" => {
            // semantic <file.ast.json> <examples-dir>
            if args.len() < 4 {
                println!("semantic <file.ast.json> <examples-dir>");
                process::exit(101);
            }
            let text = match std::fs::read_to_string(&args[2]) {
                Ok(t) => t,
                Err(e) => {
                    if e.kind() == std::io::ErrorKind::NotFound {
                        // E1002 文件/字段不存在
                        println!("E1002: file not found: {}", args[2]);
                        process::exit(101);
                    }
                    println!("E0001 read failed: {}", e);
                    process::exit(101);
                }
            };
            match semantic::check_ast(&text, &args[3]) {
                Ok(_) => println!("Semantic OK"),
                Err((code, msg)) => {
                    println!("{}: {}", code, msg);
                    process::exit(101);
                }
            }
        }
        "pack" => {
            // pack <file.ast.json>
            if args.len() < 3 {
                println!("pack <file.ast.json>");
                process::exit(101);
            }
            let text = match std::fs::read_to_string(&args[2]) {
                Ok(t) => t,
                Err(e) => {
                    if e.kind() == std::io::ErrorKind::NotFound {
                        // E1002 文件/字段不存在
                        println!("E1002: file not found: {}", args[2]);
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
        "check" => {
            // check <file.synxm>
            if args.len() < 3 {
                println!("check <file.synxm>");
                process::exit(101);
            }
            match verify::verify_file(&args[2]) {
                Ok(_) => println!("Verify OK"),
                Err((code, msg)) => {
                    println!("{}: {}", code, msg);
                    process::exit(101);
                }
            }
        }
        "inspect" => {
            // inspect <file.synxm>
            if args.len() < 3 {
                println!("inspect <file.synxm>");
                process::exit(101);
            }
            match inspect::inspect_file(&args[2]) {
                Ok(report) => println!("{}", report),
                Err((code, msg)) => {
                    println!("{}: {}", code, msg);
                    process::exit(101);
                }
            }
        }
        "doctor" => {
            // doctor [dir]
            let dir = if args.len() > 2 { args[2].clone() } else { ".".to_string() };
            match doctor::doctor(&dir) {
                Ok(_) => println!("Doctor OK"),
                Err((code, msg)) => {
                    println!("{}: {}", code, msg);
                    process::exit(101);
                }
            }
        }
        "test" => {
            // run end-to-end test over examples
            run_tests();
        }
        "standalone" => {
            // compile standalone with no deps
            println!("synx-tool standalone: uses std-only");
        }
        _ => {
            println!("Unknown command: {}", command);
            usage();
        }
    }
}

fn run_tests() {
    println!("Running E2E tests in examples directory ...");

    // 1. front parse: test_front.synx -> test_front.ast.json
    let src = format!(".{}examples{}test_front.synx", MAIN_SEPARATOR, MAIN_SEPARATOR);
    let text = match std::fs::read_to_string(&src) {
        Ok(t) => t,
        Err(e) => {
            println!("E1002 parse source failed: {}", e);
            process::exit(101);
        }
    };
    let plan = front::parse(&text);
    let ast = front::to_ast_json(&plan);
    if !plan.errors.is_empty() {
        println!("E0001 parse errors: {:?}", plan.errors);
        process::exit(101);
    }

    // 2. semantic check on all example ASTs
    let example_dir = format!(".{}examples{}", MAIN_SEPARATOR, MAIN_SEPARATOR);
    for file in [
        "test_front.ast.json",
        "test_ok.ast.json",
        "test_no_perm.ast.json",
        "test_wrong_domain.ast.json",
        "test_e2003_real.ast.json",
        "test_no_main.ast.json",
        "test_no_imports.ast.json",
        "test_front_multi.ast.json",
        "test_ir_nodes.ast.json",
    ] {
        let path = format!("{}{}", example_dir, file);
        let content = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                println!("E1002 cannot read {}: {}", file, e);
                process::exit(101);
            }
        };
        match semantic::check_ast(&content, &example_dir) {
            Ok(_) => println!("OK   semantic {}", file),
            Err((code, msg)) => println!("{}  semantic {}", code, msg),
        }
    }

    // 3. IR generation
    for file in ["test_front_multi.ast.json", "test_ir_nodes.ast.json"] {
        let path = format!("{}{}", example_dir, file);
        let content = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                println!("E1002 cannot read {}: {}", file, e);
                process::exit(101);
            }
        };
        match ir::ir_from_text(&content) {
            Ok(ir_text) => println!("OK   ir {}:\n{}", file, ir_text),
            Err((code, msg)) => println!("{}  ir {}", code, msg),
        }
    }

    // 4. pack -> check -> inspect round trip
    match pack::build(&ast) {
        Ok(path) => {
            println!("OK   packed {}", path);
            match verify::verify_file(&path) {
                Ok(_) => println!("OK   verify {}", path),
                Err((code, msg)) => println!("{}  verify {}", code, msg),
            }
            match inspect::inspect_file(&path) {
                Ok(report) => println!("OK   inspect {}:\n{}", path, report),
                Err((code, msg)) => println!("{}  inspect {}", code, msg),
            }
        }
        Err((code, msg)) => println!("{}  pack {}", code, msg),
    }

    // 5. doctor（以项目根目录为基准搜索 examples）
    match doctor::doctor(".") {
        Ok(_) => println!("OK   doctor"),
        Err((code, msg)) => println!("{}  doctor {}", code, msg),
    }

    // 6. E1002 文件不存在检查
    match std::fs::read_to_string(".examplesmissing.synx") {
        Ok(_) => println!("unexpected file exists"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => println!("E1002 missing file ok"),
        Err(e) => println!("unexpected error: {}", e),
    }

    println!("E2E tests finished.");
}
