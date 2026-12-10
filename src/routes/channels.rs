use laravel::broadcast::Channels;

pub fn routes(_channel: &mut Channels) {
    // Tidak ada channel yang dipakai: siaran dimatikan lewat BROADCAST_CONNECTION=log.
    // Channel contoh lama mengizinkan siapa pun (`async || true`), jadi dihapus supaya
    // tidak menjadi pintu masuk yang terbuka saat Reverb kelak dinyalakan.
}
