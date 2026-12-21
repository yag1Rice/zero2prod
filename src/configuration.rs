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

// group together all configuration values related to our application address as opposed to just using a single u16 for the port
#[derive(serde::Deserialize)]
pub struct ApplicationSettings {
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
pub struct Settings {
    pub database: DatabaseSettings,
    pub application: ApplicationSettings,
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
    let environment: Environment = std::env::var("APP_ENVIRONMENT")
        .unwrap_or_else(|_| "local".to_string())
        .try_into()
        .expect("Failed to parse APP_ENVIRONMENT.");

    // Layer on the environment-specific values (e.g., `local` or `production`) from a file named after the environment variable (APP_ENVIRONMENT).
    settings.merge(
        config::File::from(configuration_directory.join(environment.as_str())).required(true),
    )?;

    // Try to convert the configuration values it read into our Settings type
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
