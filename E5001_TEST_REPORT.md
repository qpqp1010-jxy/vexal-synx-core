# SYNX 工具集 E5001 篡改测试报告

## 修复说明
**根因**: `src/main.rs` 中 `check` 命令调用 `execute_tool("verify", &args[2..])`，但 `execute_tool` 内部访问 `args[1]` 且要求 `args.len() >= 2`。由于只传递了 1 个参数（文件路径），校验逻辑**从未被执行**。

**修复**: 修改 `execute_tool` 中 `pack`/`verify` 的参数索引，使其匹配 `main.rs` 实际传递的参数（从 `args[0]` 开始计数）。

## 构建状态
✅ 编译成功 (0 errors, 7 warnings - unused imports/variables)

## 测试结果

### 1. 打包测试
```
.\target\release\synx-tool.exe pack "examples\test.synx" "tests\test_output.synxm"
```
✅ 成功创建容器，文件大小: 2304 bytes

### 2. 校验测试（未篡改文件）
```
.\target\release\synx-tool.exe check "tests\test_output.synxm"
```
✅ 校验通过（返回成功信息）

### 3. E5001 篡改测试

#### 3.1 资源区篡改（第 100 字节）
```powershell
# 修改资源区第 100 字节 (original 0x22 -> 0xFF)
$data = [System.IO.File]::ReadAllBytes("tests\test_output_backup.synxm")
$data[100] = 255
[System.IO.File]::WriteAllBytes("tests\test_output_tampered_resource.synxm", $data)
```

**Tampering Verified**: Original byte 100 = 0x22, Tampered = 0xFF ✅

**结果**: ✅ E5001: Hash mismatch detected
**退出码**: 101 (非0) ✅

#### 3.2 尾部篡改
```powershell
# 修改最后一个字节
$data = [System.IO.File]::ReadAllBytes("tests\test_output_backup.synxm")
$data[$data.Length - 1] = 255
[System.IO.File]::WriteAllBytes("tests\test_output_tampered_tail.synxm", $data)
```

**Tampering Verified**: Last byte = 0xFF ✅

**结果**: ✅ E5001: Hash mismatch detected
**退出码**: 101 (非0) ✅

## 结论
- E5001 逻辑已完整实现并按预期工作
- 资源区篡改和尾部篡改均能正确触发哈希校验失败
- 错误消息: `E5001: Hash mismatch detected`
- 退出码: 101 (非0)
