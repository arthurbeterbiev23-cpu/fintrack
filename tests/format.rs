use app::services::format::rupiah;

#[laravel::test]
fn rupiah_formats_thousands_with_dot_separators() {
    assert_eq!(rupiah(1_000_000), "Rp1.000.000");
}

#[laravel::test]
fn rupiah_formats_zero_without_separators() {
    assert_eq!(rupiah(0), "Rp0");
}

#[laravel::test]
fn rupiah_formats_negative_values_without_overflow() {
    assert_eq!(rupiah(-1_000), "-Rp1.000");
}
