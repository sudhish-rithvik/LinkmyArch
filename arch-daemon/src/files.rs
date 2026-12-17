use base64::{engine::general_purpose::STANDARD, Engine as _};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

pub struct FileReceiver {
    download_dir: PathBuf,
    active: HashMap<String, (PathBuf, File)>,
}

impl FileReceiver {
    pub fn new() -> Self {
        let download_dir = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Downloads")
            .join("LinkmyArch");
        let _ = fs::create_dir_all(&download_dir);
        Self {
            download_dir,
            active: HashMap::new(),
        }
    }

    pub fn start_transfer(&mut self, transfer_id: String, filename: &str) -> Result<PathBuf, String> {
        let safe_name = Path::new(filename)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("received_file");
        let dest = self.download_dir.join(safe_name);
        let file = File::create(&dest).map_err(|e| e.to_string())?;
        self.active.insert(transfer_id, (dest.clone(), file));
        Ok(dest)
    }

    pub fn write_chunk(&mut self, transfer_id: &str, data_base64: &str, eof: bool) -> Result<Option<PathBuf>, String> {
        let bytes = STANDARD.decode(data_base64).map_err(|e| e.to_string())?;
        if let Some((_, file)) = self.active.get_mut(transfer_id) {
            file.write_all(&bytes).map_err(|e| e.to_string())?;
        } else {
            return Err(format!("Unknown transfer_id: {transfer_id}"));
        }

        if eof {
            if let Some((path, _)) = self.active.remove(transfer_id) {
                return Ok(Some(path));
            }
        }
        Ok(None)
    }
}
