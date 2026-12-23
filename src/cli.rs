/// CLI 参数定义
///
/// 提供 pack / check / test 子命令

pub struct CliArgs {
    pub command: Option<String>,
    pub source: Option<String>,
    pub output: Option<String>,
}

impl CliArgs {
    pub fn new() -> Self {
        CliArgs {
            command: None,
            source: None,
            output: None,
        }
    }

    pub fn parse(args: &[String]) -> Result<Self, String> {
        let mut cli = CliArgs::new();

        if args.len() > 1 {
            cli.command = Some(args[1].clone());
        }

        if args.len() > 2 {
            cli.source = Some(args[2].clone());
        }

        if args.len() > 3 {
            cli.output = Some(args[3].clone());
        }

        Ok(cli)
    }

    pub fn show_help() -> String {
        let mut help = String::new();
        help.push_str("SYNX Tool v0.2.0\n\n");
        help.push_str("Usage: synx_core <command> [options]\n\n");
        help.push_str("Commands:\n");
        help.push_str("  pack       打包 .synx 为 .synxm 容器\n");
        help.push_str("  check      校验 .synxm 容器\n");
        help.push_str("  test       简单测试\n");
        help.push_str("  help       显示此帮助信息\n");
        help.push_str("\n");
        help.push_str("Examples:\n");
        help.push_str("  synx_core pack test.synx output.synxm\n");
        help.push_str("  synx_core check output.synxm\n");
        help
    }

    pub fn print_usage() {
        println!("Usage: synx-tool <command> [options]");
        println!("Commands:");
        println!("  pack source output");
        println!("  check file");
        println!("  test");
        println!("  help");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_args() {
        let cli = CliArgs::parse(&["synx".to_string(), "help".to_string()]).unwrap();
        assert_eq!(cli.command, Some("help".to_string()));
    }
}
