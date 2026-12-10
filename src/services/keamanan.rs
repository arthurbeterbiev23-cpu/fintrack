use laravel::crypt;

/// Enkripsi kolom catatan dengan AES-256 (APP_KEY).
///
/// Fail-closed: kalau enkripsi gagal, penyimpanan dibatalkan dan error dicatat ke log.
/// Catatan sensitif tidak boleh diam-diam tersimpan sebagai plaintext.
pub fn enkripsi_catatan(nilai: Option<String>) -> laravel::Result<Option<String>> {
    let Some(nilai) = nilai else {
        return Ok(None);
    };
    let bersih = nilai.trim();

    if bersih.is_empty() {
        return Ok(None);
    }

    match crypt::encrypt_string(bersih) {
        Ok(terenkripsi) => Ok(Some(terenkripsi)),
        Err(error) => {
            // Fail-closed: lebih baik penyimpanan gagal daripada catatan tersimpan sebagai
            // plaintext. Detail error masuk log, pengguna melihat halaman 500.
            tracing::error!(%error, "enkripsi catatan gagal; penyimpanan dibatalkan");
            Err(laravel::abort(500))
        }
    }
}

/// Apakah nilai ini ciphertext buatan framework (payload base64 `{"iv":...`)?
fn tampak_terenkripsi(nilai: &str) -> bool {
    nilai.starts_with("eyJpdiI6")
}

/// Membuka nilai terenkripsi.
///
/// Data lama yang masih plaintext dikembalikan apa adanya. Ciphertext yang gagal dibuka
/// (misalnya APP_KEY berganti tanpa `APP_PREVIOUS_KEYS`) ditandai jelas, bukan ditampilkan
/// mentah sebagai teks acak.
pub fn buka(nilai: Option<String>) -> Option<String> {
    let nilai = nilai?;

    match crypt::decrypt_string(&nilai) {
        Ok(terbuka) => Some(terbuka),
        Err(error) => {
            if tampak_terenkripsi(&nilai) {
                tracing::warn!(%error, "catatan tidak bisa didekripsi; cek APP_PREVIOUS_KEYS");
                Some("[catatan tidak dapat dibuka]".to_owned())
            } else {
                Some(nilai)
            }
        }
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
    match crypt::encrypt_string(nilai.trim()) {
        Ok(terenkripsi) => Some(terenkripsi),
        Err(error) => {
            tracing::error!(%error, "enkripsi PII gagal; nilai tidak dicatat");
            None
        }
    }
}
