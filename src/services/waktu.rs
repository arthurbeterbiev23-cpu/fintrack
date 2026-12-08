use laravel::time::{Dates, ToSpan, civil::Date, ZonedDateTime};

/// Satu-satunya tempat konversi waktu ke zona Asia/Jakarta.
/// Database dan `laravel::now()` memakai UTC, jadi tanggal "hari ini"
/// harus selalu dihitung lewat helper ini.
pub const ZONA: &str = "Asia/Jakarta";

pub fn sekarang() -> ZonedDateTime {
    laravel::now()
        .in_tz(ZONA)
        .expect("zona waktu Asia/Jakarta tersedia di Jiff")
}

pub fn hari_ini() -> Date {
    sekarang().date()
}

pub fn tahun_ini() -> i32 {
    i32::from(hari_ini().year())
}

pub fn bulan_ini() -> i32 {
    i32::from(hari_ini().month())
}

pub fn awal_bulan(tahun: i32, bulan: i32) -> Date {
    laravel::time::civil::date(tahun as i16, bulan as i8, 1)
}

pub fn akhir_bulan(tahun: i32, bulan: i32) -> Date {
    let (tahun_berikut, bulan_berikut) = if bulan >= 12 {
        (tahun + 1, 1)
    } else {
        (tahun, bulan + 1)
    };

    awal_bulan(tahun_berikut, bulan_berikut).minus(1.day())
}

pub fn label_bulan(bulan: i32) -> &'static str {
    match bulan {
        1 => "Januari",
        2 => "Februari",
        3 => "Maret",
        4 => "April",
        5 => "Mei",
        6 => "Juni",
        7 => "Juli",
        8 => "Agustus",
        9 => "September",
        10 => "Oktober",
        11 => "November",
        12 => "Desember",
        _ => "-",
    }
}

pub fn nama_hari(tanggal: Date) -> &'static str {
    match tanggal.weekday() {
        laravel::time::Weekday::Monday => "Senin",
        laravel::time::Weekday::Tuesday => "Selasa",
        laravel::time::Weekday::Wednesday => "Rabu",
        laravel::time::Weekday::Thursday => "Kamis",
        laravel::time::Weekday::Friday => "Jumat",
        laravel::time::Weekday::Saturday => "Sabtu",
        laravel::time::Weekday::Sunday => "Minggu",
    }
}

/// Contoh: "Senin, 8 Desember 2026".
pub fn tanggal_panjang(tanggal: Date) -> String {
    format!(
        "{} {} {}",
        nama_hari(tanggal),
        tanggal_indonesia(tanggal),
        tanggal.year()
    )
}

/// Contoh: "8 Desember 2026".
pub fn tanggal_indonesia(tanggal: Date) -> String {
    format!(
        "{} {}",
        tanggal.day(),
        label_bulan(i32::from(tanggal.month()))
    )
}

/// Contoh: "8 Des 2026".
pub fn tanggal_singkat(tanggal: Date) -> String {
    const SINGKAT: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
    ];
    let bulan = usize::from(tanggal.month() as u8).clamp(1, 12);
    format!("{} {} {}", tanggal.day(), SINGKAT[bulan - 1], tanggal.year())
}

/// Format untuk atribut `value` pada `<input type="date">`.
pub fn tanggal_iso(tanggal: Date) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        tanggal.year(),
        tanggal.month(),
        tanggal.day()
    )
}

/// Filter Jinja: mengubah tanggal ISO ("2026-12-08") menjadi "8 Des 2026".
pub fn tanggal_indo_filter(nilai: String) -> String {
    match Date::strptime("%Y-%m-%d", &nilai) {
        Ok(tanggal) => tanggal_singkat(tanggal),
        Err(_) => nilai,
    }
}

/// Jumlah hari dalam rentang inklusif, dipakai untuk rata-rata jajan per hari.
pub fn jumlah_hari(mulai: Date, sampai: Date) -> i64 {
    let hari = sampai
        .since((laravel::time::Unit::Day, mulai))
        .map(|span| i64::from(span.get_days()))
        .unwrap_or(0);

    (hari + 1).max(1)
}
