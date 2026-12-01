const SEPARATOR: char = '@';

pub fn normalise(input: &str) -> String {
    input.trim().to_lowercase()
}

pub fn is_usable(address: &str) -> bool {
    if address
        .chars()
        .any(|letter| letter.is_whitespace() || letter.is_control())
    {
        return false;
    }
    let mut parts = address.split(SEPARATOR);
    matches!(
        (parts.next(), parts.next(), parts.next()),
        (Some(local), Some(domain), None) if !local.is_empty() && !domain.is_empty()
    )
}
