//! Windows registry read helpers for Avid Sibelius First.

pub const APP_KEY: &str = "Software\\Avid\\Avid Sibelius First";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Avid Sibelius First";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Avid Sibelius First") },
        RegValue { name: "Version",     value: String::from("v4.1.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Avid Sibelius First") },
        RegValue { name: "Publisher",       value: String::from("Avid") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Avid Sibelius First\\uninstall.exe\"") },
    ]
}
