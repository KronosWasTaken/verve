use crate::cli::Args;
use crate::error::{Result, VerveError};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Config {
    pub noimage: bool,
    pub logo: Option<String>,
    pub stripansi: bool,
    pub all: bool,
    pub showdisks: Vec<String>,
    pub showpkgs: Vec<String>,
    pub info_items: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            noimage: false,
            logo: None,
            stripansi: false,
            all: false,
            showdisks: vec![std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string())],
            showpkgs: vec!["scoop".to_string(), "choco".to_string(), "winget".to_string()],
            info_items: vec![
                "title".to_string(),
                "dashes".to_string(),
                "os".to_string(),
                "computer".to_string(),
                "kernel".to_string(),
                "uptime".to_string(),
                "resolution".to_string(),
                "terminal".to_string(),
                "theme".to_string(),
                "cpu".to_string(),
                "gpu".to_string(),
                "memory".to_string(),
                "disk".to_string(),
                "pwsh".to_string(),
                "battery".to_string(),
                "locale".to_string(),
                "local_ip".to_string(),
                "blank".to_string(),
                "colorbar".to_string(),
            ],
        }
    }
}

impl Config {
    pub fn load(path: Option<&str>) -> Result<Self> {
        if let Some(config_path) = path {
            if Path::new(config_path).exists() {
                Self::load_from_file(config_path)
            } else {
                Err(VerveError::Config(format!("Config file not found: {}", config_path)))
            }
        } else {
            let default_path = Self::default_config_path()?;
            if default_path.exists() {
                Self::load_from_file(default_path.to_str().unwrap())
            } else {
                Ok(Self::default())
            }
        }
    }

    fn load_from_file(_path: &str) -> Result<Self> {
        Ok(Self::default())
    }

    pub fn merge_with_args(&self, args: &Args) -> Self {
        let mut config = self.clone();

        if args.noimage {
            config.noimage = true;
        }
        if args.logo.is_some() {
            config.logo = args.logo.clone();
        }
        if args.stripansi {
            config.stripansi = true;
        }
        if args.all {
            config.all = true;
        }

        if !args.showdisks.is_empty() {
            config.showdisks = args.showdisks.clone();
        }
        if !args.showpkgs.is_empty() {
            config.showpkgs = args.showpkgs.clone();
        }

        config
    }

    fn default_config_path() -> Result<PathBuf> {
        let home = std::env::var("USERPROFILE")
            .map_err(|_| VerveError::Config("USERPROFILE not set".to_string()))?;
        Ok(Path::new(&home).join(".config").join("verve").join("config.toml"))
    }

    pub fn generate_default() -> Result<()> {
        let config_path = Self::default_config_path()?;
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let config_content = r#"# verve configuration file
# noimage = false
# logo = "Windows 11"
# stripansi = false
# all = false
# showdisks = ["C:"]
# showpkgs = ["scoop", "choco", "winget"]
# info_items = ["title", "dashes", "os", "computer", "kernel", "uptime", "resolution", "terminal", "theme", "cpu", "gpu", "memory", "disk", "pwsh", "battery", "locale", "local_ip", "blank", "colorbar"]
"#;

        fs::write(&config_path, config_content)?;
        Ok(())
    }
}
