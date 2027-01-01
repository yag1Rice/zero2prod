use super::*;
use crate::domain::SubscriberEmail;
use claim::{assert_err, assert_ok};
use fake::faker::internet::en::SafeEmail;
use fake::faker::lorem::en::{Paragraph, Sentence};
use fake::{Fake, Faker};
use wiremock::matchers::{any, header, header_exists, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

// There is no out-of-the-box matcher that suits our needs - we need to implement our own!
// wiremock exposes a Match trait - everything that implements it can be used as a matcher in `given` and `and`
// Struct that implements the Match trait for matching the email body in the request.
struct SendEmailBodyMatcher;

impl wiremock::Match for SendEmailBodyMatcher {
    fn matches(&self, request: &Request) -> bool {
        // Try to parse the body as a JSON value
        let result: Result<serde_json::Value, _> = serde_json::from_slice(&request.body);

        if let Ok(body) = result {
            // Check that all the mandatory fields are populated without inspecting the field values
            body.get("From").is_some()
                && body.get("To").is_some()
                && body.get("Subject").is_some()
                && body.get("HtmlBody").is_some()
                && body.get("TextBody").is_some()
        } else {
            // If parsing failed, do not match the request
            false
        }
    }
}

// Generate fake email subject for testing purposes.
fn generate_subject() -> String {
    Sentence(1..2).fake()
}

// Generate fake email body for testing purposes.
fn generate_body() -> String {
    Paragraph(1..10).fake()
}

// Generate fake email address for testing purposes.
fn generate_email() -> SubscriberEmail {
    SubscriberEmail::parse(SafeEmail().fake()).expect("Fake email should be valid")
}

// Generate an email client for testing purposes to send emails to a specified base URL.
fn generate_email_client(base_url: String) -> EmailClient {
    EmailClient::new(
        base_url,
        generate_email(),
        Secret::new(Faker.fake()),
        std::time::Duration::from_millis(200),
    )
}

#[tokio::test]
async fn send_email_sends_the_expected_request() {
    // Arrange: Set up a mock server to simulate the email service.
    let mock_server = MockServer::start().await;

    // Initialize the email client with the mock server's URI which will be the base URL for sending emails.
    let email_client = generate_email_client(mock_server.uri());

    // We are setting up a mock server to expect any request and respond with a 200 OK status. It will take exactly one request.
    // We only match on the path ("/email"), not the full URL, because the base URL is checked implicitly:
    // the mock server only sees requests sent to its own address (e.g. http://127.0.0.1:54321). If the client
    // ignored `base_url` and sent the request elsewhere, `.expect(1)` would see 0 requests and the test would fail.
    Mock::given(header_exists("X-Postmark-Server-Token"))
        .and(header("Content-Type", "application/json"))
        .and(path("/email"))
        .and(method("POST"))
        // Match the email body using the custom matcher
        .and(SendEmailBodyMatcher)
        .respond_with(ResponseTemplate::new(200))
        .expect(1) // Expect exactly one request to match this mock. This is what is asserted at the end of the test.
        .mount(&mock_server)
        .await;

    // Act: Send the email using the email client.
    let _ = email_client
        .send_email(
            generate_email(),
            &generate_subject(),
            &generate_body(),
            &generate_body(),
        )
        .await;

    // Assert
    // Mock expectations are checked on drop
}

#[tokio::test]
async fn send_email_succeeds_if_the_server_returns_200() {
    // Arrange: Set up a mock server to simulate the email service.
    let mock_server = MockServer::start().await;

    let email_client = generate_email_client(mock_server.uri());

    // We do not copy in all the matchers we have in the other test.
    // The purpose of this test is not to assert on the request we
    // are sending out!
    // We add the bare minimum needed to trigger the path we want
    // to test in `send_email`.
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&mock_server)
        .await;

    // Act
    let outcome = email_client
        .send_email(
            generate_email(),
            &generate_subject(),
            &generate_body(),
            &generate_body(),
        )
        .await;

    // Assert
    assert_ok!(outcome);
}

#[tokio::test]
async fn send_email_fails_if_the_server_returns_500() {
    // Arrange: Set up a mock server to simulate the email service.
    let mock_server = MockServer::start().await;

    let email_client = generate_email_client(mock_server.uri());

    Mock::given(any())
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&mock_server)
        .await;

    // Act
    let outcome = email_client
        .send_email(
            generate_email(),
            &generate_subject(),
            &generate_body(),
            &generate_body(),
        )
        .await;

    // Assert
    assert_err!(outcome);
}

#[tokio::test]
async fn send_email_times_out_if_the_server_takes_too_long() {
    // Arrange: Set up a mock server to simulate the email service.
    let mock_server = MockServer::start().await;

    let email_client = generate_email_client(mock_server.uri());

    // Configure the mock server to respond with a 200 status code but with a long delay to simulate a slow server.
    let mock_server_response =
        ResponseTemplate::new(200).set_delay(std::time::Duration::from_secs(180));

    Mock::given(any())
        .respond_with(mock_server_response)
        .expect(1)
        .mount(&mock_server)
        .await;

    // Act
    let outcome = email_client
        .send_email(
            generate_email(),
            &generate_subject(),
            &generate_body(),
            &generate_body(),
        )
        .await;

    // Assert
    assert_err!(outcome);
}
