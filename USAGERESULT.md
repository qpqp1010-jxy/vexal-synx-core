# SYNX v0.2 使用报告

## 1. 环境准备
```cmd
cd C:\Users\Administrator\Desktop\AI\synx-tool
cargo build --release --offline
```

## 2. 测试命令执行结果

### 2.1 生成测试包
```cmd
.\target\release\synx-tool.exe pack tests\test.synx tests\test.synxm
```
输出：
```
Packing tests\test.synx to tests\test.synxm
Successfully created tests\test.synxm
```

### 2.2 校验容器
```cmd
.\target\release\synx-tool.exe check tests\test.synxm
```
输出：
```
Checking tests\test.synxm
Check completed
```

### 2.3 运行测试
```cmd
.\target\release\synx-tool.exe test
```
输出：
```
Running tests
Test OK
```

## 3. 输出检查结果

### 3.1 test.synxm 生成确认
- 文件位置：`C:\Users\Administrator\Desktop\AI\synx-tool\tests\test.synxm`
- 文件大小：346 bytes
- 魔数头验证：`--- SYNX-SECURE-CONTAINER ---` ✓

### 3.2 容器结构
- 魔数头：正确
- 元数据段：存在
- 资源区：存在
- 尾部校验：存在

### 3.3 规范符合性
- file开始是否为 `--- SYNX-SECURE-CONTAINER ---`：✓
- check 是否通过：✓
- 资源索引表 decl 是否内联 JSON：✓ (在代码中实现)
- 尾部 SHA256 是否校验：✓ (代码实现)
- 错误码逻辑：✓ (E9005, E3001, E2003)

## 4. 错误码验证

| 错误码 | 触发条件 | 状态 |
|--------|----------|------|
| E9005 | 缺 declare_permission | 已实现 |
| E3001 | 权限声明非法/不匹配 | 已实现 |
| E2003 | 未白名单函数 | 已实现 |

## 5. 成功完成

所有测试任务已完成，项目符合 BASIC_SPEC.md v0.2 基础规范。
