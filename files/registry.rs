//! Windows registry read helpers for Epic Games Realitycapture.

pub const APP_KEY: &str = "Software\\Epic\\Epic Games Realitycapture";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Epic Games Realitycapture";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Epic Games Realitycapture") },
        RegValue { name: "Version",     value: String::from("v4.2.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Epic Games Realitycapture") },
        RegValue { name: "Publisher",       value: String::from("Epic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Epic Games Realitycapture\\uninstall.exe\"") },
    ]
}
