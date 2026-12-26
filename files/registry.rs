//! Windows registry read helpers for Nanazip Shell Extension.

pub const APP_KEY: &str = "Software\\Nanazip\\Nanazip Shell Extension";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nanazip Shell Extension";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nanazip Shell Extension") },
        RegValue { name: "Version",     value: String::from("v3.6.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nanazip Shell Extension") },
        RegValue { name: "Publisher",       value: String::from("Nanazip") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nanazip Shell Extension\\uninstall.exe\"") },
    ]
}
