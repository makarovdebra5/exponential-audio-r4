//! Windows registry read helpers for Exponential Audio R4.

pub const APP_KEY: &str = "Software\\Exponential\\Exponential Audio R4";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Exponential Audio R4";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Exponential Audio R4") },
        RegValue { name: "Version",     value: String::from("v1.1.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Exponential Audio R4") },
        RegValue { name: "Publisher",       value: String::from("Exponential") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Exponential Audio R4\\uninstall.exe\"") },
    ]
}
