//! Windows registry read helpers for Cinematic Studio Woodwinds.

pub const APP_KEY: &str = "Software\\Cinematic\\Cinematic Studio Woodwinds";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cinematic Studio Woodwinds";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cinematic Studio Woodwinds") },
        RegValue { name: "Version",     value: String::from("v1.4.23") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cinematic Studio Woodwinds") },
        RegValue { name: "Publisher",       value: String::from("Cinematic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cinematic Studio Woodwinds\\uninstall.exe\"") },
    ]
}
