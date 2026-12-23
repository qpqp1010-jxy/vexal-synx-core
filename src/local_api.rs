/// SYNX 本地 API 基础约束
///
/// 第一版仅占位
pub struct LocalApiConfig {
    pub host: String,
    pub port: u16,
}

impl LocalApiConfig {
    pub fn default_config() -> Self {
        Self {
            host: String::from("127.0.0.1"),
            port: 3000,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_local_api_config() {
        let config = LocalApiConfig::default_config();
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 3000);
    }
}
