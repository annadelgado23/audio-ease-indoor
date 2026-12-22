//! Windows registry read helpers for Audio Ease Indoor.

pub const APP_KEY: &str = "Software\\Audio\\Audio Ease Indoor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Audio Ease Indoor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Audio Ease Indoor") },
        RegValue { name: "Version",     value: String::from("v1.2.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Audio Ease Indoor") },
        RegValue { name: "Publisher",       value: String::from("Audio") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Audio Ease Indoor\\uninstall.exe\"") },
    ]
}
