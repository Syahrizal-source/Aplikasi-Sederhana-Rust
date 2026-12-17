use crate::models::barang::Barang;

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;

const DATA_DIRECTORY: &str = "data";
const DATA_FILE: &str = "data/barang.json";
const TEMP_FILE: &str = "data/barang.json.tmp";

pub fn load_barang() -> io::Result<Vec<Barang>> {
    let path = Path::new(DATA_FILE);

    if !path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(path)?;

    let barang: Vec<Barang> = serde_json::from_str(&content).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Format JSON tidak valid: {error}"),
        )
    })?;

    Ok(barang)
}

pub fn save_barang(barang: &[Barang]) -> io::Result<()> {
    fs::create_dir_all(DATA_DIRECTORY)?;

    let file = File::create(TEMP_FILE)?;
    let mut writer = BufWriter::new(file);

    serde_json::to_writer_pretty(&mut writer, barang)
        .map_err(|error| io::Error::new(io::ErrorKind::Other, error))?;

    writer.write_all(b"\n")?;
    writer.flush()?;

    fs::rename(TEMP_FILE, DATA_FILE)?;

    Ok(())
}
