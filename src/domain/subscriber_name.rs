use unicode_segmentation::UnicodeSegmentation;
// An extension trait to provide the `graphemes` method on `String` and `&str`

// A newtype wrapper for subscriber names, ensuring they are validated and encapsulated.
// This is a tuple struct with a single field, used to wrap the underlying `String`.
// SubscriberName is a proper new type, not just an alias - it does not inherit any of the methods available on String
//and trying to assign a String to a variable of type SubscriberName will trigger a compiler error

// The inner field of SubscriberName, according to our current definition, is private: it can only be
// accessed from code within our domain module according to Rust’s visibility rules.
#[derive(Debug)]
pub struct SubscriberName(String);

impl SubscriberName {
    /// Returns an instance of `SubscriberName` if the input satisfies all
    /// our validation constraints on subscriber names. It panics otherwise.
    /// We can therefore assert that any instance of SubscriberName will satisfy all our validation constraints.
    pub fn parse(name: String) -> Result<Self, String> {
        // `.trim()` returns a view over the input `s` without trailing whitespace-like characters.
        // `.is_empty` checks if the view contains any character
        let is_empty_or_whitespace = name.trim().is_empty();

        // A grapheme is defined by the Unicode standard as a "user-perceived" character: `å` is a single grapheme, but it is composed of two characters (`a` and `̊`).
        // `graphemes` returns an iterator over the graphemes in the input `s`. `true` specifies that we want to use the extended grapheme definition set, the recommended one

        let is_too_long = name.graphemes(true).count() > 256;

        // Iterate over all characters in the input `s` to check if any of them matches one of the characters in the forbidden array.
        let forbidden_chars = ['/', '(', ')', '"', '<', '>', '\\', '{', '}'];
        let has_forbidden_char = name.chars().any(|c| forbidden_chars.contains(&c));
        //any() takes a closure that returns true or false.
        //It applies this closure to each element of the iterator, and if any of them return true, then so does any(). If they all return false, it returns false

        if is_empty_or_whitespace || is_too_long || has_forbidden_char {
            Err(format!("{} is not a valid subscriber name.", name))
        } else {
            // The name is valid, so we can proceed to create the `SubscriberName` instance.
            Ok(Self(name))
        }
    }
}

// Provides a way to access the inner string of the `SubscriberName` without exposing it directly. AsRef<str> allows us to get a reference to the inner string without exposing it directly
// Basically, it allows us to take a reference of SubscriberName and get a reference to the inner string without exposing it directly.
// More info: https://chatgpt.com/share/e/6b344f59-ff14-83ea-838e-9d335838d301
impl AsRef<str> for SubscriberName {
    fn as_ref(&self) -> &str {
        // The caller gets a shared reference to the inner string.
        // This gives the caller **read-only** access, they have no way to compromise our invariants!
        &self.0
    }
}

// This creates a child module for the domain tests which are defined in `domain_tests.rs` without having to make its own module declaration.
// More info: https://chatgpt.com/share/e/6b34c4f0-55cc-83ea-824a-ef85ee4eefe3
#[cfg(test)]
#[path = "subscriber_name_tests.rs"]
mod subscriber_name_tests;
