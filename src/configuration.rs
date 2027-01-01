use crate::domain::SubscriberEmail;
use secrecy::ExposeSecret;
use secrecy::Secret;
use serde_aux::field_attributes::deserialize_number_from_string;
use sqlx::ConnectOptions;
use sqlx::postgres::PgConnectOptions;

#[derive(serde::Deserialize)]
pub struct DatabaseSettings {
    pub username: String,
    pub password: Secret<String>,
    #[serde(deserialize_with = "deserialize_number_from_string")]
    // Deserialize the port from a string to a u16 from the configuration file or environment variable
    pub port: u16,
    pub host: String,
    pub database_name: String,
    // Determine if we demand the connection to be encrypted or not
    pub require_ssl: bool,
}

// group together all configuration values related to our application address as opposed to just using a single u16 for the port
#[derive(serde::Deserialize)]
pub struct ApplicationSettings {
    #[serde(deserialize_with = "deserialize_number_from_string")]
    pub port: u16,
    pub host: String,
}

/// The possible runtime environment for our application.
pub enum Environment {
    Local,
    Production,
}

// Implement the TryFrom trait for Environment to allow conversion from a String to an Environment enum variant
// This allows us to easily convert a string representation of the environment (e.g., "local" or "production") into the corresponding Environment variant.
// By implementing TryFrom, we can use the try_into() method to perform the conversion and handle any potential errors that may arise during the conversion process.
// .try_into converts a value from one type to another, returning a Result that indicates whether the conversion was successful or not.
// In this case, it allows us to convert a String into an Environment variant.
impl TryFrom<String> for Environment {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.to_lowercase().as_str() {
            "local" => Ok(Self::Local),
            "production" => Ok(Self::Production),
            other => Err(format!(
                "{} is not a supported environment. Use either `local` or `production`.",
                other
            )),
        }
    }
}

// Implement the Environment enum with a method to return its string representation
// If the environment is Local, it returns "local", and if it's Production, it returns "production" string.
impl Environment {
    pub fn as_str(&self) -> &'static str {
        match self {
            Environment::Local => "local",
            Environment::Production => "production",
        }
    }
}

#[derive(serde::Deserialize)]
pub struct EmailSettings {
    pub base_url: String,
    pub sender_email: String,
    // New (secret) configuration value!
    pub authorization_token: Secret<String>,
    pub timeout_milliseconds: u64,
}

impl EmailSettings {
    // Validate the sender email address and return a SubscriberEmail instance if valid.
    pub fn sender_validation(&self) -> Result<SubscriberEmail, String> {
        SubscriberEmail::parse(self.sender_email.clone())
    }

    // This method converts the timeout value from milliseconds to a `std::time::Duration` instance.
    pub fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_millis(self.timeout_milliseconds)
    }
}

#[derive(serde::Deserialize)]
pub struct Settings {
    pub database: DatabaseSettings,
    pub application: ApplicationSettings,
    pub email: EmailSettings,
}

pub fn get_configuration() -> Result<Settings, config::ConfigError> {
    // Initialize our configuration reader
    let mut settings = config::Config::default();

    let base_path = std::env::current_dir().expect("Failed to determine the current directory"); // Get the current working directory of the process
    let configuration_directory = base_path.join("configuration"); // Append the "configuration" directory to the base path (where the configuration files are stored)

    // Add base configuration values from a file named `base`.
    // It will look for any file with an extension that `config` knows how to parse: yaml, json, etc.
    // Read the "default" configuration file
    settings.merge(config::File::from(configuration_directory.join("base")).required(true))?;

    // Detect the running environment and default to `local` if unspecified.
    // We will use this to load either the `local` or `production` configuration file
    // The environment variable APP_ENVIRONMENT is set in the Dockerfile to production, so when we run the application inside a Docker container, it will use the production configuration file.
    let environment: Environment = std::env::var("APP_ENVIRONMENT")
        .unwrap_or_else(|_| "local".to_string())
        .try_into()
        .expect("Failed to parse APP_ENVIRONMENT.");

    // Layer on the environment-specific values (e.g., `local` or `production`) from a file named after the environment variable (APP_ENVIRONMENT).
    settings.merge(
        config::File::from(configuration_directory.join(environment.as_str())).required(true),
    )?;

    // Add in settings from environment variables (with a prefix of APP and '__' as separator)
    // E.g. `APP_APPLICATION__PORT=5001 would set `Settings.application.port`
    settings.merge(config::Environment::with_prefix("app").separator("__"))?;

    // Try to convert the configuration values it read into our Settings type
    settings.try_into()
}

// Implement the DatabaseSettings struct with methods to construct a connection string for PostgreSQL
impl DatabaseSettings {
    pub fn with_db(&self) -> PgConnectOptions {
        let options = self.without_db().database(&self.database_name); // Use the `database` method to specify the database name in the connection string
        options.log_statements(tracing::log::LevelFilter::Trace) // Log all SQL statements executed by the connection pool at the Trace level (previously it was set to Info level)
    }

    // Construct a connection string without specifying the database name -
    // This is useful for creating a new database, as you need to connect to the server without specifying a database first.
    pub fn without_db(&self) -> PgConnectOptions {
        let ssl_mode = if self.require_ssl {
            sqlx::postgres::PgSslMode::Require
        } else {
            // Try an encrypted connection, fallback to unencrypted if it fails
            sqlx::postgres::PgSslMode::Prefer
        }; // semicolon terminates the let statement and indicates that the value of ssl_mode is the result of the if expression

        PgConnectOptions::new()
            .host(&self.host)
            .username(&self.username)
            .password(self.password.expose_secret())
            .port(self.port)
            .ssl_mode(ssl_mode)
    }
}
// In Rust, when declaring a method on a struct, self does not always have to be a reference.
// It depends on how you want the method to interact with the instance.
// There are three common ways to declare self: Syntax	Ownership	Purpose
// &self	Immutable borrow	Read the instance
// &mut self	Mutable borrow	Modify the instance
// self	Takes ownership	Consume the instance
// https://chatgpt.com/share/e/6b21f22f-2190-83ea-aaff-f7d338d39c67
