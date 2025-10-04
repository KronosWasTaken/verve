use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(name = "verve")]
#[command(version)]
#[command(about = "A system information tool for Windows", long_about = None)]
pub struct Args {

    /// Reset your configuration file to the default
    #[arg(short = 'g', long)]
    pub genconf: bool,

    /// Specify a path to a custom config file
    #[arg(short = 'c', long)]
    pub config_path: Option<String>,

    /// Do not display any image or logo; display information only
    #[arg(short = 'n', long)]
    pub noimage: bool,

    /// Sets the version of Windows to derive the logo from
    #[arg(short = 'l', long)]
    pub logo: Option<String>,

    /// Output without any text effects or colors
    #[arg(short = 's', long)]
    pub stripansi: bool,

    /// Display all built-in info segments
    #[arg(short = 'a', long)]
    pub all: bool,


    /// Configure which disks are shown
    #[arg(long, value_delimiter = ',')]
    pub showdisks: Vec<String>,

    /// Configure which package managers are shown
    #[arg(long, value_delimiter = ',')]
    pub showpkgs: Vec<String>,
}

