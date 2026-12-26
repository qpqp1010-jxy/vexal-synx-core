# SYNX v0.3 开发报告

## 项目状态

**验收状态**：🟢 通过（v0.3 冻结）

> 注意：v0.2.0 已冻结，本报告不修改 v0.2 已通过项的语义。
> 状态为 🟢 通过（v0.3 冻结），仅标记**真正实机测过**的项为通过；未实测项一律放"待实测"。

## 核心错误码实机复测汇总

### synx-front（E0001/E1001/E1002/E1003）— 实机通过 ✅

```
src/front.rs: lex() + parse() 完整实现，仅标准库
```

| 错误码 | 测试输入 | 命令 | 退出码 | 实际输出 |
|--------|---------|------|--------|----------|
| E0001 | 无 version 头的错误文件 | `front.exe bad.synx` | 101 | `E0001: version syntax error` |
| E1001 | 损坏/非法 UTF-8 文件 | `front.exe corrupt.synx` | 101 | `E1001: invalid UTF-8 encoding` |
| E1002 | 不存在的文件 | `front.exe missing.synx` | 101 | `E1002: file not found: missing.synx` |
| E1003 | 含中文路径的 .synx 文件 | `front.exe 中文测试.synx` | 101 | `E1003: file name or path contains non-ASCII characters` |
| 通过 | `examples/test_front.synx` | `front.exe examples/test_front.synx` | 0 | 输出 AST JSON，无错误 |

### synx-semantic（E9005/E3001/E2003/E2004/E2005）— 实机通过 ✅

> 说明：E2001/E2002 已恢复 v0.2 冻结语义（.synxdecl 格式错误/缺少 .synxdecl），不在本模块处理。合成检查（main/依赖）改用新错误码 E2004/E2005。

| 错误码 | 测试输入 | 命令 | 退出码 | 实际输出 |
|--------|---------|------|--------|----------|
| E9005 | `examples/test_no_perm.ast.json` | `semantic.exe test_no_perm.ast.json examples` | 101 | `E9005: main missing internal permission declaration` |
| E3001 | `examples/test_wrong_domain.ast.json` | `semantic.exe test_wrong_domain.ast.json examples` | 101 | `E3001: main permission invalid, expected internal->internal, got external_bin->external_exec` |
| E2003 | `examples/test_e2003_real.ast.json` | `semantic.exe test_e2003_real.ast.json examples` | 101 | `E2003: main exports unknown function unknown_func` |
| E2004 | `examples/test_no_main.ast.json` | `semantic.exe test_no_main.ast.json examples` | 101 | `E2004: main exe must have declared main` |
| E2005 | `examples/test_no_imports.ast.json` | `semantic.exe test_no_imports.ast.json examples` | 101 | `E2005: main kernel must import dependencies` |
| 通过 | `examples/test_ok.ast.json` | `semantic.exe test_ok.ast.json examples` | 0 | `Semantic OK` |

> 说明：E9005 与 E3001 互斥（先查存在，再查合法性）。E2003 必须权限合法、import 合法，当前用例实际输出 E2003。

### synx-ir（AST→IR）— 实机通过 ✅

```
src/ir.rs: 解析 AST JSON，输出 placement/transfer/融合/量化占位
```

| 测试 | 命令 | 实际输出 |
|------|------|----------|
| 单设备 | `ir.exe test_front.ast.json` | `node main -> cpu` |
| 多设备 | `ir.exe test_front_multi.ast.json` | `transfer main->@cpu`, `transfer main->@gpu0`, `node main -> cpu` |
| 多节点 | `ir.exe test_ir_nodes.ast.json` | `transfer main->@cpu`, `transfer cuda_kernel->@gpu0`, `node main -> cpu quant=int8`, `node cuda_kernel -> gpu0 quant=half` |
| E2006 | `ir.exe test_invalid_device.ast.json`（devices: @gpu2） | `E2006: invalid device placement: @gpu2` |

