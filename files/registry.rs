//! Windows registry read helpers for Exponential Audio Phoenixverb.

pub const APP_KEY: &str = "Software\\Exponential\\Exponential Audio Phoenixverb";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Exponential Audio Phoenixverb";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Exponential Audio Phoenixverb") },
        RegValue { name: "Version",     value: String::from("v2.4.20") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Exponential Audio Phoenixverb") },
        RegValue { name: "Publisher",       value: String::from("Exponential") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Exponential Audio Phoenixverb\\uninstall.exe\"") },
    ]
}
