//! Windows registry read helpers for Newbluefx Titler Pro 7 Ultimate.

pub const APP_KEY: &str = "Software\\Newbluefx\\Newbluefx Titler Pro 7 Ultimate";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Newbluefx Titler Pro 7 Ultimate";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Newbluefx Titler Pro 7 Ultimate") },
        RegValue { name: "Version",     value: String::from("v2.1.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Newbluefx Titler Pro 7 Ultimate") },
        RegValue { name: "Publisher",       value: String::from("Newbluefx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Newbluefx Titler Pro 7 Ultimate\\uninstall.exe\"") },
    ]
}