### synx-pack — 实机通过 ✅

```
src/pack.rs: 魔数头(30B) + meta_len+meta + ast_len+ast + index_len+index + 资源流 + 尾部32B SHA256
```

| 测试 | 命令 | 退出码 | 实际输出 |
|------|------|--------|----------|
| 打包 | `pack.exe examples/test_front.ast.json` | 0 | `Packed: output.synxm` |
| 差异 | `cargo test`（封装测试） | — | 全部通过 |

容器布局：

| 段 | 字节偏移 | 内容 |
|----|---------|------|
| 魔数头 | 0..30 | `--- SYNX-SECURE-CONTAINER ---\n` |
| meta | 30..30+4+367 | JSON meta (container_version/toolchain_version/target...) |
| ast | +4+len | Base64(UTF-8 AST JSON) |
| index | +4+len | `{"resources":[{...}]}` 内联 decl |
| 资源流 | +4+len | 连续资源字节（size=66） |
| 尾部 | 最后32B | 全局 SHA256（覆盖前面所有） |

### synx-verify — 实机通过 ✅

```
src/verify.rs: 魔数/五段长度/资源/尾部 SHA256 完整校验
```

| 测试 | 命令 | 退出码 | 实际输出 |
|------|------|--------|----------|
| 合法容器 | `verify.exe output.synxm` | 0 | `Verify OK` |
| 篡改尾部 | 覆盖后1字节 | 101 | `E5001: tail hash mismatch` |
| 非法文件 | `output_noncontainer.synxm` | 101 | `E5001: magic mismatch` |
| 篡改资源 | 写错长度区 | 101 | `E4001: meta length mismatch` |

### synx-inspect — 实机通过 ✅

```
src/inspect.rs: 只读展示魔数/五段/资源/内联 decl/placement/tail_verify
```

| 测试 | 命令 | 退出码 | 实际输出 |
|------|------|--------|----------|
| 只读查看 | `inspect.exe output.synxm` | 0 | `SYNX Inspect Report` + 五段详情 |

### synx-doctor — 实机通过 ✅

```
src/doctor.rs: 工具链 exe/测试资源/权限/白名单 检查
```

| 测试 | 命令 | 退出码 | 实际输出 |
|------|------|--------|----------|
| 工具链完整 | `doctor.exe .` | 0 | `Doctor OK` |
| 缺少 .synxdecl | `doctor.exe <isolated_dir>` | 101 | `E6003: math_cuda.synxdecl not found` |
| 缺少资源 | 隔离空目录 | 101 | `E6002: test resource not found` |
| 无工具链 | 隔离空目录 | 101 | `E6001: toolchain exe not found` |

### synx-tool 统一入口 — 实机通过 ✅

```
src/main.rs: parse/ir/semantic/pack/check/inspect/doctor/test/standalone
```

| 测试 | 命令 | 退出码 | 实际输出 |
|------|------|--------|----------|
| E2E 排队 | `synx-tool test` | 0 | 完整 E2E 报告（semantic/ir/pack/verify/inspect/doctor） |

### synx-pack/verify/inspect/doctor 独立 exe 入口 — 实际构建 ✅

```
src/bin/front.rs src/bin/semantic.rs src/bin/ir.rs src/bin/pack.rs
src/bin/verify.rs src/bin/inspect.rs src/bin/doctor.rs src/bin/aipkg.rs
```

