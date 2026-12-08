use laravel::crypt;

/// Enkripsi kolom catatan dengan AES-256 (APP_KEY). Nilai lama yang masih
/// plaintext tetap bisa dibaca lewat fallback saat dekripsi gagal.
pub fn enkripsi_catatan(nilai: Option<String>) -> Option<String> {
    let nilai = nilai?;
    let bersih = nilai.trim();

    if bersih.is_empty() {
        return None;
    }

    match crypt::encrypt_string(bersih) {
        Ok(terenkripsi) => Some(terenkripsi),
        Err(_) => Some(bersih.to_owned()),
    }
}

/// Membuka nilai terenkripsi; bila bukan ciphertext (data lama), kembalikan apa adanya.
pub fn buka(nilai: Option<String>) -> Option<String> {
    let nilai = nilai?;

    match crypt::decrypt_string(&nilai) {
        Ok(terbuka) => Some(terbuka),
        Err(_) => Some(nilai),
    }
}

pub fn buka_str(nilai: String) -> String {
    buka(Some(nilai)).unwrap_or_default()
}

/// Enkripsi wajib untuk data PII (IP / user agent). Gagal = string kosong,
/// supaya login tidak ikut gagal hanya karena pencatatan audit.
pub fn enkripsi_pii(nilai: Option<String>) -> Option<String> {
    let nilai = nilai?;
    if nilai.trim().is_empty() {
        return None;
    }
    crypt::encrypt_string(nilai.trim()).ok()
}
