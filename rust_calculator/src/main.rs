use std::io::{self, Write};

fn input(prompt: &str) -> io::Result<String> {
    print!("{prompt}");
    io::stdout().flush()?;

    let mut value = String::new();
    io::stdin().read_line(&mut value)?;

    Ok(value.trim().to_string())
}

fn baca_angka(prompt: &str) -> io::Result<f64> {
    loop {
        let value = input(prompt)?;

        match value.parse::<f64>() {
            Ok(number) if number.is_finite() => {
                return Ok(number);
            }
            _ => {
                println!("Input tidak valid. Masukkan angka yang benar.");
            }
        }
    }
}

fn hitung(operasi: &str, a: f64, b: f64) -> Option<f64> {
    let hasil = match operasi {
        "+" => a + b,
        "-" => a - b,
        "*" => a * b,
        "/" => {
            if b == 0.0 {
                println!("Error: Tidak bisa membagi dengan nol!");
                return None;
            }

            a / b
        }
        "%" => {
            if b == 0.0 {
                println!("Error: Modulus dengan nol tidak diperbolehkan!");
                return None;
            }

            a % b
        }
        "^" => a.powf(b),
        _ => {
            println!("Operasi tidak dikenal.");
            return None;
        }
    };

    if !hasil.is_finite() {
        println!("Error: Hasil berada di luar rentang angka yang didukung.");
        return None;
    }

    Some(hasil)
}

fn tampilkan_menu() {
    println!("\n================================");
    println!("       RUST CALCULATOR");
    println!("================================");
    println!("1. Penjumlahan (+)");
    println!("2. Pengurangan (-)");
    println!("3. Perkalian (*)");
    println!("4. Pembagian (/)");
    println!("5. Modulus (%)");
    println!("6. Pangkat (^)");
    println!("7. Akar Kuadrat (√)");
    println!("8. Riwayat Perhitungan");
    println!("0. Keluar");
    println!("================================");
}

fn operasi_dua_angka(simbol: &str, riwayat: &mut Vec<String>) -> io::Result<()> {
    println!("\n===== OPERASI {simbol} =====");

    let a = baca_angka("Masukkan angka pertama: ")?;
    let b = baca_angka("Masukkan angka kedua: ")?;

    if let Some(hasil) = hitung(simbol, a, b) {
        println!("\nHasil: {a} {simbol} {b} = {hasil}");

        riwayat.push(format!("{a} {simbol} {b} = {hasil}"));
    }

    Ok(())
}

fn akar_kuadrat(riwayat: &mut Vec<String>) -> io::Result<()> {
    println!("\n===== AKAR KUADRAT =====");

    let angka = baca_angka("Masukkan angka: ")?;

    if angka < 0.0 {
        println!(
            "Error: Tidak dapat menghitung akar kuadrat bilangan negatif dalam bilangan real."
        );
        return Ok(());
    }

    let hasil = angka.sqrt();

    println!("√{angka} = {hasil}");

    riwayat.push(format!("√{angka} = {hasil}"));

    Ok(())
}

fn tampilkan_riwayat(riwayat: &[String]) {
    println!("\n===== RIWAYAT PERHITUNGAN =====");

    if riwayat.is_empty() {
        println!("Belum ada riwayat perhitungan.");
        return;
    }

    for (index, item) in riwayat.iter().enumerate() {
        println!("{}. {}", index + 1, item);
    }
}

fn main() -> io::Result<()> {
    let mut riwayat: Vec<String> = Vec::new();

    println!("Selamat datang di Rust Calculator!");

    loop {
        tampilkan_menu();

        let pilihan = input("Pilih operasi: ")?;

        match pilihan.as_str() {
            "1" => operasi_dua_angka("+", &mut riwayat)?,
            "2" => operasi_dua_angka("-", &mut riwayat)?,
            "3" => operasi_dua_angka("*", &mut riwayat)?,
            "4" => operasi_dua_angka("/", &mut riwayat)?,
            "5" => operasi_dua_angka("%", &mut riwayat)?,
            "6" => operasi_dua_angka("^", &mut riwayat)?,
            "7" => akar_kuadrat(&mut riwayat)?,
            "8" => tampilkan_riwayat(&riwayat),

            "0" => {
                println!("Terima kasih telah menggunakan Rust Calculator!");
                break;
            }

            _ => {
                println!("Pilihan tidak tersedia. Silakan coba lagi.");
            }
        }
    }

    Ok(())
}