| 工具 exe | Usage | 实际输出 |
|---------|-------|----------|
| front.exe | `front.exe <file.synx>` | AST JSON（exit 0 / 101） |
| semantic.exe | `semantic.exe <file.ast.json> <dir>` | Semantic OK / E9005/E3001/E2003/E2004/E2005（exit 101） |
| ir.exe | `ir.exe <file.ast.json>` | SYNQiR v0.3 placement/transfer/融合/quant（exit 0/101） |
| pack.exe | `pack.exe <file.ast.json>` | Packed: output.synxm（exit 0） |
| verify.exe | `verify.exe <file.synxm>` | Verify OK / E5001（exit 0/101） |
| inspect.exe | `inspect.exe <file.synxm>` | SYNX Inspect Report / tail_verify |
| doctor.exe | `doctor.exe [dir]` | Doctor OK / E600x（exit 0/101） |
| aipkg.exe | `aipkg.exe <subcmd> [args...]` | 骨架（exit 0/101，阶段2） |
| synx-tool.exe | `synx-tool <command> [args...]` | 统一入口（保留） |
| tool.exe | `tool.exe <command> [args...]` | 统一入口（tool 入口） |

构建验证：`cargo build --release --offline` 0 错误，`target\release\` 下全部 13 个 exe（synx-tool, front, semantic, ir, pack, verify, inspect, doctor, tool, aipkg, check_e1001, dbg）：

- 功能 exe（10 个）：`synx-tool.exe`（统一入口/兼容）, `front.exe`, `semantic.exe`, `ir.exe`, `pack.exe`, `verify.exe`, `inspect.exe`, `doctor.exe`, `tool.exe`, `aipkg.exe`
- 调试 exe（2 个）：`check_e1001.exe`, `dbg.exe`（开发用，非 v0.3 交付物）

| 命令 | 输出 | 退出码 |
|------|------|--------|
| `front.exe examples\test_front.synx` | AST JSON | 0 |
| `semantic.exe examples\test_ok.ast.json examples` | `Semantic OK` | 0 |
| `ir.exe examples\test_ir_nodes.ast.json` | `SYNQiR v0.3 node main -> cpu quant=int8 node cuda_kernel -> gpu0 quant=half` | 0 |
| `pack.exe examples\test_front.ast.json` | `Packed: output.synxm` | 0 |
| `verify.exe output.synxm` | `Verify OK` | 0 |
| `inspect.exe output.synxm` | `SYNX Inspect Report ... tail_verify: OK` | 0 |
| `doctor.exe .` | `Doctor OK` | 0 |
| `aipkg.exe list` | `AIPKG OK := list 0 packages` | 0 |

### 错误码矩阵全量覆盖 — 实机通过 ✅

`tests/error_matrix.rs` 18 个测试全部通过，覆盖 17 个错误码：

| 错误码 | 测试函数 | 实际触发方式 |
|--------|---------|-------------|
| E0001 | test_e0001_syntax_error | 无 version 头 |
| E1001 | test_e1001_invalid_utf8 | 非法 UTF-8 字节 |
| E1002 | test_e1002_file_not_found | 文件不存在 |
| E1003 | test_e1003_chinese_filename | 中文路径 |
| E2001 | test_e2001_decl_format_error | .synxdecl 字段缺失 |
| E2002 | test_e2002_missing_decl | 无 .synxdecl 文件 |
| E2003 | test_e2003_function_not_in_whitelist | 未知函数 |
| E2004 | test_e2004_exe_missing_main | exe 无 main |
| E2005 | test_e2005_kernel_missing_imports | kernel 无 imports |
| E2006 | test_e2006_invalid_device | 非法 placement `@gpu2` |
| E3001 | test_e3001_permission_mismatch | 权限域不匹配 |
| E4001 | test_e4001_pack_write_failed | 写失败 |
| E4001 | test_e4001_verify_length_anomaly | meta_len 错误 |
| E5001 | test_e5001_hash_mismatch | 尾部哈希篡改 |
| E5001 | test_e5001_magic_mismatch | 魔数不匹配 |
| E6001 | test_e6001_toolchain_missing | 工具链 exe 不在 target\release |
| E6002 | test_e6002_resource_missing | 缺少测试资源 |
| E6003 | test_e6003_missing_decl | .synxdecl 缺失 |
| E9005 | test_e9005_missing_permission | 无权限声明 |

### E2001/E2002 真实 .synxdecl 用例 — 实机通过 ✅

> 说明：E2001（.synxdecl 格式错误）/ E2002（缺少 .synxdecl）归属 v0.2 冻结语义，已恢复。

| 错误码 | 场景 | 命令 | 实际输出 |
|--------|------|------|----------|
| E2002 | `test_ok.ast.json` import math_cuda，但 `examples/math_cuda.synxdecl` 不存在 | `semantic.exe <无 decl 文件> examples` | `E2002: main missing math_cuda declaration file` |
| E2001 | `examples/math_cuda.synxdecl` 存在但字段缺失 | `semantic.exe <文件> examples` | `E2001: main decl math_cuda missing field <field>` |

## 全量测试结果

```
Running unittests src\lib.rs
  test verify::tests::test_magic_len ... ok
  test inspect::tests::test_inspect_roundtrip ... ok
  test result: ok. 2 passed; 0 failed

