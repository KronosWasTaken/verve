use super::InfoLine;

pub fn info_local_ip() -> Vec<InfoLine> {
    let ip = get_local_ip().unwrap_or_else(|| "N/A".to_string());
    
    vec![InfoLine {
        title: "Local IP".to_string(),
        content: ip,
    }]
}

pub async fn info_public_ip() -> Vec<InfoLine> {
    let ip = get_public_ip().await.unwrap_or_else(|| "N/A".to_string());
    vec![InfoLine {
        title: "Public IP".to_string(),
        content: ip,
    }]
}

pub async fn info_weather() -> Vec<InfoLine> {
    let weather = get_weather().await.unwrap_or_else(|| "N/A".to_string());
    vec![InfoLine {
        title: "Weather".to_string(),
        content: weather,
    }]
}

async fn get_weather() -> Option<String> {
    let location = get_location_from_ip().await.unwrap_or_else(|| "auto".to_string());
    
    let url = if location == "auto" {
        "https://wttr.in/?format=%t+-+%C+(%l)".to_string()
    } else {
        format!("https://wttr.in/{}?format=%t+-+%C+(%l)", location)
    };
    
    match reqwest::Client::new()
        .get(&url)
        .timeout(std::time::Duration::from_secs(3))
        .send()
        .await
    {
        Ok(response) => {
            let weather = response.text().await.ok()?;
            let clean_weather = weather.trim();
            if clean_weather.is_empty() || clean_weather.contains("not found") {
                None
            } else {
                Some(clean_weather.to_string())
            }
        }
        Err(_) => None,
    }
}

async fn get_location_from_ip() -> Option<String> {
    match reqwest::Client::new()
        .get("http://ip-api.com/json/")
        .timeout(std::time::Duration::from_secs(2))
        .send()
        .await
    {
        Ok(response) => {
            let json_str = response.text().await.ok()?;
            let json: serde_json::Value = serde_json::from_str(&json_str).ok()?;
            let city = json["city"].as_str()?;
            let country = json["country"].as_str()?;
            Some(format!("{},{}", city, country))
        }
        Err(_) => None,
    }
}

fn get_local_ip() -> Option<String> {
    use windows::Win32::NetworkManagement::IpHelper::GetAdaptersInfo;
    use windows::Win32::NetworkManagement::IpHelper::IP_ADAPTER_INFO;
    
    unsafe {
        let mut adapter_info: [u8; 15000] = [0; 15000];
        let mut size = adapter_info.len() as u32;
        
        let result = GetAdaptersInfo(
            Some(adapter_info.as_mut_ptr() as *mut IP_ADAPTER_INFO),
            &mut size,
        );
        
        if result == 0 {
            let mut current = adapter_info.as_ptr() as *const IP_ADAPTER_INFO;
            
            while !current.is_null() {
                let adapter = &*current;
                let ip_address = std::ffi::CStr::from_ptr(adapter.IpAddressList.IpAddress.String.as_ptr())
                    .to_string_lossy()
                    .to_string();
                
                if !ip_address.starts_with("127.") && 
                   !ip_address.starts_with("169.254.") && 
                   !ip_address.is_empty() && 
                   ip_address != "0.0.0.0" {
                    return Some(ip_address);
                }
                
                current = adapter.Next;
            }
        }
    }
    
    None
}

async fn get_public_ip() -> Option<String> {
    match reqwest::Client::new()
        .get("https://ifconfig.me/ip")
        .timeout(std::time::Duration::from_secs(3))
        .send()
        .await
    {
        Ok(response) => response.text().await.ok(),
        Err(_) => None,
    }
}
