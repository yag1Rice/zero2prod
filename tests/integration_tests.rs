use once_cell::sync::Lazy;
use sqlx::{Connection, Executor, PgConnection, PgPool};
use std::net::TcpListener;
use uuid::Uuid;
use zero2prod::configuration::{DatabaseSettings, get_configuration};
use zero2prod::email_client::EmailClient;
use zero2prod::startup::run;
use zero2prod::telemetry::{get_subscriber, init_subscriber};

// Ensure that the `tracing` stack is only initialized once using `once_cell`
// Setting up subsriber for logging and tracing in tests.
static TRACING: Lazy<()> = Lazy::new(|| {
    let default_filter_level = "info".to_string();
    let subscriber_name = "test".to_string();
    // We cannot assign the output of `get_subscriber` to a variable based on the value of `TEST_LOG`
    // because the sink is part of the type returned by `get_subscriber`, therefore they are not the same type.
    // In Rust, an if/else expression must return the same type from both branches otherwise it will not compile
    // i.e. something like this will not compile: let subscriber = if std::env::var("TEST_LOG").is_ok() {
    //     get_subscriber(subscriber_name, default_filter_level, std::io::stdout)
    // } else {
    //     get_subscriber(subscriber_name, default_filter_level, std::io::sink)
    // };
    // The subscriber internally stores the writer factory, meaning its concrete type depends on the generic Sink parameter.

    if std::env::var("TEST_LOG").is_ok() {
        let subscriber = get_subscriber(subscriber_name, default_filter_level, std::io::stdout);
        init_subscriber(subscriber);
    } else {
        let subscriber = get_subscriber(subscriber_name, default_filter_level, std::io::sink);
        init_subscriber(subscriber);
    };
});

pub struct TestApp {
    pub address: String, // Holds the address of the application instance, allowing us to make HTTP requests to it in our tests (e.g., hhttp://127.0.0.1:XXXX)
    pub db_pool: PgPool, // Holds a connection pool to the database, allowing us to run queries against it in our tests
}

