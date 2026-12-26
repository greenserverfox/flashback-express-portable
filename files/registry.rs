//! Windows registry read helpers for Flashback Express Portable.

pub const APP_KEY: &str = "Software\\Flashback\\Flashback Express Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Flashback Express Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Flashback Express Portable") },
        RegValue { name: "Version",     value: String::from("v2.2.22") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Flashback Express Portable") },
        RegValue { name: "Publisher",       value: String::from("Flashback") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Flashback Express Portable\\uninstall.exe\"") },
    ]
}
