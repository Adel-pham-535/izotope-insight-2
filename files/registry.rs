//! Windows registry read helpers for Izotope Insight 2.

pub const APP_KEY: &str = "Software\\Izotope\\Izotope Insight 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Izotope Insight 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Izotope Insight 2") },
        RegValue { name: "Version",     value: String::from("v1.2.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Izotope Insight 2") },
        RegValue { name: "Publisher",       value: String::from("Izotope") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Izotope Insight 2\\uninstall.exe\"") },
    ]
}
