//! Windows registry read helpers for Passmark Wirelessmon Pro 5.

pub const APP_KEY: &str = "Software\\Passmark\\Passmark Wirelessmon Pro 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Passmark Wirelessmon Pro 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Passmark Wirelessmon Pro 5") },
        RegValue { name: "Version",     value: String::from("v1.8.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Passmark Wirelessmon Pro 5") },
        RegValue { name: "Publisher",       value: String::from("Passmark") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Passmark Wirelessmon Pro 5\\uninstall.exe\"") },
    ]
}
