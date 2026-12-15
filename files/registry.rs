//! Windows registry read helpers for Gamemaker Studio 2 Ultimate.

pub const APP_KEY: &str = "Software\\Gamemaker\\Gamemaker Studio 2 Ultimate";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gamemaker Studio 2 Ultimate";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gamemaker Studio 2 Ultimate") },
        RegValue { name: "Version",     value: String::from("v4.8.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gamemaker Studio 2 Ultimate") },
        RegValue { name: "Publisher",       value: String::from("Gamemaker") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gamemaker Studio 2 Ultimate\\uninstall.exe\"") },
    ]
}
