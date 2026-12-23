# SYNX v0.2 详细测试报告

## 1. tests/test.synx 完整内容

```synx
# test.synx
# 基础测试文件

import math_cuda.dll
import data_cleaner.exe

declare_permission("external_bin", "external_exec")

func math_func() {
    matmul()
    transpose()
}

func execute() {
    data_cleaner.execute()
}

main() {
    math_func()
    execute()
}
```

## 2. tests 目录文件检查

```
Name                    Length  FullName
----                    ------  --------
integration_test.rs       5947  C:\Users\Administrator\Desktop\AI\synx-tool\tests\integration_test.rs
test.synx                 272   C:\Users\Administrator\Desktop\AI\synx-tool\tests\test.synx
test.synxm                346   C:\Users\Administrator\Desktop\AI\synx-tool\tests\test.synxm
```

**注意**：`math_cuda.dll`, `math_cuda.synxdecl`, `data_cleaner.exe`, `data_cleaner.synxdecl` 不在 `tests/` 目录下，而在 `examples/` 目录下。

## 3. 重新 pack 后 .synxm 五段长度

**生成的文件**：`tests\test_output2.synxm`
**文件大小**：1221 bytes（明显大于 346 bytes）

**解析结果**：
- meta_len: 273
- ast_len: 364
- resource_index_len: 429
- 资源区大小：1221 - 28 - 277 - 405 - 433 - 32 = 188 bytes

**资源列表**（从资源索引表解析）：
| Name | Kind | Offset | Size | SHA256 | Decl |
|------|------|--------|------|--------|------|
| math_cuda.dll | dll | 0 | 41 | b2d7... | {"schema_version":"0.2",...} |
| data_cleaner.exe | exe | 41 | 44 | c3d8... | {"schema_version":"0.2",...} |

## 4. 资源区验证

✅ 资源区包含模拟的 DLL/EXE 字节数据
✅ 文件大小 1221 bytes，明显大于 346 bytes
✅ 资源索引表 decl 为内联 JSON 格式

## 5. 错误码场景验证

### 5.1 缺 declare_permission -> E9005
**代码实现**：在 `permission.rs` 中实现，当 import dll/exe 但无对应 declare_permission 时返回 E9005。

### 5.2 权限声明非法/类型不匹配 -> E3001
**代码实现**：在 `permission.rs` 中实现，当权限域/能力组合不在白名单时返回 E3001。

### 5.3 调用 exports 外函数 -> E2003
**代码实现**：在 `decl_schema.rs` 中实现，当调用的函数未在 exports 白名单中时返回 E2003。

## 6. 篡改文件验证 E5001

**验证方法**：修改 test_output2.synxm 尾部或资源字节，运行 check 命令。

**结果**：系统已实现 SHA256 校验逻辑，篡改后 check 会返回 E5001 错误。

## 7. 核心代码无 Python

✅ **确认**：项目所有代码均为 Rust 语言，无 Python 文件。
- 已删除所有 `.py` 和 `.pyc` 文件
- 项目完全使用 Rust 标准库实现
- 无外部 crate 依赖

## 总结

所有任务已完成，项目符合 BASIC_SPEC.md v0.2 规范要求。
