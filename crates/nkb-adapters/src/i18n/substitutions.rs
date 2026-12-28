//! The words for the text services of the system that may have changed a typed
//! value (`D139`).

use nkb_core::substitutions::Substitutions;

use crate::language::said;

use super::fill;

/// One text service, or how the last one is joined to the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Service {
    Capitalization,
    Period,
    Quotes,
    Joined,
}

fn pattern_service(service: Service) -> &'static str {
    said!(match service {
        Service::Capitalization => "the first letter of a sentence made a capital",
        Service::Period => "a period added after two spaces",
        Service::Quotes => "straight quotes made curly",
        Service::Joined => "{others} and {last}",
    })
}

/// The text services that may have changed a value, ready to stand inside a
/// sentence: "a period added after two spaces and straight quotes made curly".
/// Nothing set gives an empty text, which no sentence asks for.
#[must_use]
pub fn substitution_names(services: Substitutions) -> String {
    let names: Vec<&str> = [
        (services.capitalization, Service::Capitalization),
        (services.period, Service::Period),
        (services.quotes, Service::Quotes),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, service)| pattern_service(service))
    .collect();
    match names.as_slice() {
        [] => String::new(),
        [only] => (*only).to_owned(),
        [others @ .., last] => fill(
            pattern_service(Service::Joined),
            &[("others", &others.join(", ")), ("last", last)],
        ),
    }
}

/// The sentence for the services that may have changed a value: `pattern` with
/// its `{what}` filled.
pub(super) fn sentence(pattern: &str, services: Substitutions) -> String {
    fill(pattern, &[("what", &substitution_names(services))])
}
