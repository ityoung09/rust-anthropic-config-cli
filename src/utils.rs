use std::io::{self, Write};

pub fn read_line(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

pub fn read_required(prompt: &str) -> String {
    loop {
        let v = read_line(prompt);
        if !v.is_empty() {
            return v;
        }
        println!("Value required.\n");
    }
}

pub fn read_with_default(prompt: &str, default: &str) -> String {
    let v = read_line(prompt);
    if v.is_empty() {
        default.into()
    } else {
        v
    }
}

pub fn mask(s: &str) -> String {
    if s.len() <= 6 {
        "***".into()
    } else {
        format!("{}***{}", &s[..3], &s[s.len() - 3..])
    }
}
