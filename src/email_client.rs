use crate::domain::SubscriberEmail;
use reqwest::{Client, Url};
use secrecy::{ExposeSecret, Secret};

pub struct EmailClient {
    http_client: Client, // The HTTP client used to send requests to the email service (cloning this is cloning a pointer to the underlying client almost like Arc)
    base_url: Url,       // The base URL of the email service
    sender: SubscriberEmail, // The email address of the sender
    authorization_token: Secret<String>,
}

#[derive(serde::Serialize)] // Derive the Serialize trait for the SendEmailRequest struct so it can be converted to JSON
#[serde(rename_all = "PascalCase")] // Rename all fields to PascalCase for JSON serialization
//<'a> declares a generic parameter, like <T>, but it stands for a region of code where a borrow is valid rather than a type.
// Lifetime parameters always start with an apostrophe, `'`
// This struct holds borrowed data, so it must not outlive the data it borrows.
struct SendEmailRequest<'a> {
    from: &'a str,
    to: &'a str,
    subject: &'a str,
    html_body: &'a str,
    text_body: &'a str,
}
// A string slice is a just pointer to a memory buffer owned by somebody else. To store a reference in
// a struct we need to add a lifetime parameter: it keeps track of how long those references are valid
// for - it’s the compiler’s job to make sure that references do not stay around longer than the memory
// buffer they point to!

//These fields can all live for different lengths of time, yet they share one 'a.
//That works because a longer borrow can be used where a shorter one is expected. The compiler picks an 'a during which all five are valid, so the shortest-lived borrow sets the limit.
// Here, recipient is dropped when send_email ends, so request_body can't outlive the function. That's fine, because it's only used inside it.

impl EmailClient {
    pub fn new(
        base_url: String,
        sender: SubscriberEmail,
        authorization_token: Secret<String>,
        timeout: std::time::Duration,
    ) -> Self {
        Self {
            // Build the global HTTP client with the specified timeout.
            http_client: Client::builder()
                .timeout(timeout)
                .build()
                .expect("Failed to build HTTP client"),
            base_url: Url::parse(&base_url).expect("Invalid base URL"),
            sender,
            authorization_token,
        }
    }

    // We expect send_email to be an asynchronous function, given that we will be performing I/O to talk to a remote server.
    pub async fn send_email(
        &self,
        recipient: SubscriberEmail,
        subject: &str,
        html_body: &str,
        text_body: &str,
    ) -> Result<(), reqwest::Error> {
        let url = self.base_url.join("email").expect("Invalid URL");

        let request_body = SendEmailRequest {
            from: self.sender.as_ref(),
            to: recipient.as_ref(),
            subject: subject,
            html_body: html_body,
            text_body: text_body,
        };

        self.http_client
            .post(url)
            .header(
                "X-Postmark-Server-Token",
                self.authorization_token.expose_secret(),
            )
            .json(&request_body)
            .send()
            .await?
            .error_for_status()?; // Turn a response into an error if the server returned an error otherwise return Ok(())

        Ok(())
    }
}

#[cfg(test)]
#[path = "email_client_tests.rs"]
mod email_client_tests;
