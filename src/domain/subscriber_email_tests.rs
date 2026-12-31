use super::*;
use claim::assert_err;
// We are importing the `SafeEmail` faker!
// We also need the `Fake` trait to get access to the`.fake` method on `SafeEmail`
// In Rust, importing a struct and importing a trait are two different things because a struct can have methods of its own, as well as methods provided by traits it implements.
use fake::Fake;
use fake::faker::internet::en::SafeEmail;
// More info about why you need to also import traits for the types you want to use their methods on: https://chatgpt.com/share/e/6b356ff3-c558-83ea-b7e9-9c32ce05dbac

#[test]
fn empty_string_is_rejected() {
    let email = "".to_string();
    assert_err!(SubscriberEmail::parse(email));
}
#[test]
fn email_missing_at_symbol_is_rejected() {
    let email = "ursuladomain.com".to_string();
    assert_err!(SubscriberEmail::parse(email));
}
#[test]
fn email_missing_subject_is_rejected() {
    let email = "@domain.com".to_string();
    assert_err!(SubscriberEmail::parse(email));
}

// A randomly generated, valid email address, used as input for property-based tests.
// We need our own type because quickcheck already implements `Arbitrary` for `String`,
// and that version produces random text, not valid emails.
// Both `Clone` and `Debug` are required by `quickcheck`
#[derive(Debug, Clone)]
struct ValidEmailFixture(String); // In testing, a fixture is the known, prepared data or setup that a test runs against. 

/// `Arbitrary` tells quickcheck how to create a random `ValidEmailFixture`.
impl quickcheck::Arbitrary for ValidEmailFixture {
    fn arbitrary<G: quickcheck::Gen>(g: &mut G) -> Self {
        // `g` is quickcheck's source of randomness. It can be passed to `fake_with_rng`
        // because every `Gen` is also an `Rng`, so quickcheck controls the randomness
        // while `fake_with_rng` handles producing a realistic email.
        let email = SafeEmail().fake_with_rng(g);
        Self(email)
    }
}

/// The macro turns this function into a `#[test]` that runs many times (100 by default).
/// For each run, quickcheck calls `ValidEmailFixture::arbitrary` to generate the argument.
#[quickcheck_macros::quickcheck]
fn valid_emails_are_parsed_successfully(valid_email: ValidEmailFixture) -> bool {
    SubscriberEmail::parse(valid_email.0).is_ok()
}
