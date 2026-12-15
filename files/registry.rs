//! Windows registry read helpers for Strezov Sampling Afflatus Chapter I Strings.

pub const APP_KEY: &str = "Software\\Strezov\\Strezov Sampling Afflatus Chapter I Strings";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Strezov Sampling Afflatus Chapter I Strings";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Strezov Sampling Afflatus Chapter I Strings") },
        RegValue { name: "Version",     value: String::from("v1.3.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Strezov Sampling Afflatus Chapter I Strings") },
        RegValue { name: "Publisher",       value: String::from("Strezov") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Strezov Sampling Afflatus Chapter I Strings\\uninstall.exe\"") },
    ]
}
