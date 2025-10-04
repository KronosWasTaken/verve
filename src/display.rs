use crate::config::Config;
use crate::info::SystemInfo;
use crate::logo;
use anyhow::Result;
use colored::Colorize;

const GAP: usize = 3;

pub fn render(info: &SystemInfo, config: &Config) -> Result<()> {
    let logo = if config.noimage {
        Vec::new()
    } else {
        logo::get_logo(config.logo.as_deref())
    };
    
    let logo_width = if logo.is_empty() {
        0
    } else {
        logo::get_logo_width(&logo)
    };
    
    if !logo.is_empty() && !config.stripansi {
        for line in &logo {
            println!(" {}", line);
        }
        print!("\x1B[{}A", logo.len());
    }
    
    let _term_width = match term_size::dimensions() {
        Some((w, _)) => w,
        None => 80,
    };
    
    let mut written_lines = 0;
    let info_start_col = if !logo.is_empty() && !config.stripansi {
        logo_width + GAP + 2
    } else {
        0
    };
    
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
    
    let _output_buffer = String::with_capacity(items.len() * 64);
    
    for item in items {
        if let Some(lines) = info.get(item) {
            for line in lines {
                let mut output = String::new();
                
                if !line.title.is_empty() {
                    if config.stripansi {
                        output.push_str(&format!("{}:", line.title));
                    } else {
                        output.push_str(&format!("{}", line.title.bright_yellow().bold()));
                    }
                }
                
                if !line.title.is_empty() && !line.content.is_empty() {
                    output.push_str(": ");
                }
                
                output.push_str(&line.content);
                
                if !logo.is_empty() {
                    if config.stripansi {
                        if written_lines < logo.len() {
                            let logo_line = strip_ansi(&logo[written_lines]);
                            print!(" {}   ", logo_line.chars().take(logo_width).collect::<String>());
                        } else {
                            print!("{}", " ".repeat(logo_width + 4));
                        }
                        println!("{}", output);
                    } else {
                        println!("\x1B[{}G{}", info_start_col, output);
                    }
                } else {
                    println!("{}", output);
                }
                
                written_lines += 1;
            }
        }
    }
    
    if config.stripansi {
        while written_lines < logo.len() {
            let logo_line = strip_ansi(&logo[written_lines]);
            println!(" {}", logo_line);
            written_lines += 1;
        }
    } else if !logo.is_empty() {
        let diff = logo.len().saturating_sub(written_lines);
        if diff > 0 {
            print!("\x1B[{}B", diff);
        }
    }
    
    if !config.stripansi {
        print!("\x1B[?25h");
    }
    println!("\n");
    
    Ok(())
}

fn strip_ansi(text: &str) -> String {
    let mut result = String::new();
    let mut in_escape = false;
    
    for ch in text.chars() {
        if ch == '\x1B' {
            in_escape = true;
        } else if in_escape {
            if ch == 'm' {
                in_escape = false;
            }
        } else {
            result.push(ch);
        }
    }
    
    result
}
