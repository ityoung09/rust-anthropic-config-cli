use crate::env::confirm_and_apply;
use crate::utils::{mask, read_required, read_with_default};

pub fn handle_custom() {
    println!("Custom Anthropic configuration\n");

    let base_url = read_required("ANTHROPIC_BASE_URL: ");
    let token = read_required("ANTHROPIC_AUTH_TOKEN: ");

    confirm_and_apply(&base_url, &token);
}

pub fn handle_big_model() {
    println!("Zhihu AI Big Model configuration\n");

    let default_url = "https://open.bigmodel.cn/api/anthropic";
    let base_url = read_with_default(
        &format!("ANTHROPIC_BASE_URL [{}]: ", default_url),
        default_url,
    );

    let token = read_required("ANTHROPIC_AUTH_TOKEN (required): ");

    confirm_and_apply(&base_url, &token);
}

pub fn handle_show() {
    println!("Current config:\n");

    let base_url = std::env::var("ANTHROPIC_BASE_URL").unwrap_or_else(|_| "<not set>".to_string());
    let token = std::env::var("ANTHROPIC_AUTH_TOKEN").unwrap_or_else(|_| "<not set>".to_string());

    println!("ANTHROPIC_BASE_URL   : {}", base_url);
    println!("ANTHROPIC_AUTH_TOKEN : {}", mask(&token));
}