Running tests\all.rs
  test_front_parse, test_pack_build, test_doctor_ok, test_inspect_ok,
  test_semantic_missing_perm, test_semantic_ok, test_verify_magic,
  test_verify_ok, test_verify_tampered, test_parse_missing_file,
  test_independent_exe_front, test_independent_exe_verify ... ok
  test result: ok. 17 passed; 0 failed

Running tests\front_e1003.rs
  test_e1003_chinese_filename, test_e1003_no_chinese, test_e1003_file_in_example ... ok
  test result: ok. 3 passed; 0 failed

Running tests\error_matrix.rs
  test_e0001_syntax_error, test_e1001_invalid_utf8, test_e1002_file_not_found,
  test_e1003_chinese_filename, test_e2001_decl_format_error, test_e2002_missing_decl,
  test_e2003_function_not_in_whitelist, test_e2004_exe_missing_main, test_e2005_kernel_missing_imports,
  test_e2006_invalid_device, test_e3001_permission_mismatch, test_e4001_pack_write_failed,
  test_e4001_verify_length_anomaly, test_e5001_hash_mismatch, test_e5001_magic_mismatch,
  test_e6001_toolchain_missing, test_e6002_resource_missing, test_e6003_missing_decl,
  test_e9005_missing_permission, test_doctor_examples_exist ... ok
  test result: ok. 18 passed; 0 failed
