# BINARY_SPEC.md (v0.2 基础规范)

## 0. 版本与范围

- 版本：v0.2
- 状态：第一版开发基线（已冻结）
- 范围：
  - .synxm 容器格式（分段带长度 + 资源索引表）
  - .synxdecl schema
  - 错误码表（第一版 10 个）
  - declare_permission 语义
  - 零信任同名依赖规则
  - 本地 API 基础约束
  - import std.* / import sdd.* 语法占位

## 1. .synxm 容器格式

### 1.1 总体结构

```text
[1] 魔数头
[2] 元数据段
[3] AST 段
[4] 资源区
[5] 尾部校验
```

除魔数头外，每段带 4 字节大端长度（u32），便于截断/扫描/校验。

### 1.2 魔数头

```text
--- SYNX-SECURE-CONTAINER ---\n
```

### 1.3 元数据段

```text
[4 bytes] meta_len (u32 big-endian)
[meta_len bytes] UTF-8 JSON
```

元数据至少包含：

```json
{
  "container_version": "0.2",
  "toolchain_version": "0.1.0",
  "target": "windows-x64",
  "source_file": "test.synx",
  "permissions": ["external_bin:external_exec"],
  "dependencies": [
    {
      "name": "math_cuda.dll",
      "kind": "dll",
      "display_name": "矩阵加速库",
      "reason": "底层矩阵计算",
      "guarantee": "仅读取显存",
      "sha256": "...",
      "decl": "math_cuda.synxdecl"
    }
  ],
  "exports": ["matmul", "transpose"],
  "created_at": "2026-..."
}
```

补充说明（硬性）：

· dependencies[].decl 仅作来源记录/展示；
· 可为空字符串或原始 .synxdecl 路径；
· 不得用于运行时加载；
· 运行时校验一律以资源索引表内联 decl 为准；
· 资源区索引表中的 decl 为内联 JSON 字符串。

### 1.4 AST 段

```text
[4 bytes] ast_len (u32 big-endian)
[ast_len bytes] Base64(UTF-8 AST JSON)
```

### 1.5 资源区

```text
[4 bytes] resource_index_len (u32 big-endian)
[resource_index_len bytes] UTF-8 JSON 索引表
[资源字节流，按索引顺序连续排列]
```

索引表：

```json
{
  "resources": [
    {
      "name": "math_cuda.dll",
      "kind": "dll",
      "offset": 0,
      "size": 123456,
      "sha256": "...",
      "decl": "{\"schema_version\":\"0.2\",\"name\":\"math_cuda.dll\",\"kind\":\"dll\",\"abi\":\"cdecl\",\"arch\":\"x64\",\"exports\":[\"matmul\",\"transpose\"],\"imports\":[\"kernel32.dll\"],\"sha256\":\"...\",\"permissions\":[\"external_exec\"],\"display_name\":\"矩阵加速库\",\"reason\":\"底层矩阵计算\",\"guarantee\":\"仅读取显存\"}"
    }
  ]
}
```

硬性规则：

· offset 相对资源字节流起点；
· size 为原始字节长度；
· sha256 为该资源原始字节哈希；
· decl 第一版写死为内联 .synxdecl 的 JSON 字符串，不填外部路径；
· 不允许资源偏移/长度重叠或越界；
· 资源名必须与源码 import、内联 decl.name 一致。

### 1.6 尾部校验

```text
[32 bytes] 全局 SHA256
```

· 覆盖前面所有字节（魔数头 + 元数据段 + AST 段 + 资源索引 + 资源字节流）；
· 不覆盖尾部自身。

## 2. .synxdecl schema

### 2.1 文件性质

· UTF-8 JSON；
· 与 DLL/EXE 同名，如 math_cuda.dll ↔ math_cuda.synxdecl；
· 必须存在，否则 E2002；
· 格式错误报 E2001；
· 打包时其内容内联进 .synxm 资源索引表 decl 字段。

### 2.2 必填字段

```json
{
  "schema_version": "0.2",
  "name": "math_cuda.dll",
  "kind": "dll",
  "abi": "cdecl",
  "arch": "x64",
  "exports": ["matmul", "transpose"],
  "imports": ["kernel32.dll"],
  "sha256": "...",
  "permissions": ["external_exec"],
  "display_name": "矩阵加速库",
  "reason": "底层矩阵计算",
  "guarantee": "仅读取显存"
}
```

### 2.3 字段规则

· name：必须与物理文件名完全一致；
· kind：dll / exe；
· abi：DLL 必填，如 cdecl / stdcall；
· arch：x64 / arm64；
· exports：DLL 导出函数白名单，源码调用未列函数报 E2003；
· imports：允许依赖的系统/其他 DLL 列表；
· sha256：二进制原始字节哈希，加载时校验；
· permissions：允许的能力，必须与 declare_permission 对应；
· display_name / reason / guarantee：中英文展示与用户确认信息。

