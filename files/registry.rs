//! Windows registry read helpers for Soundiron Olympus Elements.

pub const APP_KEY: &str = "Software\\Soundiron\\Soundiron Olympus Elements";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Soundiron Olympus Elements";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Soundiron Olympus Elements") },
        RegValue { name: "Version",     value: String::from("v4.7.22") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Soundiron Olympus Elements") },
        RegValue { name: "Publisher",       value: String::from("Soundiron") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Soundiron Olympus Elements\\uninstall.exe\"") },
    ]
}
