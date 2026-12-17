mod models;
mod services;

use models::barang::Barang;
use services::storage::{load_barang, save_barang};

use std::io::{self, Write};

fn input(prompt: &str) -> io::Result<String> {
    print!("{prompt}");
    io::stdout().flush()?;

    let mut value = String::new();

    io::stdin().read_line(&mut value)?;

    Ok(value.trim().to_string())
}

// CREATE
fn tambah_barang(daftar: &mut Vec<Barang>) -> io::Result<()> {
    println!("\n===== TAMBAH BARANG =====");

    let nama = input("Nama barang: ")?;

    if nama.is_empty() {
        println!("Nama barang tidak boleh kosong.");
        return Ok(());
    }

    let harga_input = input("Harga barang: ")?;

    let harga = match harga_input.parse::<u64>() {
        Ok(value) => value,
        Err(_) => {
            println!("Harga harus berupa angka positif.");
            return Ok(());
        }
    };

    let id = match daftar
        .iter()
        .map(|barang| barang.id)
        .max()
        .unwrap_or(0)
        .checked_add(1)
    {
        Some(value) => value,
        None => {
            println!("ID barang sudah mencapai batas maksimum.");
            return Ok(());
        }
    };

    let barang = Barang::new(id, nama, harga);

    daftar.push(barang);

    save_barang(daftar)?;

    println!("Barang berhasil ditambahkan!");

    Ok(())
}

// READ
fn tampilkan_barang(daftar: &[Barang]) {
    println!("\n===== DAFTAR BARANG =====");

    if daftar.is_empty() {
        println!("Belum ada data barang.");
        return;
    }

    println!("{:<6} {:<25} {:>15}", "ID", "NAMA BARANG", "HARGA");

    println!("{}", "-".repeat(50));

    for barang in daftar {
        println!(
            "{:<6} {:<25} {:>15}",
            barang.id,
            barang.nama,
            format!("Rp{}", barang.harga)
        );
    }

    println!("{}", "-".repeat(50));
    println!("Total barang: {}", daftar.len());
}

// UPDATE
fn ubah_barang(daftar: &mut Vec<Barang>) -> io::Result<()> {
    println!("\n===== UBAH BARANG =====");

    let id_input = input("Masukkan ID barang: ")?;

    let id = match id_input.parse::<u32>() {
        Ok(value) => value,
        Err(_) => {
            println!("ID tidak valid.");
            return Ok(());
        }
    };

    let Some(index) = daftar.iter().position(|barang| barang.id == id) else {
        println!("Barang tidak ditemukan.");
        return Ok(());
    };

    println!("Nama lama  : {}", daftar[index].nama);
    println!("Harga lama : {}", daftar[index].harga);

    let nama_baru = input("Nama baru (kosong = tetap): ")?;

    let harga_baru = input("Harga baru (kosong = tetap): ")?;

    let harga_parsed = if harga_baru.is_empty() {
        None
    } else {
        match harga_baru.parse::<u64>() {
            Ok(value) => Some(value),
            Err(_) => {
                println!("Harga tidak valid. Perubahan dibatalkan.");
                return Ok(());
            }
        }
    };

    if !nama_baru.is_empty() {
        daftar[index].nama = nama_baru;
    }

    if let Some(harga) = harga_parsed {
        daftar[index].harga = harga;
    }

    save_barang(daftar)?;

    println!("Barang berhasil diperbarui!");

    Ok(())
}

// DELETE
fn hapus_barang(daftar: &mut Vec<Barang>) -> io::Result<()> {
    println!("\n===== HAPUS BARANG =====");

    let id_input = input("Masukkan ID barang: ")?;

    let id = match id_input.parse::<u32>() {
        Ok(value) => value,
        Err(_) => {
            println!("ID tidak valid.");
            return Ok(());
        }
    };

    let Some(index) = daftar.iter().position(|barang| barang.id == id) else {
        println!("Barang tidak ditemukan.");
        return Ok(());
    };

    println!("Barang: {}", daftar[index].nama);

    let konfirmasi = input("Yakin hapus? (y/n): ")?;

    if konfirmasi.to_lowercase() != "y" {
        println!("Penghapusan dibatalkan.");
        return Ok(());
    }

    daftar.remove(index);

    save_barang(daftar)?;

    println!("Barang berhasil dihapus!");

    Ok(())
}

// SEARCH
fn cari_barang(daftar: &[Barang]) -> io::Result<()> {
    println!("\n===== CARI BARANG =====");

    let keyword = input("Masukkan nama barang: ")?.to_lowercase();

    if keyword.is_empty() {
        println!("Kata pencarian tidak boleh kosong.");
        return Ok(());
    }

    let hasil: Vec<&Barang> = daftar
        .iter()
        .filter(|barang| barang.nama.to_lowercase().contains(&keyword))
        .collect();

    if hasil.is_empty() {
        println!("Barang tidak ditemukan.");
        return Ok(());
    }

    for barang in hasil {
        println!(
            "ID: {} | Nama: {} | Harga: Rp{}",
            barang.id, barang.nama, barang.harga
        );
    }

    Ok(())
}

fn tampilkan_menu() {
    println!("\n================================");
    println!("       APLIKASI CRUD RUST");
    println!("================================");
    println!("1. Tambah Barang");
    println!("2. Tampilkan Barang");
    println!("3. Ubah Barang");
    println!("4. Hapus Barang");
    println!("5. Cari Barang");
    println!("0. Keluar");
    println!("================================");
}

fn main() -> io::Result<()> {
    let mut daftar_barang = load_barang()?;

    println!("Aplikasi CRUD Rust dimulai.");
    println!("Data berhasil dimuat: {} barang.", daftar_barang.len());

    loop {
        tampilkan_menu();

        let pilihan = input("Pilih menu: ")?;

        match pilihan.as_str() {
            "1" => tambah_barang(&mut daftar_barang)?,

            "2" => tampilkan_barang(&daftar_barang),

            "3" => ubah_barang(&mut daftar_barang)?,

            "4" => hapus_barang(&mut daftar_barang)?,

            "5" => cari_barang(&daftar_barang)?,

            "0" => {
                println!("Aplikasi ditutup. Terima kasih!");
                break;
            }

            _ => {
                println!("Pilihan tidak tersedia.");
            }
        }
    }

    Ok(())
}