pub async fn configure_database(config: &DatabaseSettings) -> PgPool {
    // Create database
    let mut connection = PgConnection::connect_with(&(config.without_db()))
        .await
        .expect("Failed to connect to Postgres");

    connection
        .execute(format!(r#"CREATE DATABASE "{}";"#, config.database_name).as_str())
        .await
        .expect("Failed to create database.");

    // Migrate database (run migrations)
    let connection_pool = PgPool::connect_with(config.with_db())
        .await
        .expect("Failed to connect to Postgres.");

    sqlx::migrate!("./migrations")
        .run(&connection_pool)
        .await
        .expect("Failed to migrate the database");

    connection_pool // Return the connection pool to the caller so that they can use it to run queries against the database in their tests
    // No need for semicolon here because we are returning the value to the caller
}
// You might have noticed that we do not perform any clean-up step at the end of our tests - the logical
// databases we create are not being deleted. This is intentional: we could add a clean-up step, but our
// Postgres instance is used only for test purposes and it’s easy enough to restart it if after hundreds of
// test runs, performance starts to suffer due to the number of lingering

// Launch our application in the background
// We are also running tests, so it is not worth it to propagate errors: if we fail to perform the required setup we can just panic and crash all the things.
// Spin up an instance of our application and returns its address (i.e. http://localhost:XXXX)
// Function is async because we are using async operations inside it (e.g., connecting to the database)
async fn spawn_app() -> TestApp {
    // The first time `initialize` is invoked the code in `TRACING` is executed.
    // All other invocations will instead skip execution.
    Lazy::force(&TRACING);

    let listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind random port");

    // We retrieve the port assigned to us by the OS
    let port = listener.local_addr().unwrap().port();

    let address = format!("http://127.0.0.1:{}", port);

    let mut configuration = get_configuration().expect("Failed to read configuration.");

    configuration.database.database_name = Uuid::new_v4().to_string(); // Use a unique database name for each test case to avoid conflicts

    let connection_pool = configure_database(&configuration.database).await;

    let sender_email = configuration
        .email
        .sender_validation()
        .expect("Failed to validate sender email.");

    let timeout = configuration.email.timeout();

    let email_client = EmailClient::new(
        configuration.email.base_url,
        sender_email,
        configuration.email.authorization_token, // Pass argument from configuration
        timeout,
    );

    let server =
        run(listener, connection_pool.clone(), email_client).expect("Failed to bind address");
    // You need to clone connection_pool because you need to use it in two places that both require ownership:
    // 1) in the run function to start the server and 2) in the TestApp struct to allow tests to access the database.

    // Launch the server as a background task
    // tokio::spawn returns a handle to the spawned future,
    // but we have no use for it here, hence the non-binding let
    let _ = tokio::spawn(server);

    // We return the application address to the caller to make HTTP requests against it
    TestApp {
        address,
        db_pool: connection_pool,
    }
}

// `tokio::test` is the testing equivalent of `tokio::main`.
// It also spares you from having to specify the `#[test]` attribute.

// when a tokio runtime is shut down all tasks spawned on it are dropped. tokio::test spins up a new runtime at the beginning of each
// test case and they shut down at the end of each test case.
// In other words, good news - no need to implement any clean up logic to avoid leaking resources between test runs.
#[tokio::test]
async fn health_check_works() {
    // No .await, no .expect
    let address = spawn_app().await.address;

    // We need to bring in `reqwest` to perform HTTP requests against our application.
    let client = reqwest::Client::new();

    // Act (make a GET request to health_check endpoint)
    let response = client
        // Use the returned application address
        .get(format!("{}/health_check", &address))
        .send()
        .await
        .expect("Failed to execute request.");

    // Assert that the response is successful and is empty (no body)
    assert!(response.status().is_success());
    assert_eq!(Some(0), response.content_length());
}

#[tokio::test]
async fn subscribe_returns_a_200_for_valid_form_data() {
    // Arrange
    let app = spawn_app().await;
    let client = reqwest::Client::new();

    // Act
    let body = "name=le%20guin&email=ursula_le_guin%40gmail.com";
    let response = client
        .post(format!("{}/subscriptions", &app.address))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("Failed to execute request.");

    // Assert
    assert_eq!(200, response.status().as_u16());

    let saved = sqlx::query!("SELECT email, name FROM subscriptions",)
        .fetch_one(&app.db_pool) // randomly selects one row from the subscriptions table and returns it as a Subscription struct (since we only have one row in the table, it will return that row)
        .await
        .expect("Failed to fetch saved subscription.");

    assert_eq!(saved.email, "ursula_le_guin@gmail.com");
    assert_eq!(saved.name, "le guin")
}

#[tokio::test]
async fn subscribe_returns_a_400_when_data_is_missing() {
    // Arrange
    let app = spawn_app().await;
    let client = reqwest::Client::new();

    let test_cases = vec![
        ("name=le%20guin", "missing the email"),
        ("email=ursula_le_guin%40gmail.com", "missing the name"),
        ("", "missing both name and email"),
    ];

    // https://chatgpt.com/share/e/6b21840b-e254-83ea-8ede-7df1afe64964 Moving ownership of the string references and vec no longer owns them
    for (invalid_body, error_message) in test_cases {
        // Act
        let response = client
            .post(format!("{}/subscriptions", &app.address))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(invalid_body)
            .send()
            .await
            .expect("Failed to execute request.");

        // print!("{:?} {}", {}, test_cases.len()); Uncomment this line to cause the compiler error as mentioned in the chatgpt link above
        //     Error: borrow of moved value: `test_cases`
        // value borrowed here after move
        // health_check.rs(90, 42): `test_cases` moved due to this implicit call to `.into_iter()`
        // health_check.rs(83, 9): move occurs because `test_cases` has type `Vec<(&str, &str)>`, which does not implement the `Copy` trait
        // collect.rs(312, 18): `into_iter` takes ownership of the receiver `self`, which moves `test_cases`
        // health_check.rs(90, 42): consider iterating over a slice of the `Vec<(&str, &str)>`'s content to avoid moving into the `for` loop: `&`

        // Assert
        assert_eq!(
            400,
            response.status().as_u16(),
            // Additional customised error message on test failure
            "The API did not fail with 400 Bad Request when the payload was {}.",
            error_message
        );
    }
}

#[tokio::test]
async fn subscribe_returns_a_400_when_fields_are_present_but_invalid() {
    // Arrange
    let app = spawn_app().await;
    let client = reqwest::Client::new();

    let test_cases = vec![
        ("name=&email=ursula_le_guin%40gmail.com", "empty name"),
        ("name=Ursula&email=", "empty email"),
        ("name=Ursula&email=definitely-not-an-email", "invalid email"),
    ];

    for (body, error_description) in test_cases {
        // The iterator takes ownership of the vector and yields each tuple by value.
        // Consequently, you cannot use test_cases after the loop

        // Act
        let response = client
            .post(format!("{}/subscriptions", &app.address))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .await
            .expect("Failed to execute request.");

        // Assert
        assert_eq!(
            400,
            response.status().as_u16(),
            "The API did not return 400 Bad Request when the payload was {}.",
            error_description
        );
    }
}
