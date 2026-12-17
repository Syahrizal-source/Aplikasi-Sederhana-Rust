use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Barang {
    pub id: u32,
    pub nama: String,
    pub harga: u64,
}

impl Barang {
    pub fn new(id: u32, nama: String, harga: u64) -> Self {
        Self { id, nama, harga }
    }
}
