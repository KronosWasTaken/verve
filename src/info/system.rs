use super::InfoLine;
use crate::config::Config;
use sysinfo::{System, Disks};
use winreg::RegKey;
use winreg::enums::*;
use std::sync::{OnceLock, Mutex};
use std::collections::HashMap;

const PERCENTAGE_LOOKUP: &[&str] = &["0%", "10%", "20%", "30%", "40%", "50%", "60%", "70%", "80%", "90%", "100%"];

#[derive(Debug, Clone)]
struct SystemData {
    username: String,
    computername: String,
    kernel_version: String,
    os_caption: String,
    os_architecture: String,
    total_memory: u64,
    free_memory: u64,
    last_boot_time: String,
    cpu_name: String,
    gpu_name: String,
}

static SYSTEM_DATA: OnceLock<SystemData> = OnceLock::new();
static REGISTRY_CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();




fn format_memory(total: u64, used: u64) -> String {
    let total_mb = total / (1024 * 1024);
    let used_mb = used / (1024 * 1024);
    let mut output = String::with_capacity(32);
    output.push_str(&used_mb.to_string());
    output.push_str(" MiB / ");
    output.push_str(&total_mb.to_string());
    output.push_str(" MiB");
    output
}

fn format_disk_space(used: u64, total: u64) -> String {
    let total_gb = total / (1024 * 1024 * 1024);
    let used_gb = used / (1024 * 1024 * 1024);
    let mut output = String::with_capacity(32);
    output.push_str(&used_gb.to_string());
    output.push_str(" GiB / ");
    output.push_str(&total_gb.to_string());
    output.push_str(" GiB");
    output
}

fn get_percentage_lookup(percentage: u32) -> &'static str {
    let index = (percentage / 10).min(10) as usize;
    PERCENTAGE_LOOKUP[index]
}

fn fast_string_concat(parts: &[&str]) -> String {
    let total_len: usize = parts.iter().map(|s| s.len()).sum();
    let mut result = String::with_capacity(total_len);
    for part in parts {
        result.push_str(part);
    }
    result
}



fn get_system_data() -> &'static SystemData {
    SYSTEM_DATA.get_or_init(|| {
        let mut system = System::new_all();
        system.refresh_all();
        
        let username = std::env::var("USERNAME").unwrap_or_else(|_| "User".to_string());
        let computername = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Computer".to_string());
        let os_architecture = std::env::consts::ARCH.to_string();
        let total_memory = system.total_memory();
        let free_memory = system.available_memory();
        
        let (kernel_version, gpu_name, _) = get_system_info_combined();
        
        let os_caption = get_windows_version();
        let last_boot_time = get_boot_time();
        let cpu_name = get_cpu_name_from_system(&system);
        
        SystemData {
            username,
            computername,
            kernel_version,
            os_caption,
            os_architecture,
            total_memory,
            free_memory,
            last_boot_time,
            cpu_name,
            gpu_name,
        }
    })
}

fn get_boot_time() -> String {
    let uptime_secs = System::uptime();
    let days = uptime_secs / 86400;
    let hours = (uptime_secs % 86400) / 3600;
    let minutes = (uptime_secs % 3600) / 60;
    
    if days > 0 {
        format!("{}d {}h {}m", days, hours, minutes)
    } else if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else {
        format!("{}m", minutes)
    }
}

pub fn info_title() -> Vec<InfoLine> {
    let data = get_system_data();
    
    vec![InfoLine {
        title: String::new(),
        content: fast_string_concat(&[&data.username, "@", &data.computername]),
    }]
}

pub fn info_dashes() -> Vec<InfoLine> {
    let data = get_system_data();
    let length = data.username.len() + data.computername.len() + 1;
    
    vec![InfoLine {
        title: String::new(),
        content: "-".repeat(length),
    }]
}

pub fn info_os() -> Vec<InfoLine> {
    let data = get_system_data();
    vec![InfoLine {
        title: "OS".to_string(),
        content: fast_string_concat(&[&data.os_caption, " [", &data.os_architecture, "]"]),
    }]
}


