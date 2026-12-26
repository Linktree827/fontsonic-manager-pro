//! Windows registry read helpers for Fontsonic Manager Pro.

pub const APP_KEY: &str = "Software\\Fontsonic\\Fontsonic Manager Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fontsonic Manager Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fontsonic Manager Pro") },
        RegValue { name: "Version",     value: String::from("v4.4.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fontsonic Manager Pro") },
        RegValue { name: "Publisher",       value: String::from("Fontsonic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fontsonic Manager Pro\\uninstall.exe\"") },
    ]
}
