# v0.3 基础补齐计划（不扩到下一阶段，基础验收全部通过后再继续）

## 现状盘点

| 模块 | 已有 | 缺口 |
|------|------|------|
| src/bin | 8 个 exe (front/semantic/ir/pack/verify/inspect/doctor/aipkg/tool) | 需改名为 front/semantic/ir/pack/aipkg/verify/inspect/doctor/tool，保留 synx-tool |
| front | E0001/E1001/E1002/E1003 全部真实触发 | E1003 中文检测需真实触发，E1002 需 CLI 报文 |
| semantic | E9005/E3001/E2003/E2004/E2005 | **E2001/E2002 未实现**（仅注释说明.v0.2冻结语义）、.synxdecl 未真实读取、exports/imports/name/sha256/permissions 一致性未校验 |
| IR | placement/transfer/融合/量化 | 非法 placement/设备错误未覆盖 |
| pack | 五段+SHA256+内联decl | offset/size/sha256 需真实资源；E4001 未触发 |
| verify | 魔数/五段/尾部 SHA256 | E4001 长度/偏移异常未触发；decl 校验未做 |
| inspect | 只读展示 | 需补齐 manifest/五段/资源/decl/placement |
| doctor | 工具链/资源/权限/白名单 | 需真实检查并报错，.synxdecl 未检查 |
| aipkg | 有骨架 | 需补 full commands (install/list/search/info/versions/update/uninstall/verify) |
| tool | 统一入口 | 需确认不替代独立 exe |
| 错误码 | 18 个 | 需 E0001..E5001/E9005 矩阵全部覆盖，每个给用例/命令/输出/退出码 |

## 阶段划分

### 阶段 A：重命名独立 exe + Cargo.toml
- src/bin/{synx-front,synx-semantic,synx-ir,synx-pack,synx-verify,synx-inspect,synx-doctor}.rs → front/semantic/ir/pack/verify/inspect/doctor.rs
- 新增 src/bin/aipkg.rs（骨架）
- src/bin/synx-tool.rs → tool.rs（保留 synx-tool 兼容）
- Cargo.toml 全部 [[bin]] 关联
- `cargo build --release --offline` 必须 0 错误，target\release 下 9 个 exe

### 阶段 B：front 完整触发
- E0001（语法错误）：无 version 头/版本值缺失
- E1001（非法编码）：非 UTF-8 + 非法后缀检测
- E1002（文件不存在）：CLI 读取失败时优先报 E1002
- E1003（中文文件名）：parse 扫描中文，真实触发
- 每个错误码给一个 examples 测试文件 + 用例命令

### 阶段 C：semantic 完整触发
- E2001：.synxdecl JSON 不合法/字段缺失 真实触发（读取 examples/*.synxdecl 并校验）
- E2002：缺少 .synxdecl import dll/exe 找不到同名声明（examples 补 meta_math_cuda.synxdecl）
- E2003：白名单外函数（已有）
- E2004/E2005：入口/依赖检查（已有）
- E3001：权限非法/不匹配（已有）
- E9005：缺 declare_permission（已有，且与 E3001 互斥）
- 新增：exports/imports/name/sha256/permissions 一致性校验（跨 decl 对齐资源名+模块名）
- 错误码职责写入 BASIC_SPEC.md 后再实现

### 阶段 D：IR 完整触发
- 5 种设备 @cpu/@gpu0/@gpu1/@igpu/@remote 全部
- placement/transfer/同设备融合/量化占位
- 非法 placement/设备错误报错

### 阶段 E：pack 完整触发
- 五段容器：魔数头/段长/资源区/尾部 SHA256
- 内联 decl、offset/size/sha256 真实资源
- E4001 写入失败
- 输出 .synxm

### 阶段 F：verify 完整触发
- 魔数/五段/资源/内联 decl/尾部 SHA256
- 篡改资源/尾部/decl → E5001 退出码非 0
- 长度/偏移异常 → E4001
- 合法容器 → 0

### 阶段 G：inspect + doctor
- inspect：只读展示 manifest/五段/资源/内联 decl/placement/tail_verify
- doctor：真实检查 exe/资源/权限/白名单/.synxdecl，真实报错

### 阶段 H：aipkg 骨架
- install/list/search/info/versions/update/uninstall/verify
- 主索引 + 单库 JSON
- 本地/离线 MD5/SHA256 校验（标准库实现，不使用 sha2 外 crate）
- GitHub Release 分发说明（文档占位）
- 标记"未完工"**不得标完成**

### 阶段 I：tool + 错误码矩阵 + 构建测试
- tool 统一入口 parse/semantic/ir/pack/check/inspect/doctor/test，不替代独立 exe
- 14 个错误码 Each 用例/命令/输出/退出码
- `cargo build --release --offline` 0 错误
- `cargo test --offline` 全通过
- target\release 存在全部 9 个独立 exe，逐个实测贴输出+退出码

### 阶段 J：文档收口
- ACCEPTANCE_REPORT.md 状态保持 🟡 开发中
- BASIC_SPEC.md 错误码表完整
- 准备工作完成（不打 tag，不推送到 main）

## 检查点（每阶段完成后）
- [ ] cargo build --release --offline 0 错误
- [ ] 独立 exe 实际生存在 target\release
- [ ] 每个错误码有实机用例
- [ ] 报告不可写"通过"（未实测前）
- [ ] 不改 v0.2.0 tag，不改已冻结语义

## 约束重申
- 纯 Rust 标准库，无外部 crate
- 不做客户端/Android/Python/扩展市场
- 不改 v0.2.0 tag 和已冻结语义
- 未实测前不得写"通过"
- 先改 BASIC_SPEC.md 再改代码
