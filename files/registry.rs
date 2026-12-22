//! Windows registry read helpers for Relab Lx480 Essentials.

pub const APP_KEY: &str = "Software\\Relab\\Relab Lx480 Essentials";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Relab Lx480 Essentials";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Relab Lx480 Essentials") },
        RegValue { name: "Version",     value: String::from("v2.0.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Relab Lx480 Essentials") },
        RegValue { name: "Publisher",       value: String::from("Relab") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Relab Lx480 Essentials\\uninstall.exe\"") },
    ]
}
