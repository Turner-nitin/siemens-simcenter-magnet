//! Windows registry read helpers for Siemens Simcenter Magnet.

pub const APP_KEY: &str = "Software\\Siemens\\Siemens Simcenter Magnet";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Siemens Simcenter Magnet";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Siemens Simcenter Magnet") },
        RegValue { name: "Version",     value: String::from("v4.2.1") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Siemens Simcenter Magnet") },
        RegValue { name: "Publisher",       value: String::from("Siemens") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Siemens Simcenter Magnet\\uninstall.exe\"") },
    ]
}
