//! Windows registry read helpers for Nomad Net Portable.

pub const APP_KEY: &str = "Software\\Nomad\\Nomad Net Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nomad Net Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nomad Net Portable") },
        RegValue { name: "Version",     value: String::from("v1.0.20") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nomad Net Portable") },
        RegValue { name: "Publisher",       value: String::from("Nomad") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nomad Net Portable\\uninstall.exe\"") },
    ]
}