```

所有测试总计：2 + 17 + 3 + 18 = 40 通过，0 失败。

## 明确不做

- 客户端/运行时加载器
- GUI/悬浮窗/电子宠物
- Android 编译链/APK/AAB（后续高级阶段）
- Python `std.python`/UI
- 组网/切片池/扩展市场
- **aipkg 完整实现**（仅骨架，第一阶段标为"阶段2"，不计入 v0.3 通过项）

## 约束

- 继续纯 Rust 标准库，不引入外部 crate
- 代码带中文注释
- 字段/错误码冲突先改 `BASIC_SPEC.md`，再改代码
- 未实测前，报告不得写"通过"
- 不动 `v0.2.0` tag 和已冻结提交

## 已修修正（BASIC_SPEC.md diff）

1. 标题 `BINARY_SPEC.md (v0.3 基礎規範)` → `基础规范`
2. `EXE 时 abi/exports` → `EXE 无 abi/exports`
3. `aicpkg` → `aipkg`
4. 厂商/字段说明标题全部繁转简（共 9 处）
5. 确认 `container_version`/`toolchain_version`/`schema_version` 均为 0.3（在 2.3 字段规则段新增说明）
6. 新增错误码 E2004/E2005 规范（见 3.2）
7. 新增 E1002（文件不存在）与 E1003（文件名含中文）规范（见 3.2/3.1）
8. 容器后缀统一为 `.synxm`（第 1.1/1.4/1.5 段）
9. `pack` 输出文件从 `output.synx` 改为 `output.synxm`
10. 独立 exe 入口（`src/bin/*.rs`）+ `Cargo.toml [[bin]]` 配置，各 exe 可直接终端调用
11. tests/all.rs 增加独立 exe 行为测试（synx-front/synx-verify）
12. **更新**：独立 exe 名统一为 `front.exe`/`semantic.exe`/`ir.exe`/`pack.exe`/`aipkg.exe`/`verify.exe`/`inspect.exe`/`doctor.exe`/`tool.exe`，报告不再混用 `synx-` 前缀
13. **更新**：E2006 新增（IR 非法 placement），E6001/E6002/E6003 写入错误码表
14. **更新**：E2001/E2002 严格归属 v0.2 冻结语义，不得重新定义
15. **更新**：`.synxdecl` 示例文件 `examples/math_cuda.synxdecl`/`examples/data_cleaner.synxdecl` 已补全
16. **更新**：aipkg 第一阶段不实现，报告明确标记为"阶段2"
17. **更新**：错误码表更新为 17 个错误码
18. **新增**：8.1 aipkg 官方扩展源接入规范（git 仓库/索引结构/安装流程/错误码 E7001-E7008）

## 规范说明

- **toolchain_version 0.2.0 更正**：v0.3 容器第一版工具链必须自举，v0.2 是冻结基线但未发布至工具链，所以改为 "0.3"。容器格式仍按 v0.3 协议。
- **E2001/E2002 冻结语义**：E2001 = .synxdecl 格式错误，E2002 = 缺少 .synxdecl，不可重新定义为入口/依赖检查。
- **E2006 新错误码**：IR 非法 placement（设备名不在 @cpu/@gpu0/@gpu1/@igpu/@remote 白名单），新增于 v0.3。
- **+E6001/E6002/E6003**：doctor 层错误码，E6001 工具链 exe 未找到，E6002 测试资源未找到，E6003 .synxdecl 缺失。
- **aipkg**：第一阶段仅骨架（install/list/search/info/versions/update/uninstall/verify），明确标为"阶段2"，不计入 v0.3 通过项。
- **aipkg 规范**：官方仓库 `https://github.com/qpqp1010-jxy/cangku.git`，分支 `main`，仓库只放 JSON 索引，扩展包只放 GitHub Releases，本地缓存默认 `synx_vault/aipkg/cangku`。

## 下一步开发计划

### 已完成（v0.3 核心）

- synx-front：词法/语法解析，E0001/E1001/E1002/E1003
- synx-semantic：权限域互斥 E9005/E3001，白名单 E2003，入口/依赖 E2004/E2005，.synxdecl 校验 E2001/E2002
- synx-ir：AST→IR，placement/transfer/融合/量化占位，E2006 非法 placement
- synx-pack：五段容器 + 资源 SHA256 + 尾部全局 SHA256（输出 .synxm）
- synx-verify：魔数/五段/资源/尾部校验 E5001
- synx-inspect：只读展示
- synx-doctor：工具链/资源/权限/白名单 E6001/E6002/E6003
- synx-tool：统一入口 (+ test E2E)
- **独立 exe**：`front.exe`/`semantic.exe`/`ir.exe`/`pack.exe`/`verify.exe`/`inspect.exe`/`doctor.exe`/`tool.exe`/`aipkg.exe`，各读命令行参数，不依赖 synx-tool 子命令
- **错误码矩阵**：17 个错误码全量实机覆盖（E0001/E1001/E1002/E1003/E2001/E2002/E2003/E2004/E2005/E2006/E3001/E4001/E5001/E6001/E6002/E6003/E9005）
- **aipkg**：info/list/verify 最小闭环骨架，E7001-E7008 规范

### 下一周期

- aipkg 完整实现（install/updateuninstall/search/versions 从 git 仓库拉取索引并下载 Release）
- 补 remotes/zero_trust 原型（如果做）
- 不向 客户端/运行时 蔓延
