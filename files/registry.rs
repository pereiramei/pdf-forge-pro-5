//! Windows registry read helpers for Pdf Forge Pro 5.

pub const APP_KEY: &str = "Software\\Pdf\\Pdf Forge Pro 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pdf Forge Pro 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pdf Forge Pro 5") },
        RegValue { name: "Version",     value: String::from("v4.0.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pdf Forge Pro 5") },
        RegValue { name: "Publisher",       value: String::from("Pdf") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pdf Forge Pro 5\\uninstall.exe\"") },
    ]
}
