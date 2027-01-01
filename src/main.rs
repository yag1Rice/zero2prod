use sqlx::postgres::PgPoolOptions;
use std::net::TcpListener;
use zero2prod::configuration::get_configuration;
use zero2prod::email_client::EmailClient;
use zero2prod::startup::run;
use zero2prod::telemetry::{get_subscriber, init_subscriber};

#[tokio::main]
//We need main to be asynchronous because await is an asynchronous operation, but main, the entrypoint of our binary, cannot be an asynchronous function
//-> Use #[tokio::main] to make main asynchronous
async fn main() -> Result<(), std::io::Error> {
    let subscriber = get_subscriber("zero2prod".to_string(), "info".to_string(), std::io::stdout);
    init_subscriber(subscriber);

    // Panic if we can't read configuration
    let configuration = get_configuration().expect("Failed to read configuration.");

    let connection_pool = PgPoolOptions::new()
        // connect_lazy returns a connection pool that will lazily establish connections to the database as needed.
        .acquire_timeout(std::time::Duration::from_secs(2))
        .connect_lazy_with(configuration.database.with_db());

    // Build an `EmailClient` using `configuration`
    let sender_email = configuration
        .email
        .sender_validation()
        .expect("Failed to validate sender email.");

    let timeout = configuration.email.timeout();

    // Moves `base_url` out of `configuration` (partial move), so it can't be used after this.
    // Rust tracks ownership per field: other fields (e.g. `configuration.application`) are still usable,
    // but `configuration` as a whole isn't, because it's now missing a field.
    let email_client = EmailClient::new(
        configuration.email.base_url,
        sender_email,
        configuration.email.authorization_token,
        timeout,
    );

    // We have removed the hard-coded `8000` - it's now coming from our settings!
    let address = format!(
        "{}:{}",
        configuration.application.host, configuration.application.port
    );

    // Bubble up the io::Error if we failed to bind the address
    // Otherwise call .await on our Server to start accepting incoming connections
    let listener = TcpListener::bind(address)?;
    run(listener, connection_pool, email_client)?.await

    // the ? operator is used for early error propagation. It lets you handle errors without writing a full match statement every time
    // If the operation is successful, it will return the value inside the Result. If it fails, it will return the error and exit the function early.
}

// https://chatgpt.com/share/e/6b21ee0e-9340-83ea-acfc-afc079a861d9
// https://chatgpt.com/share/e/6b21ee21-7738-83ea-ba8d-dae71712fc41
// Managing modules in Rust is confusing
