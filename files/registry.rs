//! Windows registry read helpers for Lexicon Pcm Total Bundle.

pub const APP_KEY: &str = "Software\\Lexicon\\Lexicon Pcm Total Bundle";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lexicon Pcm Total Bundle";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lexicon Pcm Total Bundle") },
        RegValue { name: "Version",     value: String::from("v2.2.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lexicon Pcm Total Bundle") },
        RegValue { name: "Publisher",       value: String::from("Lexicon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lexicon Pcm Total Bundle\\uninstall.exe\"") },
    ]
}
