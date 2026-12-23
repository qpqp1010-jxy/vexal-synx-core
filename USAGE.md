# SYNX 工具链 v0.2 使用说明

## 环境准备

```cmd
REM 确认 Rust 工具链
cargo --version
rustc --version

REM 进入项目目录
cd C:\Users\Administrator\Desktop\AI\synx-tool
```

## 快速开始

### 1. 查看帮助

```cmd
target\release\synx-tool.exe --help
```

### 2. 生成测试包

```cmd
target\release\synx-tool.exe pack tests\test.synx tests\test.synxm
```

### 3. 校验容器

```cmd
target\release\synx-tool.exe check tests\test.synxm
```

### 4. 运行测试

```cmd
target\release\synx-tool.exe test
```

## 构建项目

```cmd
REM 开发构建
cargo build --offline

REM 发布构建（优化）
cargo build --release --offline
```

## 运行测试

```cmd
REM 运行所有测试
cargo test --offline

REM 运行发布测试
cargo test --release --offline
```

## 示例文件

项目目录 `examples/` 包含：
- `test.synx` - 测试源码
- `math_cuda.synxdecl` - math_cuda.dll 的声明文件
- `data_cleaner.synxdecl` - data_cleaner.exe 的声明文件

## 生成产物

- `target/debug/synx-tool.exe` - 开发版
- `target/release/synx-tool.exe` - 发布版
- `test_output.synxm` - 测试生成的容器文件

## 模块说明

| 文件 | 功能 |
|------|------|
| container.rs | .synxm 容器格式实现 |
| decl_schema.rs | .synxdecl schema 校验 |
| errors.rs | 错误码定义 |
| permission.rs | declare_permission 语义 |
| zero_trust.rs | 零信任依赖规则 |
| import_grammar.rs | import 语法占位 |
| cli.rs | CLI 参数解析 |

## 注意

- 项目使用纯 Rust 标准库，无外部 crate 依赖
- 所有代码遵循 BASIC_SPEC.md v0.2 规范
- 无 Python 代码
