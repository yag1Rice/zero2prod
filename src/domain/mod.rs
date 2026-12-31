// Register these modules to make them available for use in other parts of the crate
mod new_subscriber;
mod subscriber_email;
mod subscriber_name;

// Re-export the types from the submodules so they can be used directly from the `domain` module via `use crate::domain::SubscriberName;` and `use crate::domain::NewSubscriber;`
pub use new_subscriber::NewSubscriber;
pub use subscriber_email::SubscriberEmail;
pub use subscriber_name::SubscriberName;
