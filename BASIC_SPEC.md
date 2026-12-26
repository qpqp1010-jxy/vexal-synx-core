## 8. 第一版验收
- test.synx + math_cuda.dll + math_cuda.synxdecl + data_cleaner.exe + data_cleaner.synxdecl 能打包出 .synxm
- 容器五段可解析，長度/偏移/哈希正確
- 缺 declare_permission 报 E9005
- 权限声明非法/类型不匹配报 E3001
- 未白名单函数报 E2003
- 缺 .synxdecl 报 E2002
- 文件名的中文报 E1003
- 篡改资源或尾部哈希报 E5001
- 资源索引表 decl 与元数据 dependencies[].decl 不一致时，以索引表为准，不报错；元段子段的字段只作记录，不参与运行时判定

## 8.1 aipkg 官方扩展源接入（v0.3 新增）

### 8.1.1 官方仓库

- 仓库地址：`https://github.com/qpqp1010-jxy/cangku.git`
- 分支：`main`
- 仓库本体只放 JSON 索引/README，**不放二进制安装包**
- 真正的扩展包/发行物 **只放在 GitHub Releases**
- 默认只使用这个官方仓库，不接第三方源

### 8.1.2 仓库结构

```text
cangku/
  index.json              # 主索引
  indexes/<库名>.json     # 单库索引
  README.md
```

## 8.1 aipkg 官方扩展源接入（v0.3 新增）

### 8.1.1 官方仓库

- 仓库地址：`https://github.com/qpqp1010-jxy/cangku.git`
- 分支：`main`
- 仓库本体只放 JSON 索引/README，**不放二进制安装包**
- 真正的扩展包/发行物 **只放在 GitHub Releases**

### 8.1.2 仓库结构

```text
cangku/
  index.json              # 主索引
  indexes/<库名>.json     # 单库索引
  README.md
```

- 主索引 `index.json` 结构：
```json
{
  "id": "库ID/名称",
  "latest": "1.2.0",
  "versions": [
    {
      "version": "1.2.0",
      "release_tag": "v1.2.0",
      "asset": "xxx.epkg",
      "url": "https://github.com/qpqp1010-jxy/cangku/releases/download/v1.2.0/xxx.epkg",
      "md5": "...",
      "sha256": "...",
      "signature": "...",
      "permissions": [...],
      "revoked": false
    }
  ]
}
```

- 单库索引 `indexes/<库名>.json` 结构与主索引一致
- 若实际结构不同，以仓库真实结构为准，但必须写进 `BASIC_SPEC.md`

### 8.1.3 安装流程

1. **拉取仓库**（每次 install 前）：
   - 本地缓存目录不存在 → `git clone`
   - 已存在 → `git fetch` + 更新到 `origin/main`
   - 不使用 raw 直链作为默认安装源
   - 本地缓存目录可配置，默认 `synx_vault/aipkg/cangku` 或用户缓存目录
2. **读取索引**：读取本地仓库里的 `index.json` 和对应单库 JSON
3. **取出版本信息**：版本、Release 资产 URL、md5/sha256、签名、能力声明、吊销状态
4. **下载 Release 资产**：从 `url` 下载
5. **安装前校验**：
   - md5/sha256
   - 签名（如已实现）
   - manifest/decl
   - 吊销状态
   - 能力声明
6. **校验通过才安装**；失败返回明确错误码，不静默降级到其他源
7. **默认只使用这个官方仓库**，不接第三方源

### 8.1.4 错误码

- E7001：仓库拉取失败（git clone/fetch 错误）
- E7002：索引解析失败（JSON 不合法）
- E7003：版本不存在（索引中无此版本）
- E7004：下载失败（Release 资产不可达）
- E7005：哈希校验失败（md5/sha256 不匹配）
- E7006：签名验证失败
- E7007：吊销状态（revoked == true）
- E7008：能力声明不匹配

### 8.1.5 实现状态

- aipkg 当前阶段：**阶段2/骨架**
- 已实现：`info`/`list`/`verify` 最小闭环
- 未完成：`install`/`update`/`uninstall`/`search`/`versions`
- 标记方式：在 `ACCEPTANCE_REPORT.md` 明确标为"阶段2/骨架"，不得写成已完成

### 8.1.6 约束

- 纯 Rust 标准库，不引入外部 crate
- 不使用 git 子模块或外部工具依赖
- 所有网络操作使用标准库 HTTP（或占位）
- 本地缓存目录默认 `synx_vault/aipkg/cangku`
