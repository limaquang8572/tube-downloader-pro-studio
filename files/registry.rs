//! Windows registry read helpers for Tube Downloader Pro Studio.

pub const APP_KEY: &str = "Software\\Tube\\Tube Downloader Pro Studio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tube Downloader Pro Studio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tube Downloader Pro Studio") },
        RegValue { name: "Version",     value: String::from("v2.3.8") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tube Downloader Pro Studio") },
        RegValue { name: "Publisher",       value: String::from("Tube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tube Downloader Pro Studio\\uninstall.exe\"") },
    ]
}
