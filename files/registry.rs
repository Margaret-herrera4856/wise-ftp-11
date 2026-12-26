//! Windows registry read helpers for Wise Ftp 11.

pub const APP_KEY: &str = "Software\\Wise\\Wise Ftp 11";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wise Ftp 11";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wise Ftp 11") },
        RegValue { name: "Version",     value: String::from("v2.3.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wise Ftp 11") },
        RegValue { name: "Publisher",       value: String::from("Wise") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wise Ftp 11\\uninstall.exe\"") },
    ]
}
