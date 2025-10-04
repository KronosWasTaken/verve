use super::InfoLine;
use crate::config::Config;
use std::process::Command;
use tokio::time::{timeout, Duration};
use tokio::task;

pub fn info_ps_pkgs() -> Vec<InfoLine> {
    let output = std::process::Command::new("powershell")
        .args(&["-Command", "Get-Package -ProviderName PowerShellGet | Measure-Object | Select-Object -ExpandProperty Count"])
        .output();
    
    let count = match output {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).trim().parse::<usize>().unwrap_or(0)
        }
        _ => 0,
    };
    
    let content = if count == 0 {
        "(none)".to_string()
    } else if count == 1 {
        "1 Package".to_string()
    } else {
        format!("{} Packages", count)
    };
    
    vec![InfoLine {
        title: "PS Packages".to_string(),
        content,
    }]
}

pub async fn info_pkgs(config: &Config) -> Vec<InfoLine> {
    let showpkgs = if config.showpkgs.is_empty() {
        vec!["winget".to_string(), "scoop".to_string(), "choco".to_string()]
    } else {
        config.showpkgs.clone()
    };
    
    let mut packages = Vec::new();
    let mut tasks = Vec::new();
    
    for pkg_mgr in &showpkgs {
        match pkg_mgr.as_str() {
            "scoop" => {
                let task = task::spawn_blocking(|| count_scoop_packages());
                tasks.push(("scoop", task));
            }
            "choco" => {
                let task = task::spawn_blocking(|| count_choco_packages());
                tasks.push(("choco", task));
            }
            "winget" => {
                let task = task::spawn_blocking(|| count_winget_packages());
                tasks.push(("winget", task));
            }
            _ => {}
        }
    }
    
    for (pkg_mgr, task) in tasks {
        if let Ok(Ok(Some(count))) = timeout(Duration::from_secs(5), task).await {
            packages.push(format!("{} ({})", count, pkg_mgr));
        }
    }
    
    let content = if packages.is_empty() {
        "0 packages".to_string()
    } else {
        let mut output = String::with_capacity(packages.len() * 7);
        for (i, pkg) in packages.iter().enumerate() {
            if i > 0 {
                output.push_str(", ");
            }
            output.push_str(pkg);
        }
        output
    };
    
    vec![InfoLine {
        title: "Packages".to_string(),
        content,
    }]
}

fn count_scoop_packages() -> Option<usize> {
    let output = Command::new("scoop")
        .arg("list")
        .output()
        .ok()?;
    
    if !output.status.success() {
        return None;
    }
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    let count = stdout.lines()
        .filter(|line| !line.trim().is_empty() && !line.contains("Installed apps"))
        .count();
    
    Some(count.saturating_sub(1)) // Subtract header line
}

fn count_choco_packages() -> Option<usize> {
    let output = Command::new("choco")
        .arg("list")
        .output()
        .ok()?;
    
    if !output.status.success() {
        return None;
    }
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    for line in stdout.lines().rev() {
        if line.contains("packages installed") {
            if let Some(num_str) = line.split_whitespace().next() {
                if let Ok(count) = num_str.parse::<usize>() {
                    return Some(count);
                }
            }
        }
    }
    
    None
}

fn count_winget_packages() -> Option<usize> {
    let output = Command::new("winget")
        .arg("list")
        .output()
        .ok()?;
    
    if !output.status.success() {
        return None;
    }
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    let count = stdout.lines()
        .filter(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && 
            !trimmed.chars().all(|c| c == '-' || c == '|' || c == ' ')
        })
        .count()
        .saturating_sub(1);
    
    Some(count)
}
