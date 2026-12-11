//! Windows registry read helpers for Ugene.

pub const APP_KEY: &str = "Software\\Ugene\\Ugene";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ugene";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ugene") },
        RegValue { name: "Version",     value: String::from("v4.6.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ugene") },
        RegValue { name: "Publisher",       value: String::from("Ugene") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ugene\\uninstall.exe\"") },
    ]
}