### 2.4 EXE 差异

EXE 无 abi/exports，但仍需：

· name、kind、arch、sha256、permissions；
· 可选 args_schema、stdio_protocol、timeout_ms。

## 3. 错误码表（v0.2）

错误码 含义 触发条件
E0001 语法错误 源码解析失败
E1001 非法后缀/编码 非 UTF-8 或后缀不在规范内
E1002 文件不存在 源码/声明/依赖缺失
E1003 物理文件名含中文 文件名含中文字符
E2001 .synxdecl 格式错误 JSON 不合法/字段缺失
E2002 缺少 .synxdecl import dll/exe 找不到同名声明
E2003 函数不在白名单 调用未在 exports 列出的函数
E3001 权限声明非法或不匹配 权限声明存在，但权限域/能力组合非法，或与 import 类型不匹配
E4001 容器写入/解析失败 段长度/偏移/索引异常
E5001 哈希校验失败 资源 SHA256 或尾部全局 SHA256 不匹配
E9005 缺少权限声明 有 import dll/exe 但无对应 declare_permission

3.1 错误码职责（硬性）

· 编译期缺权限声明 → 只报 E9005；
· 权限声明存在但组合非法或与 import 类型不匹配 → 只报 E3001；
· 两者互斥，不同时上报；
· 实现顺序：先检查是否存在声明；存在后再检查合法性/匹配性。

## 4. declare_permission 语义

### 4.1 语法

```synx
declare_permission("external_bin", "external_exec")
declare_permission("external_dll", "external_exec")
```

· 第一个参数：权限域/资源类型；
· 第二个参数：具体能力；
· 均为字符串字面量；
· 每个 import dll/exe 必须有匹配声明，否则 E9005。

### 4.2 第一版允许白名单

```text
external_bin  -> external_exec
external_dll  -> external_exec
```

规则：

· 不允许任意字符串；
· 非法组合或与 import 类型不匹配报 E3001；
· 权限声明写入 .synxm 元数据，客户端展示并校验。

### 4.3 权限字段语义（补充）

· **元数据 permissions 字段**：存储 declare_permission 的权限域，如 `["external_bin:external_exec"]`；
· **decl.permissions 字段**：存储能力列表，如 `["external_exec"]`；
· **DLL 用例**：`declare_permission("external_dll", "external_exec")`；
· **EXE 用例**：`declare_permission("external_bin", "external_exec")`。

## 5. 零信任同名依赖规则

· .synxm 资源索引表中声明的 DLL/EXE 为内置资源；
· 客户端加载时按索引表 + SHA256 校验；
· 用户本地同名文件默认不加载；
· 内置资源缺失/哈希不匹配 → 拒绝加载并报 E5001/E4001，不降级到用户本地文件；
· host_fallback 第一版默认关闭，不实现；
· 不允许源码/元数据用相对路径绕回宿主文件。

## 6. 本地 API 基础约束

· 默认只监听 127.0.0.1；
· 必须带 Authorization: Bearer sk-synx-...；
· x-claude-code-session-id / x-deepseek-harness-session-id 只用于会话路由与 GUI 同步，不作为唯一鉴权；
· 兜底 messages 指纹仅用于会话识别，不泄露内容；
· 防跨会话串流；
· 第一版可只做最小 /v1/models、/v1/chat/completions 占位。

## 7. import std.* / import sdd.* 语法占位

第一版只留语法位，不实现包管理：

```synx
import std.math
import sdd.audio
```

规则：

· std.* 官方保留；
· sdd.* 第三方导入前缀；
· 第一版遇到时给出“预留/暂未实现”诊断，不静默忽略；
· 安装名映射、aipkg、GitHub 索引等放第二阶段。

## 7.1 外部依赖 import 语法

```synx
import dll "math_cuda.dll"
import exe "data_cleaner.exe"
```

规则：

· import dll <path> 引入动态库；
· import exe <path> 引入可执行文件。

## 8. 第一版验收

· test.synx + math_cuda.dll + math_cuda.synxdecl + data_cleaner.exe + data_cleaner.synxdecl 能打包出 .synxm；
· 容器五段可解析，长度/偏移/哈希正确；
· 缺 declare_permission 报 E9005；
· 权限声明非法/类型不匹配报 E3001；
· 未白名单函数报 E2003；
· 缺 .synxdecl 报 E2002；
· 文件名含中文报 E1003；
· 篡改资源或尾部哈希报 E5001；
· 资源索引表 decl 与元数据 dependencies[].decl 不一致时，以索引表为准，不报错；元数据字段只作记录，不参与运行时判定；
· 客户端最小加载器能“读文件→校验→展示权限→放行/拒绝”，内存常驻后移。

## 9. 变更规则

· 字段/错误码冲突，一律 PR 里先改 BASIC_SPEC.md，再改代码；
· 本规范 v0.2 冻结后，第一版实现按此执行。
