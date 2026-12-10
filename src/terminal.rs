use std::io::IsTerminal;

#[macro_export]
macro_rules! print_error {
    ($($arg:tt)*) => {{
        use ::colored::Colorize;
        eprintln!(" {}: {}", "Error".bright_red().bold(), format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! print_title {
    ($($arg:tt)*) => {{
        use ::colored::Colorize;
        println!("{}:", format!($($arg)*).bold());
    }};
}

#[macro_export]
macro_rules! print_action_add {
    ($($arg:tt)*) => {{
        use ::colored::Colorize;
        println!("{} {}", "==>".bright_green().bold(), format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! print_action_run {
    ($($arg:tt)*) => {{
        use ::colored::Colorize;
        println!("{} {}", "=>>".bright_blue().bold(), format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! print_action_remove {
    ($($arg:tt)*) => {{
        use ::colored::Colorize;
        println!("{} {}", "=>>".bright_red().bold(), format_args!($($arg)*));
    }};
}

pub fn is_terminal() -> bool {
    std::io::stdin().is_terminal()
}
