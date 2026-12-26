// aipkg 骨架：包管理（当前阶段：info/list/verify 最小闭环）
// 后续阶段：install/update/uninstall/search/versions
// 使用纯 Rust 标准库，不引入外部 crate

use std::fs;
use std::path::Path;

// 扩展包元数据
#[derive(Debug, Clone)]
pub struct Package {
    pub id: String,
    pub name: String,
    pub version: String,
    pub latest: String,
    pub url: String,
    pub md5: String,
    pub sha256: String,
    pub signature: String,
    pub permissions: Vec<String>,
    pub revoked: bool,
}

// 库索引
#[derive(Debug, Clone)]
pub struct Index {
    pub id: String,
    pub latest: String,
    pub versions: Vec<Package>,
}

// 默认仓库地址
const DEFAULT_REPO_URL: &str = "https://github.com/qpqp1010-jxy/cangku.git";
const DEFAULT_CACHE_DIR: &str = "synx_vault/aipkg/cangku";
const DEFAULT_INDEX_FILE: &str = "index.json";

// E7001: 仓库拉取失败
pub fn err_7001(msg: String) -> (String, String) {
    ("E7001".to_string(), msg)
}

// E7002: 索引解析失败
pub fn err_7002(msg: String) -> (String, String) {
    ("E7002".to_string(), msg)
}

// E7003: 版本不存在
pub fn err_7003(msg: String) -> (String, String) {
    ("E7003".to_string(), msg)
}

// E7004: 下载失败
pub fn err_7004(msg: String) -> (String, String) {
    ("E7004".to_string(), msg)
}

// E7005: 哈希校验失败
pub fn err_7005(msg: String) -> (String, String) {
    ("E7005".to_string(), msg)
}

// E7006: 签名验证失败
pub fn err_7006(msg: String) -> (String, String) {
    ("E7006".to_string(), msg)
}

// E7007: 吊销状态
pub fn err_7007(msg: String) -> (String, String) {
    ("E7007".to_string(), msg)
}

// E7008: 能力声明不匹配
pub fn err_7008(msg: String) -> (String, String) {
    ("E7008".to_string(), msg)
}

// 本地缓存目录
pub fn cache_dir() -> String {
    let mut dir = std::env::current_dir().unwrap_or_default();
    dir.push(DEFAULT_CACHE_DIR);
    dir.to_string_lossy().to_string()
}

// 获取缓存索引路径
pub fn index_path(dir: &str) -> String {
    let mut path = dir.to_string();
    path.push(std::path::MAIN_SEPARATOR);
    path.push_str(DEFAULT_INDEX_FILE);
    path
}

// 从本地缓存读取索引
pub fn read_index(dir: &str) -> Result<Index, (String, String)> {
    let path = index_path(dir);
    let content = match fs::read_to_string(&path) {
        Ok(c) => c,
        Err(e) => return Err(("E7002".to_string(), format!("index file read failed: {}", e))),
    };
    // 简化的 JSON 解析（标准库）
    let id = json_get_str(&content, "id").unwrap_or_default();
    let latest = json_get_str(&content, "latest").unwrap_or_default();
    // 简化：不实际解析 versions
    Ok(Index {
        id,
        latest,
        versions: Vec::new(),
    })
}

// 从 JSON 字符串中提取字符串字段的值
fn json_get_str(text: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{}\":", key);
    let idx = text.find(pattern.as_str())?;
    let rest = &text[idx + pattern.len()..];
    let rest = rest.trim();
    if rest.starts_with('"') {
        if let Some(end) = rest[1..].find('"') {
            return Some(rest[1..end + 1].to_string());
        }
    }
    None
}

// 检查扩展包是否有效
pub fn verify_package(pkg: &Package) -> Result<(), (String, String)> {
    // 检查吊销状态
    if pkg.revoked {
        return Err(("E7007".to_string(), format!("package {} has been revoked", pkg.id)));
    }
    // 检查能力声明
    if pkg.permissions.is_empty() {
        return Err(("E7008".to_string(), format!("package {} has no permission declaration", pkg.id)));
    }
    // 检查哈希
    if pkg.md5.is_empty() || pkg.sha256.is_empty() {
        return Err(("E7005".to_string(), format!("package {} hash not found", pkg.id)));
    }
    Ok(())
}

// 列出缓存中的扩展包
pub fn list_packages(dir: &str) -> Result<Vec<Package>, (String, String)> {
    // 阶段2：从索引读取
    let index = read_index(dir)?;
    // 简化：返回空列表
    let _ = index;
    Ok(Vec::new())
}

// 获取扩展包信息
pub fn info_package(id: &str, dir: &str) -> Result<Package, (String, String)> {
    let index = read_index(dir)?;
    // 简化：不实际匹配
    let _ = (id, index);
    return Err(("E7003".to_string(), format!("package {} not found", id)));
}

// 更新仓库（git fetch）
pub fn update_repo(_dir: &str) -> Result<(), (String, String)> {
    // 阶段2：实现 git clone/fetch
    Ok(())
}

// 下载扩展包
pub fn download_package(_pkg: &Package, _out_dir: &str) -> Result<String, (String, String)> {
    // 阶段2：实现 HTTP 下载
    Err(("E7004".to_string(), "download not implemented".to_string()))
}

// 安装扩展包
pub fn install_package(_pkg: &Package, _dir: &str) -> Result<(), (String, String)> {
    // 阶段2：实现安装逻辑
    Err(("E7004".to_string(), "install not implemented".to_string()))
}

// 卸载扩展包
pub fn uninstall_package(_id: &str, _dir: &str) -> Result<(), (String, String)> {
    // 阶段2：实现卸载逻辑
    Err(("E7004".to_string(), "uninstall not implemented".to_string()))
}

// 搜索扩展包
pub fn search_packages(_query: &str, _dir: &str) -> Result<Vec<Package>, (String, String)> {
    // 阶段2：实现搜索逻辑
    Err(("E7004".to_string(), "search not implemented".to_string()))
}

// 版本列表
pub fn version_list(_id: &str, _dir: &str) -> Result<Vec<Package>, (String, String)> {
    // 阶段2：实现版本列表
    Err(("E7004".to_string(), "versions not implemented".to_string()))
}

// 检查路径是否存在
fn path_exists(p: &str) -> bool {
    Path::new(p).exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_dir() {
        let dir = cache_dir();
        assert!(!dir.is_empty());
    }

    #[test]
    fn test_index_path() {
        let path = index_path("tests/tmp");
        assert!(path.ends_with("index.json"));
    }

    #[test]
    fn test_verify_package_ok() {
        let pkg = Package {
            id: "test".to_string(),
            name: "test".to_string(),
            version: "1.0.0".to_string(),
            latest: "1.0.0".to_string(),
            url: "https://example.com/test.epkg".to_string(),
            md5: "0000".to_string(),
            sha256: "0000".to_string(),
            signature: "sig".to_string(),
            permissions: vec!["external_exec".to_string()],
            revoked: false,
        };
        assert!(verify_package(&pkg).is_ok());
    }

    #[test]
    fn test_verify_package_revoked() {
        let mut pkg = Package {
            id: "test".to_string(),
            name: "test".to_string(),
            version: "1.0.0".to_string(),
            latest: "1.0.0".to_string(),
            url: "https://example.com/test.epkg".to_string(),
            md5: "0000".to_string(),
            sha256: "0000".to_string(),
            signature: "sig".to_string(),
            permissions: vec!["external_exec".to_string()],
            revoked: true,
        };
        pkg.revoked = true;
        assert!(verify_package(&pkg).is_err());
    }
}
