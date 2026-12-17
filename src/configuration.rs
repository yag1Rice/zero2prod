use secrecy::ExposeSecret;
use secrecy::Secret;

#[derive(serde::Deserialize)]
pub struct DatabaseSettings {
    pub username: String,
    pub password: Secret<String>,
    pub port: u16,
    pub host: String,
    pub database_name: String,
}

#[derive(serde::Deserialize)]
pub struct Settings {
    pub database: DatabaseSettings,
    pub application_port: u16,
}

pub fn get_configuration() -> Result<Settings, config::ConfigError> {
    // Initialize our configuration reader
    let mut settings = config::Config::default();

    // Add configuration values from a file named `configuration`.
    // It will look for any top-level file with an extension
    // that `config` knows how to parse: yaml, json, etc.
    settings.merge(config::File::with_name("config"))?;

    // Try to convert the configuration values it read into
    // our Settings type
    settings.try_into()
}

// Implement the DatabaseSettings struct with methods to construct a connection string for PostgreSQL
impl DatabaseSettings {
    pub fn connection_string(&self) -> Secret<String> {
        Secret::new(format!(
            "postgres://{}:{}@{}:{}/{}",
            self.username,
            self.password.expose_secret(),
            self.host,
            self.port,
            self.database_name
        ))
    }

    // Construct a connection string without specifying the database name -
    // This is useful for creating a new database, as you need to connect to the server without specifying a database first.
    pub fn connection_string_without_db(&self) -> Secret<String> {
        Secret::new(format!(
            "postgres://{}:{}@{}:{}",
            self.username,
            self.password.expose_secret(),
            self.host,
            self.port
        ))
    }
}
// In Rust, when declaring a method on a struct, self does not always have to be a reference.
// It depends on how you want the method to interact with the instance.
// There are three common ways to declare self: Syntax	Ownership	Purpose
// &self	Immutable borrow	Read the instance
// &mut self	Mutable borrow	Modify the instance
// self	Takes ownership	Consume the instance
// https://chatgpt.com/share/e/6b21f22f-2190-83ea-aaff-f7d338d39c67
