pub fn rupiah(amount: i64) -> String {
    let negative = amount < 0;
    let digits = i128::from(amount).abs().to_string();
    let mut formatted = String::with_capacity(digits.len() + digits.len() / 3);

    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            formatted.push('.');
        }

        formatted.push(digit);
    }

    if negative {
        format!("-Rp{formatted}")
    } else {
        format!("Rp{formatted}")
    }
}
