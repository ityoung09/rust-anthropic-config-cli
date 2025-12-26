use crate::utils::{mask, read_line};
use std::fs::OpenOptions;
use std::io::Write;
use std::process::Command;

pub fn confirm_and_apply(base_url: &str, token: &str) {
    println!("\n----------- Preview -----------");
    println!("ANTHROPIC_BASE_URL   : {}", base_url);
    println!("ANTHROPIC_AUTH_TOKEN : {}", mask(token));
    println!("--------------------------------");

    let ok = read_line("Apply config? (y/n): ");
    if !ok.eq_ignore_ascii_case("y") {
        println!("Canceled.");
        return;
    }

    println!("\nApplying environment variables...");

    // Set for current process
    unsafe {
        std::env::set_var("ANTHROPIC_BASE_URL", base_url);
        std::env::set_var("ANTHROPIC_AUTH_TOKEN", token);
    }

    // Persist to system
    if let Err(e) = persist_env("ANTHROPIC_BASE_URL", base_url)
        .and_then(|_| persist_env("ANTHROPIC_AUTH_TOKEN", token))
    {
        println!("Auto persist failed: {}", e);
        print_manual_help(base_url, token);
    } else {
        println!("Environment variables updated.");
        println!("Please restart your terminal.");
    }
}

pub fn persist_env(key: &str, value: &str) -> Result<(), String> {
    if cfg!(target_os = "windows") {
        Command::new("cmd")
            .args(["/C", "setx", key, value])
            .status()
            .map_err(|e| e.to_string())
            .and_then(|s| {
                if s.success() {
                    Ok(())
                } else {
                    Err("setx failed".into())
                }
            })
    } else {
        let home = std::env::var("HOME").map_err(|_| "HOME not set".to_string())?;
        let profile = format!("{}/.bashrc", home);

        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&profile)
            .map_err(|e| e.to_string())?;

        writeln!(f, "\nexport {}=\"{}\"", key, value).map_err(|e| e.to_string())
    }
}

fn print_manual_help(base_url: &str, token: &str) {
    println!("\nManual setup:");
    if cfg!(target_os = "windows") {
        println!("  1. Open System Properties > Environment Variables");
        println!("  2. Add or update the following:");
        println!("     ANTHROPIC_BASE_URL = {}", base_url);
        println!("     ANTHROPIC_AUTH_TOKEN = {}", token);
    } else {
        println!("  Add these lines to your ~/.bashrc or ~/.zshrc:");
        println!("  export ANTHROPIC_BASE_URL=\"{}\"", base_url);
        println!("  export ANTHROPIC_AUTH_TOKEN=\"{}\"", token);
        println!("  Then run: source ~/.bashrc (or ~/.zshrc)");
    }
}