pub fn info_computer() -> Vec<InfoLine> {
    let queries = [
        ("SYSTEM\\CurrentControlSet\\Control\\SystemInformation", "SystemManufacturer"),
        ("SYSTEM\\CurrentControlSet\\Control\\SystemInformation", "SystemProductName"),
    ];
    
    let results = get_multiple_registry_values(&queries);
    let manufacturer = results.get("SystemManufacturer").map(|s| s.as_str()).unwrap_or("Unknown");
    let model = results.get("SystemProductName").map(|s| s.as_str()).unwrap_or("Unknown");
    
    vec![InfoLine {
        title: "Computer".to_string(),
        content: fast_string_concat(&[manufacturer, " ", model]),
    }]
}

pub fn info_kernel() -> Vec<InfoLine> {
    let data = get_system_data();
    vec![InfoLine {
        title: "Kernel".to_string(),
        content: data.kernel_version.clone(),
    }]
}

pub fn info_uptime() -> Vec<InfoLine> {
    let data = get_system_data();
    vec![InfoLine {
        title: "Uptime".to_string(),
        content: data.last_boot_time.clone(),
    }]
}

pub fn info_resolution() -> Vec<InfoLine> {
    let (_, _, resolution) = get_system_info_combined();
    
    vec![InfoLine {
        title: "Resolution".to_string(),
        content: resolution,
    }]
}

pub fn info_terminal() -> Vec<InfoLine> {
    let terminal = std::env::var("TERM_PROGRAM")
        .or_else(|_| std::env::var("TERMINAL_EMULATOR"))
        .unwrap_or_else(|_| {
            if std::env::var("WT_SESSION").is_ok() {
                "Windows Terminal".to_string()
            } else if std::env::var("ConEmuPID").is_ok() {
                "ConEmu".to_string()
            } else {
                "Unknown".to_string()
            }
        });
    
    vec![InfoLine {
        title: "Terminal".to_string(),
        content: terminal,
    }]
}

pub fn info_theme() -> Vec<InfoLine> {
    let theme_info = get_windows_theme();
    
    vec![InfoLine {
        title: "Theme".to_string(),
        content: theme_info,
    }]
}

pub fn info_cpu() -> Vec<InfoLine> {
    let data = get_system_data();
    
    vec![InfoLine {
        title: "CPU".to_string(),
        content: data.cpu_name.clone(),
    }]
}

pub fn info_gpu() -> Vec<InfoLine> {
    let data = get_system_data();
    
    vec![InfoLine {
        title: "GPU".to_string(),
        content: data.gpu_name.clone(),
    }]
}

pub fn info_cpu_usage(_config: &Config) -> Vec<InfoLine> {
    let mut sys = System::new_all();
    sys.refresh_cpu_all();
    
    std::thread::sleep(std::time::Duration::from_millis(100));
    sys.refresh_cpu_all();
    
    let usage = sys.global_cpu_usage() as u32;
    let _percentage_str = get_percentage_lookup(usage);
    let content = format!("{}%", usage);
    
    vec![InfoLine {
        title: "CPU Usage".to_string(),
        content,
    }]
}

pub fn info_memory(_config: &Config) -> Vec<InfoLine> {
    let data = get_system_data();
    
    let total = data.total_memory / (1024 * 1024);
    let used = (data.total_memory - data.free_memory) / (1024 * 1024);
    let _percent = ((used as f64 / total as f64) * 100.0) as u32;
    
    let content = format_memory(data.total_memory, data.total_memory - data.free_memory);
    
    vec![InfoLine {
        title: "Memory".to_string(),
        content,
    }]
}

pub fn info_disk(config: &Config) -> Vec<InfoLine> {
    let disks = Disks::new_with_refreshed_list();
    let mut result = Vec::with_capacity(config.showdisks.len());
    
    for disk in &disks {
        let mount_point = disk.mount_point().to_string_lossy();
        
        let should_show = config.showdisks.iter().any(|d| {
            d == "*" || mount_point.starts_with(d)
        });
        
        if !should_show {
            continue;
        }
        
        let total_gb = disk.total_space() / (1024 * 1024 * 1024);
        let available_gb = disk.available_space() / (1024 * 1024 * 1024);
        let used_gb = total_gb - available_gb;
        let _percent = if total_gb > 0 {
            ((used_gb as f64 / total_gb as f64) * 100.0) as u32
        } else {
            0
        };
        
        let content = format_disk_space(used_gb * (1024 * 1024 * 1024), total_gb * (1024 * 1024 * 1024));
        
        result.push(InfoLine {
            title: format!("Disk ({})", mount_point.trim_end_matches('\\')),
            content,
        });
    }
    
    if result.is_empty() {
        result.push(InfoLine {
            title: "Disk".to_string(),
            content: "No disks found".to_string(),
        });
    }
    
    result
}

