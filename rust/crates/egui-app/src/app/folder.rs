use super::QuotaApp;

impl QuotaApp {
    pub(super) fn open_config_folder(&self) {
        let Some(directory) = self.config_dir.as_ref() else {
            return;
        };
        let _ = std::fs::create_dir_all(directory);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            let _ = std::process::Command::new("explorer")
                .arg(directory)
                .creation_flags(0x08000000)
                .spawn();
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = std::process::Command::new("xdg-open")
                .arg(directory)
                .spawn();
        }
    }
}
