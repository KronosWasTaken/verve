mod system;
mod network;
mod packages;

use crate::config::Config;
use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::task;

#[derive(Debug, Clone)]
pub struct InfoLine {
    pub title: String,
    pub content: String,
}

pub type SystemInfo = HashMap<String, Vec<InfoLine>>;

pub async fn gather_system_info(config: &Config) -> Result<SystemInfo> {
    let items = if config.all {
        vec![
            "title", "dashes", "os", "computer", "kernel",
            "uptime", "resolution", "terminal", "theme", "cpu", "gpu",
            "cpu_usage", "memory", "disk", "pwsh", "ps_pkgs", "pkgs",
            "battery", "locale", "local_ip", "public_ip", "weather",
            "blank", "colorbar",
        ]
    } else {
        config.info_items.iter().map(|s| s.as_str()).collect()
    };

    gather_system_info_optimized(&items, config).await
}

async fn gather_system_info_optimized(items: &[&str], config: &Config) -> Result<SystemInfo> {
    let mut info = HashMap::with_capacity(items.len() * 2);
    let config = Arc::new(config.clone());
    
    let mut all_tasks = Vec::new();
    
    for &item in items {
        let config_clone = Arc::clone(&config);
        let task = match item {
            "title" => task::spawn_blocking(move || system::info_title()),
            "dashes" => task::spawn_blocking(move || system::info_dashes()),
            "os" => task::spawn_blocking(move || system::info_os()),
            "computer" => task::spawn_blocking(move || system::info_computer()),
            "kernel" => task::spawn_blocking(move || system::info_kernel()),
            "uptime" => task::spawn_blocking(move || system::info_uptime()),
            "resolution" => task::spawn_blocking(move || system::info_resolution()),
            "terminal" => task::spawn_blocking(move || system::info_terminal()),
            "theme" => task::spawn_blocking(move || system::info_theme()),
            "cpu" => task::spawn_blocking(move || system::info_cpu()),
            "gpu" => task::spawn_blocking(move || system::info_gpu()),
            "cpu_usage" => {
                let config = Arc::clone(&config_clone);
                task::spawn_blocking(move || system::info_cpu_usage(&config))
            },
            "memory" => {
                let config = Arc::clone(&config_clone);
                task::spawn_blocking(move || system::info_memory(&config))
            },
            "disk" => {
                let config = Arc::clone(&config_clone);
                task::spawn_blocking(move || system::info_disk(&config))
            },
            "pwsh" => task::spawn_blocking(move || system::info_pwsh()),
            "ps_pkgs" => task::spawn_blocking(move || packages::info_ps_pkgs()),
            "pkgs" => {
                let config = Arc::clone(&config_clone);
                task::spawn(async move { packages::info_pkgs(&config).await })
            },
            "battery" => {
                let config = Arc::clone(&config_clone);
                task::spawn_blocking(move || system::info_battery(&config))
            },
            "locale" => task::spawn_blocking(move || system::info_locale()),
            "local_ip" => task::spawn_blocking(move || network::info_local_ip()),
            "public_ip" => task::spawn(async move { network::info_public_ip().await }),
            "weather" => task::spawn(async move { network::info_weather().await }),
            "blank" => task::spawn_blocking(move || vec![InfoLine {
                title: String::new(),
                content: String::new(),
            }]),
            "colorbar" => task::spawn_blocking(move || system::info_colorbar()),
            _ => {
                let item_str = item.to_string();
                task::spawn_blocking(move || vec![InfoLine {
                    title: "Error".to_string(),
                    content: format!("Unknown info item: {}", item_str),
                }])
            },
        };
        
        all_tasks.push((item, task));
    }
    
    for (item, task) in all_tasks {
        if let Ok(lines) = task.await {
            info.insert(item.to_string(), lines);
        }
    }
    
    Ok(info)
}

