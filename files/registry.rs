//! Windows registry read helpers for Araxis Merge.

pub const APP_KEY: &str = "Software\\Araxis\\Araxis Merge";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Araxis Merge";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Araxis Merge") },
        RegValue { name: "Version",     value: String::from("v1.5.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Araxis Merge") },
        RegValue { name: "Publisher",       value: String::from("Araxis") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Araxis Merge\\uninstall.exe\"") },
    ]
}
