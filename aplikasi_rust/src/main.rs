use std::io::{self, Write};

struct Barang {
    id: u32,
    nama: String,
    harga: u64,
}

fn main() {
    let mut daftar_barang: Vec<Barang> = Vec::new();

    loop {
        println!("\n===== APLIKASI DATA BARANG =====");
        println!("1. Tambah Barang");
        println!("2. Tampilkan Barang");
        println!("3. Hapus Barang");
        println!("4. Keluar");

        print!("Pilih menu: ");
        io::stdout().flush().unwrap();

        let mut pilihan = String::new();

        io::stdin()
            .read_line(&mut pilihan)
            .expect("Gagal membaca input");

        match pilihan.trim() {
            "1" => {
                print!("Nama barang: ");
                io::stdout().flush().unwrap();

                let mut nama = String::new();
                io::stdin().read_line(&mut nama).unwrap();

                print!("Harga barang: ");
                io::stdout().flush().unwrap();

                let mut harga = String::new();
                io::stdin().read_line(&mut harga).unwrap();

                match harga.trim().parse::<u64>() {
                    Ok(harga) => {
                        let id = daftar_barang.len() as u32 + 1;

                        daftar_barang.push(Barang {
                            id,
                            nama: nama.trim().to_string(),
                            harga,
                        });

                        println!("Barang berhasil ditambahkan!");
                    }
                    Err(_) => {
                        println!("Harga harus berupa angka!");
                    }
                }
            }

            "2" => {
                println!("\n===== DAFTAR BARANG =====");

                if daftar_barang.is_empty() {
                    println!("Belum ada data barang.");
                }

                for barang in &daftar_barang {
                    println!(
                        "ID: {} | Nama: {} | Harga: Rp{}",
                        barang.id,
                        barang.nama,
                        barang.harga
                    );
                }
            }

            "3" => {
                print!("Masukkan ID barang: ");
                io::stdout().flush().unwrap();

                let mut id_input = String::new();
                io::stdin().read_line(&mut id_input).unwrap();

                match id_input.trim().parse::<u32>() {
                    Ok(id) => {
                        let panjang_awal = daftar_barang.len();

                        daftar_barang.retain(|barang| barang.id != id);

                        if daftar_barang.len() < panjang_awal {
                            println!("Barang berhasil dihapus!");
                        } else {
                            println!("Barang tidak ditemukan.");
                        }
                    }
                    Err(_) => {
                        println!("ID tidak valid.");
                    }
                }
            }

            "4" => {
                println!("Terima kasih!");
                break;
            }

            _ => {
                println!("Pilihan tidak tersedia.");
            }
        }
    }
}