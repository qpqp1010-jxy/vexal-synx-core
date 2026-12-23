# SYNX v0.2 编译链工具集 验收报告

## 项目状态

**验收状态**：🟡 待复核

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
│   ├── front.rs           # synx_front 词法/语法/AST
│   ├── semantic.rs        # synx_semantic 语义/权限/白名单
│   ├── ir.rs              # synx_ir AST→IR
│   ├── pack.rs            # synx_pack 容器打包
│   ├── verify.rs          # synx_verify 容器校验
│   ├── inspect.rs         # synx_inspect 查看器
│   ├── doctor.rs          # synx_doctor 环境检查
│   └── errors.rs          # 错误码表
├── tests/                 # 测试用例
└── examples/              # 示例文件
    ├── test.synx
    ├── math_cuda.dll (210 bytes)
    ├── math_cuda.synxdecl
    ├── data_cleaner.exe (210 bytes)
    └── data_cleaner.synxdecl
```

## 工具列表 (v0.2 必过项)

### 1. synx-front.exe
- 读 .synx 源码
- 词法/语法解析
- 输出 AST JSON
- 错误：E0001 / E1001 / E1002 / E1003

### 2. synx-semantic.exe
- 读 AST + .synxdecl
- 缺权限 E9005；非法/不匹配 E3001
- .synxdecl 缺失 E2002、格式错误 E2001
- exports 白名单未列函数 E2003
- 输出语义结果 JSON

### 3. synx-ir.exe
- AST → IR
- 解析 @ cpu / @ gpu0 / @ gpu1 / @ igpu / @ remote
- 同设备融合/跨设备 transfer 最小标记
- 量化配置占位
- 输出 IR JSON

### 4. synx-pack.exe
- 读源码 + 资源 + .synxdecl
- 生成 .synxm 五段
- 资源索引表 decl 内联 JSON
- 计算资源 SHA256 与尾部全局 SHA256
- 输出容器大小、五段长度、资源列表
- 写入失败 E4001

### 5. synx-verify.exe
- 读 .synxm
- 校验魔数头
- 校验五段长度/offset/size
- 校验每个资源 SHA256
- 校验内联 decl JSON 合法、字段齐全
- 校验尾部全局 SHA256
- 篡改资源/尾部 → E5001，退出码非 0
- 输出 Expected/Actual

### 6. synx-inspect.exe
- 查看 manifest、五段长度、资源列表、内联 decl、placement
- 不修改文件

### 7. synx-doctor.exe
- 检查工具链 exe
- 检查测试目录/DLL/EXE/.synxdecl
- 检查权限声明/白名单
- 输出可读诊断

### 11. synx-tool.exe
- 统一入口/编排
- pack/check/inspect/doctor/test
- 可调用上述 exe，各 exe 独立可用

## v0.2 后续工具（保留骨架，不计入通过项）

- `aipkg.exe` - 库管理工具
- `synx-model.exe` - 模型管理工具
- `synx-restore.exe` - 恢复工具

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

## 验收项状态

### 已完成
- [x] 创建所有工具源码文件
- [x] 实现基本功能框架
- [x] 使用 Rust 标准库，无外部依赖
- [x] 删除所有 Python 文件
- [x] 所有工具框架创建完成
- [x] 修复所有编译错误
- [x] 成功编译所有工具
- [x] 确认资源大小为真实文件大小 (210 + 210 = 420 bytes)

### 待验证
- [ ] 所有工具能真正编译运行
- [ ] 错误码能正确触发
- [ ] SHA256 校验准确
- [ ] 容器结构完全符合规范
- [ ] 资源大小和偏移正确
- [ ] 受保护文件机制有效
- [ ] 依赖树分析功能完整
- [ ] 模型下载功能可用
- [ ] 恢复工具能正确工作

## 总结

**v0.2 验收状态**：待复核

所有基础框架已完成，需要进一步完善和测试验证。
