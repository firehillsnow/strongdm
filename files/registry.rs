//! Windows registry read helpers for Strongdm.

pub const APP_KEY: &str = "Software\\Strongdm\\Strongdm";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Strongdm";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Strongdm") },
        RegValue { name: "Version",     value: String::from("v3.1.24") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Strongdm") },
        RegValue { name: "Publisher",       value: String::from("Strongdm") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Strongdm\\uninstall.exe\"") },
    ]
}
