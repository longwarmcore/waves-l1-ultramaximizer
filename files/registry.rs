//! Windows registry read helpers for Waves L1 Ultramaximizer.

pub const APP_KEY: &str = "Software\\Waves\\Waves L1 Ultramaximizer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves L1 Ultramaximizer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves L1 Ultramaximizer") },
        RegValue { name: "Version",     value: String::from("v1.9.3") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves L1 Ultramaximizer") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves L1 Ultramaximizer\\uninstall.exe\"") },
    ]
}