pub fn info_pwsh() -> Vec<InfoLine> {
    let mut version = "Unknown".to_string();
    
    if let Ok(output) = std::process::Command::new("pwsh")
        .arg("--version")
        .output()
    {
        if let Ok(stdout) = String::from_utf8(output.stdout) {
            let clean_version = stdout.trim().replace("PowerShell ", "");
            if !clean_version.is_empty() {
                version = format!("PowerShell {}", clean_version);
            }
        }
    }
    
    if version == "Unknown" {
        if let Ok(output) = std::process::Command::new("powershell")
            .args(&["-Command", "$PSVersionTable.PSVersion.ToString()"])
            .output()
        {
            if let Ok(stdout) = String::from_utf8(output.stdout) {
                let clean_version = stdout.trim().replace("PowerShell ", "");
                if !clean_version.is_empty() {
                    version = format!("PowerShell {}", clean_version);
                }
            }
        }
    }
    
    vec![InfoLine {
        title: "Shell".to_string(),
        content: version,
    }]
}

pub fn info_battery(_config: &Config) -> Vec<InfoLine> {
    let battery_info = get_battery_info();
    
    let percent = if let Some(pct_str) = battery_info.split('%').next() {
        pct_str.parse::<u32>().unwrap_or(0)
    } else {
        0
    };
    
    let _lookup_result = get_percentage_lookup(percent);
    let content = battery_info;
    
    vec![InfoLine {
        title: "Battery".to_string(),
        content,
    }]
}

pub fn info_locale() -> Vec<InfoLine> {
    let locale = get_system_locale();
    
    vec![InfoLine {
        title: "Locale".to_string(),
        content: locale,
    }]
}

fn get_system_locale() -> String {
    let locale = get_registry_value(
        "Control Panel\\International",
        "LocaleName"
    ).unwrap_or_else(|_| "en-US".to_string());
    
    let parts: Vec<&str> = locale.split('-').collect();
    if parts.len() >= 2 {
        format!("{}_{}", parts[0], parts[1].to_uppercase())
    } else {
        locale
    }
}

pub fn info_colorbar() -> Vec<InfoLine> {
    use colored::Colorize;
    
    let bar = format!(
        "{}{}{}{}{}{}{}{}",
        "███".black(),
        "███".red(),
        "███".green(),
        "███".yellow(),
        "███".blue(),
        "███".magenta(),
        "███".cyan(),
        "███".white(),
    );
    
    vec![InfoLine {
        title: String::new(),
        content: bar,
    }]
}




fn get_system_info_combined() -> (String, String, String) {
    let script = r#"
        $kernel = [System.Environment]::OSVersion.Version.ToString()
        
        $allGpus = Get-WmiObject -Class Win32_VideoController | Sort-Object -Property AdapterRAM -Descending
        $gpuList = @()
        foreach ($gpu in $allGpus) {
            if ($gpu.Name -notlike "*Microsoft*" -and $gpu.Name -notlike "*Basic*") {
                $gpuList += $gpu.Name
            }
        }
        $gpu = $gpuList -join ", "
        
        $res = Get-WmiObject -Class Win32_VideoController | Select-Object -First 1 | Select-Object CurrentHorizontalResolution, CurrentVerticalResolution
        $resolution = "$($res.CurrentHorizontalResolution)x$($res.CurrentVerticalResolution)"
        Write-Output "KERNEL:$kernel"
        Write-Output "GPU:$gpu"
        Write-Output "RESOLUTION:$resolution"
    "#;
    
    let output = std::process::Command::new("powershell")
        .args(&["-Command", script])
        .output();
    
    match output {
        Ok(result) if result.status.success() => {
            let stdout = String::from_utf8_lossy(&result.stdout);
            let mut kernel = "Unknown".to_string();
            let mut gpu = "Unknown".to_string();
            let mut resolution = "Unknown".to_string();
            
            for line in stdout.lines() {
                if line.starts_with("KERNEL:") {
                    kernel = line.strip_prefix("KERNEL:").unwrap_or("Unknown").to_string();
                } else if line.starts_with("GPU:") {
                    gpu = line.strip_prefix("GPU:").unwrap_or("Unknown").to_string();
                } else if line.starts_with("RESOLUTION:") {
                    resolution = line.strip_prefix("RESOLUTION:").unwrap_or("Unknown").to_string();
                }
            }
            
            (kernel, gpu, resolution)
        }
        _ => ("Unknown".to_string(), "Unknown".to_string(), "Unknown".to_string()),
    }
}


