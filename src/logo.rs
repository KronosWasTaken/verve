use colored::Colorize;

pub fn get_logo(version: Option<&str>) -> Vec<String> {
    let version = version.unwrap_or("Windows 11");
    
    match version {
        "Windows 11" => windows11_logo(),
        "Windows 10" | "Windows 8.1" | "Windows 8" => windows10_logo(),
        "Windows 7" | "Windows Vista" | "Windows XP" => windows7_logo(),
        "Microsoft" => microsoft_logo(),
        _ => windows11_logo(),
    }
}

fn windows11_logo() -> Vec<String> {
    vec![
        format!("{}", "lllllllllllllll   lllllllllllllll".blue()),
        format!("{}", "lllllllllllllll   lllllllllllllll".blue()),
        format!("{}", "lllllllllllllll   lllllllllllllll".blue()),
        format!("{}", "lllllllllllllll   lllllllllllllll".blue()),
        format!("{}", "lllllllllllllll   lllllllllllllll".blue()),
        format!("{}", "lllllllllllllll   lllllllllllllll".blue()),
        format!("{}", "lllllllllllllll   lllllllllllllll".blue()),
        String::new(),
        format!("{}", "lllllllllllllll   lllllllllllllll".blue()),
        format!("{}", "lllllllllllllll   lllllllllllllll".blue()),
        format!("{}", "lllllllllllllll   lllllllllllllll".blue()),
        format!("{}", "lllllllllllllll   lllllllllllllll".blue()),
        format!("{}", "lllllllllllllll   lllllllllllllll".blue()),
        format!("{}", "lllllllllllllll   lllllllllllllll".blue()),
        format!("{}", "lllllllllllllll   lllllllllllllll".blue()),
    ]
}

fn windows10_logo() -> Vec<String> {
    vec![
        format!("{}", "                    ....,,:;+ccllll".blue()),
        format!("{}", "      ...,,+:;  cllllllllllllllllll".blue()),
        format!("{}", ",cclllllllllll  lllllllllllllllllll".blue()),
        format!("{}", "llllllllllllll  lllllllllllllllllll".blue()),
        format!("{}", "llllllllllllll  lllllllllllllllllll".blue()),
        format!("{}", "llllllllllllll  lllllllllllllllllll".blue()),
        format!("{}", "llllllllllllll  lllllllllllllllllll".blue()),
        format!("{}", "llllllllllllll  lllllllllllllllllll".blue()),
        String::new(),
        format!("{}", "llllllllllllll  lllllllllllllllllll".blue()),
        format!("{}", "llllllllllllll  lllllllllllllllllll".blue()),
        format!("{}", "llllllllllllll  lllllllllllllllllll".blue()),
        format!("{}", "llllllllllllll  lllllllllllllllllll".blue()),
        format!("{}", "llllllllllllll  lllllllllllllllllll".blue()),
        format!("{}", "``'ccllllllllll  lllllllllllllllllll".blue()),
        format!("{}", "      ``' \\*::  :ccllllllllllllllll".blue()),
        format!("{}", "                       ````````''*::cll".blue()),
        format!("{}", "                                 ````".blue()),
    ]
}

fn windows7_logo() -> Vec<String> {
    vec![
        format!("        {}", ",.=:^!^!t3Z3z.,".red()),
        format!("       {}", ":tt:::tt333EE3".red()),
        format!("       {}{}", "Et:::ztt33EEE".red(), "@Ee.,      ..".green()),
        format!("      {}{}", ";tt:::tt333EE7".red(), " ;EEEEEEttttt33#".green()),
        format!("     {}{}", ":Et:::zt333EEQ.".red(), " SEEEEEttttt33QL".green()),
        format!("     {}{}", "it::::tt333EEF".red(), " @EEEEEEttttt33F".green()),
        format!("    {}{}", ";3=*^```\"*4EEV".red(), " :EEEEEEttttt33@.".green()),
        format!("    {} {}", ",.=::::it=., `".cyan(), "@EEEEEEtttz33QF".green()),
        format!("   {}  {}", ";::::::::zt33)".cyan(), "'4EEEtttji3P*".green()),
        format!("  {}{}", ":t::::::::tt33.".cyan(), ":Z3z..  `` ,..g.".yellow()),
        format!("  {}{}", "i::::::::zt33F".cyan(), " AEEEtttt::::ztF".yellow()),
        format!(" {}{}", ";:::::::::t33V".cyan(), " ;EEEttttt::::t3".yellow()),
        format!(" {}{}", "E::::::::zt33L".cyan(), " @EEEtttt::::z3F".yellow()),
        format!("{}{}", "{3=*^```\"*4E3)".cyan(), " ;EEEtttt:::::tZ`".yellow()),
        format!("             {}", ":EEEEtttt::::z7".yellow()),
        format!("                 {}", "'VEzjt:;;z>*``".yellow()),
    ]
}

fn microsoft_logo() -> Vec<String> {
    vec![
        format!("{}{}", "┌─────┐".red(), "┌─────┐".green()),
        format!("{}{}", "│     │".red(), "│     │".green()),
        format!("{}{}", "│     │".red(), "│     │".green()),
        format!("{}{}", "└─────┘".red(), "└─────┘".green()),
        format!("{}{}", "┌─────┐".blue(), "┌─────┐".yellow()),
        format!("{}{}", "│     │".blue(), "│     │".yellow()),
        format!("{}{}", "│     │".blue(), "│     │".yellow()),
        format!("{}{}", "└─────┘".blue(), "└─────┘".yellow()),
    ]
}


pub fn get_logo_width(logo: &[String]) -> usize {
    logo.iter()
        .map(|line| strip_ansi(line).len())
        .max()
        .unwrap_or(0)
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
