//! Windows registry read helpers for Klevgrand Knorr Bass.

pub const APP_KEY: &str = "Software\\Klevgrand\\Klevgrand Knorr Bass";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Klevgrand Knorr Bass";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Klevgrand Knorr Bass") },
        RegValue { name: "Version",     value: String::from("v3.7.12") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Klevgrand Knorr Bass") },
        RegValue { name: "Publisher",       value: String::from("Klevgrand") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Klevgrand Knorr Bass\\uninstall.exe\"") },
    ]
}
