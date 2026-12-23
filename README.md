# SYNX 编译链工具集 v0.2 项目

## 项目状态

**编写时间**：2026-12-20

## 项目结构

```
synx-tool/
├── BASIC_SPEC.md          # 基础规范
├── README.md              # 项目说明
├── PROTECTED_SOURCE_FORMAT.md  # 受保护源码格式说明
├── ACCEPTANCE_REPORT.md   # 验收报告
├── Cargo.toml             # Rust 项目配置
├── src/                   # 源代码
│   ├── lib.rs             # 库入口
│   ├── main.rs            # 统一入口 synx_tool
│   ├── utils.rs           # 数值计算/JSON工具
│   ├── front.rs           # synx_front 词法/语法/AST
│   ├── semantic.rs        # synx_semantic 语义/权限/白名单
│   ├── ir.rs              # synx_ir AST→IR
│   ├── pack.rs            # synx_pack 容器打包
│   ├── verify.rs          # synx_verify 容器校验
│   ├── inspect.rs         # synx_inspect 查看器
│   ├── doctor.rs          # synx_doctor 环境检查
│   ├── aipkg.rs           # aipkg 库管理
│   ├── model.rs           # synx_model 模型管理
│   ├── restore.rs         # synx_restore 恢复工具
│   └── errors.rs          # 错误码表
├── tests/                 # 测试用例
└── examples/              # 示例文件
```

## 构建说明

```bash
cd synx-tool
cargo build --release --offline
```

## 工具列表

- `synx-front.exe` - 词法/语法/AST 解析
- `synx-semantic.exe` - 权限/声明/白名单校验
- `synx-ir.exe` - AST→IR
- `synx-pack.exe` - .synxm 打包
- `synx-verify.exe` - 容器校验/篡改检测
- `synx-inspect.exe` - manifest/五段/资源/placement 查看
- `synx-doctor.exe` - 环境/工具链/文件检查
- `aipkg.exe` - 官方库/第三方库/第三方扩展库管理
- `synx-model.exe` - 模型源文件下载/导入
- `synx-restore.exe` - 恢复/还原编译链内置受保护源码
- `synx-tool.exe` - 统一入口/编排

## 错误码

| 错误码 | 含义 |
|--------|------|
| E0001 | 语法错误 |
| E1001 | 非法后缀/编码 |
| E1002 | 文件不存在 |
| E1003 | 物理文件名含中文 |
| E2001 | .synxdecl 格式错误 |
| E2002 | 缺少 .synxdecl |
| E2003 | 函数不在白名单 |
| E3001 | 权限声明非法或不匹配 |
| E4001 | 容器写入/解析失败 |
| E5001 | 哈希校验失败 |
| E9005 | 缺少权限声明 |

## 权限语义

- **DLL 文件**使用 `external_dll` 权限域
- **EXE 文件**使用 `external_bin` 权限域

## 导入语法

- 外部依赖: `import dll "xxx.dll"` / `import exe "xxx.exe"`
- 库占位: `import std.*` / `import sdd.*`

## 验收状态

**状态**：🟡 开发中

所有工具框架已完成，正在修复编译错误。