fn get_registry_value(path: &str, key: &str) -> Result<String, Box<dyn std::error::Error>> {
    let cache_key = format!("{}:{}", path, key);
    
    {
        let cache = get_registry_cache().lock().unwrap();
        if let Some(cached) = cache.get(&cache_key) {
            return Ok(cached.clone());
        }
    }
    
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let subkey = hklm.open_subkey(path)?;
    let value: String = subkey.get_value(key)?;
    
    {
        let mut cache = get_registry_cache().lock().unwrap();
        cache.insert(cache_key, value.clone());
    }
    
    Ok(value)
}

fn get_registry_cache() -> &'static Mutex<HashMap<String, String>> {
    REGISTRY_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn get_multiple_registry_values(queries: &[(&str, &str)]) -> HashMap<String, String> {
    let mut results = HashMap::new();
    
    for (path, key) in queries {
        let cache_key = format!("{}:{}", path, key);
        
        {
            let cache = get_registry_cache().lock().unwrap();
            if let Some(cached) = cache.get(&cache_key) {
                results.insert(key.to_string(), cached.clone());
                continue;
            }
        }
        
        if let Ok(value) = get_registry_value(path, key) {
            results.insert(key.to_string(), value.clone());
            
            {
                let mut cache = get_registry_cache().lock().unwrap();
                cache.insert(cache_key, value);
            }
        }
    }
    
    results
}


fn get_cpu_name_from_system(system: &System) -> String {
    if let Some(cpu) = system.cpus().first() {
        cpu.brand().to_string()
    } else {
        "Unknown CPU".to_string()
    }
}

fn get_windows_version() -> String {
    let build_number = get_registry_value(
        "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
        "CurrentBuild"
    ).unwrap_or_else(|_| "0".to_string());
    
    let product_name = get_registry_value(
        "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
        "ProductName"
    ).unwrap_or_else(|_| "Windows".to_string());
    
    if let Ok(build) = build_number.parse::<u32>() {
        if build >= 22000 {
            if product_name.contains("Pro") {
                "Windows 11 Pro".to_string()
            } else if product_name.contains("Home") {
                "Windows 11 Home".to_string()
            } else {
                "Windows 11".to_string()
            }
        } else if build >= 19041 {
            product_name
        } else {
            product_name
        }
    } else {
        product_name
    }
}



fn get_registry_value_dword_hkcu(path: &str, key: &str) -> Result<u32, Box<dyn std::error::Error>> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let subkey = hkcu.open_subkey(path)?;
    let value: u32 = subkey.get_value(key)?;
    Ok(value)
}

fn get_registry_value_hkcu(path: &str, key: &str) -> Result<String, Box<dyn std::error::Error>> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let subkey = hkcu.open_subkey(path)?;
    let value: String = subkey.get_value(key)?;
    Ok(value)
}


fn get_windows_theme() -> String {
    let system_theme = get_registry_value_dword_hkcu(
        "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
        "SystemUsesLightTheme"
    ).map(|val| if val == 1 { "Light" } else { "Dark" })
        .unwrap_or("Unknown");

    let app_theme = get_registry_value_dword_hkcu(
        "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
        "AppsUseLightTheme"
    ).map(|val| if val == 1 { "Light" } else { "Dark" })
        .unwrap_or("Unknown");

    let theme_name = get_registry_value_hkcu(
        "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Themes",
        "CurrentTheme"
    ).unwrap_or_else(|_| "Unknown".to_string())
        .split('\\').last().unwrap_or("Unknown")
        .replace(".theme", "");

    format!("{} (System: {}, Apps: {})", theme_name, system_theme, app_theme)
}

fn get_battery_info() -> String {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    
    unsafe {
        let mut power_status = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut power_status).is_ok() {
            if power_status.BatteryFlag == 128 {
                "(none)".to_string()
            } else {
                let percent = power_status.BatteryLifePercent;
                if percent == 255 {
                    "Unknown".to_string()
                } else {
                    format!("{}%", percent)
                }
            }
        } else {
            "(none)".to_string()
        }
    }
}


