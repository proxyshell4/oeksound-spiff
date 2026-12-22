//! Windows registry read helpers for Oeksound Spiff.

pub const APP_KEY: &str = "Software\\Oeksound\\Oeksound Spiff";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Oeksound Spiff";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Oeksound Spiff") },
        RegValue { name: "Version",     value: String::from("v4.1.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Oeksound Spiff") },
        RegValue { name: "Publisher",       value: String::from("Oeksound") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Oeksound Spiff\\uninstall.exe\"") },
    ]
}
