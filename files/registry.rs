//! Windows registry read helpers for Gns3.

pub const APP_KEY: &str = "Software\\Gns3\\Gns3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gns3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gns3") },
        RegValue { name: "Version",     value: String::from("v2.8.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gns3") },
        RegValue { name: "Publisher",       value: String::from("Gns3") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gns3\\uninstall.exe\"") },
    ]
}
