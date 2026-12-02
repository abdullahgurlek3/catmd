use std::env;
use std::io::IsTerminal;

pub struct Config {
    pub color: bool,
    pub width: usize,
}

impl Config {
    pub fn from_args(args: &[String]) -> Self {
        let no_color = args.iter().any(|a| a == "--no-color")
            || env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
        let color = !no_color && std::io::stdout().is_terminal();
        let width = env::var("COLUMNS")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|&w| w > 0)
            .unwrap_or(80);
        Self { color, width }
    }
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn no_color_flag_disables_color() {
        let args = vec!["--no-color".to_string()];
        assert!(!Config::from_args(&args).color);
    }
}
