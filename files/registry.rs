//! Windows registry read helpers for Ujam Beatmaker Nemesis.

pub const APP_KEY: &str = "Software\\Ujam\\Ujam Beatmaker Nemesis";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ujam Beatmaker Nemesis";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ujam Beatmaker Nemesis") },
        RegValue { name: "Version",     value: String::from("v1.1.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ujam Beatmaker Nemesis") },
        RegValue { name: "Publisher",       value: String::from("Ujam") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ujam Beatmaker Nemesis\\uninstall.exe\"") },
    ]
}
