//! Windows registry read helpers for Carbonite Safe Pro.

pub const APP_KEY: &str = "Software\\Carbonite\\Carbonite Safe Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Carbonite Safe Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Carbonite Safe Pro") },
        RegValue { name: "Version",     value: String::from("v1.4.24") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Carbonite Safe Pro") },
        RegValue { name: "Publisher",       value: String::from("Carbonite") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Carbonite Safe Pro\\uninstall.exe\"") },
    ]
}
