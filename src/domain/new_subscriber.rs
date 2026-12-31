use crate::domain::{SubscriberEmail, SubscriberName}; // Import the SubscriberName and SubscriberEmail types from the domain module to use them in the NewSubscriber struct.

pub struct NewSubscriber {
    pub email: SubscriberEmail,
    pub name: SubscriberName,
}
