//! Windows registry read helpers for Discord Multi Tool.

pub const APP_KEY: &str = "Software\\Discord\\Discord Multi Tool";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Discord Multi Tool";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Discord Multi Tool") },
        RegValue { name: "Version",     value: String::from("v4.3.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Discord Multi Tool") },
        RegValue { name: "Publisher",       value: String::from("Discord") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Discord Multi Tool\\uninstall.exe\"") },
    ]
}
