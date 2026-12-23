//! E-mail and web addresses of exactly the length asked for.
//!
//! Every one is in `example.com`, which RFC 2606 keeps for examples: no
//! address made here belongs to anybody, and none can be written to.
//!
//! # Why a long e-mail address grows by its domain
//!
//! The part before the at sign may have 64 characters and no more (RFC 5321,
//! 4.5.3.1.1), and one label of a domain 63 (RFC 1035, 2.3.4). An address made
//! long by its first part alone would be refused for that, and the refusal
//! would say nothing about the limit under test. So past 64 the address grows
//! by subdomains.

/// The most characters before the at sign.
pub(super) const MAX_LOCAL: u32 = 64;

/// The most characters of an address mail can be sent to: the path of RFC 5321
/// (4.5.3.1.3) has 256 with the two angle brackets around it.
pub(super) const MAX_EMAIL: u32 = 254;

/// The at sign and the domain every address ends with.
const DOMAIN: &str = "@example.com";

/// What every web address starts with.
pub(super) const URL_START: &str = "https://example.com/";

/// The letter that fills an address.
const LETTER: &str = "a";

/// A label of a subdomain with its dot: the longest is 63 letters and a dot.
const LONGEST_LABEL: u32 = 64;

/// How many characters a text of this module's own has. Each is ASCII and
/// short.
const fn length_of(text: &str) -> u32 {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the two texts above, both under thirty characters"
    )]
    {
        text.len() as u32
    }
}

/// The shortest e-mail address: one letter before the at sign.
pub(super) const SHORTEST_EMAIL: u32 = 1 + length_of(DOMAIN);

/// The shortest web address: the host with nothing after it.
pub(super) const SHORTEST_URL: u32 = length_of(URL_START);

/// How many characters go before the at sign and how many into subdomains, for
/// an address of `length`. `None` for a length no address has.
pub(super) const fn email_parts(length: u32) -> Option<(u32, u32)> {
    if length < SHORTEST_EMAIL {
        return None;
    }
    let free = length - length_of(DOMAIN);
    if free <= MAX_LOCAL {
        return Some((free, 0));
    }
    let subdomains = free - MAX_LOCAL;
    // A label is at least one letter and its dot, so one character alone
    // makes none: it is taken from before the at sign.
    if subdomains % LONGEST_LABEL == 1 {
        Some((MAX_LOCAL - 1, subdomains + 1))
    } else {
        Some((MAX_LOCAL, subdomains))
    }
}

/// How long the address of these parts is.
pub(super) const fn email_length(local: u32, subdomains: u32) -> u32 {
    local + subdomains + length_of(DOMAIN)
}

/// The address of these parts.
pub(super) fn email(local: u32, subdomains: u32) -> String {
    let letters = |count: u32| LETTER.repeat(count as usize);
    let mut address = letters(local);
    let (before, domain) = DOMAIN.split_at(1);
    address.push_str(before);
    let mut left = subdomains;
    while left > 0 {
        let label = left.min(LONGEST_LABEL);
        address.push_str(&letters(label - 1));
        address.push('.');
        left -= label;
    }
    address.push_str(domain);
    address
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    #[test]
    fn an_address_has_exactly_the_length_asked_for_and_parts_mail_allows() {
        assert_eq!(email_parts(SHORTEST_EMAIL - 1), None);
        assert_eq!(email(1, 0), "a@example.com");
        for length in SHORTEST_EMAIL..=600 {
            let (local, subdomains) = email_parts(length).expect("long enough");
            let address = email(local, subdomains);
            assert_eq!(address.len(), length as usize, "{address}");
            assert_eq!(email_length(local, subdomains), length);
            let (before, domain) = address.split_once('@').expect("one at sign");
            assert!((1..=64).contains(&before.len()), "{address}");
            assert!(
                domain
                    .split('.')
                    .all(|label| (1..=63).contains(&label.len())),
                "{address}"
            );
            assert!(domain.ends_with("example.com"), "{address}");
        }
    }
}
