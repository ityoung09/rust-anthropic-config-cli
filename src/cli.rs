use std::env;

pub enum Command {
    Custom,
    BigModel,
    Show,
    Unknown,
}

pub fn parse_command() -> Command {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        return Command::Unknown;
    }

    match args[1].as_str() {
        "custom" => Command::Custom,
        "big_model" => Command::BigModel,
        "show" => Command::Show,
        _ => Command::Unknown,
    }
}

pub fn print_usage() {
    println!("Anthropic Configuration Manager");
    println!();
    println!("Usage:");
    println!("  anthropic-config <command>");
    println!();
    println!("Commands:");
    println!("  custom     Configure custom Anthropic endpoint");
    println!("  big_model  Configure Zhihu AI Big Model endpoint");
    println!("  show       Show current configuration");
    println!();
    println!("Examples:");
    println!("  anthropic-config custom");
    println!("  anthropic-config big_model");
    println!("  anthropic-config show");
}
