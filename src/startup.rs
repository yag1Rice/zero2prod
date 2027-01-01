use crate::{
    email_client::EmailClient,
    routes::{health_check, subscribe},
};
use actix_web::{App, HttpServer, dev::Server, web};
use sqlx::PgPool;
use std::net::TcpListener;
use tracing_actix_web::TracingLogger;
// We return `Server` and we dropped the `async` keyword
// We have no .await call, so it is not needed anymore.
// listener:  we will bind the port on our own with TcpListener and then hand that over to the HttpServer using listen
pub fn run(
    listener: TcpListener,
    dp_conn_pool: PgPool,
    email_client: EmailClient,
) -> Result<Server, std::io::Error> {
    // Wrap the connection in a smart pointer (web::Data) to share it across the application state.
    let connection = web::Data::new(dp_conn_pool);

    // Wrap the email client in a smart pointer (web::Data) to share it across the application state.
    let email_client = web::Data::new(email_client);

    let server = HttpServer::new(move || {
        // This creates a new Actix Web application factory.
        // The closure is called for each thread that the server runs on, allowing you to create a new instance of your application for each thread.
        // Actix Web uses multiple worker threads to handle incoming HTTP requests concurrently. Each worker needs its own application instance.
        // In Rust, the move keyword forces a closure to capture variables from its surrounding scope by value rather than by reference.
        // https://chatgpt.com/share/e/6b21f85c-da2c-83ea-990e-193bd56cc530

        App::new() // This creates a new Actix Web application. defines how incoming HTTP requests should be handled, including routing, middleware, and shared application state.
            // Middlewares are added using the `wrap` method on `App`
            .wrap(TracingLogger::default()) // drop-in replacement of actix-web’s Logger, just based on tracing instead of log
            //tracing-actix-web generates a unique identifier for each incoming request, the request id.
            // When TracingLogger creates the root request span, it records request_id on that span.
            // Any child spans created during the request have access to that parent span context.
            .route("/health_check", web::get().to(health_check))
            .route("/subscriptions", web::post().to(subscribe))
            // Register the connection as part of the application state. Get a pointer copy and attach it to the application state
            .app_data(connection.clone()) // You can add information to the application state using the app_data method on App.
            .app_data(email_client.clone()) // Add the email client to the application state as well.
    })
    .listen(listener)? // This binds the server to the specified address and port from the listener. The ? operator is used to propagate any errors that may occur during binding.
    .run();

    Ok(server)
    // In Actix Web, Server is essentially a Future that represents the running HTTP server.
    // More precisely, Server is a struct that implements the Future trait.
    // When you call .await on a Server, it will start listening on the address we specified indefinitely:
    // it will handle incoming requests as they arrive, but it will never shutdown or “complete” on its own.
    // This is why we need to call .await on the Server in main.rs, to start the server and keep it running until the program is terminated.
    // And this is why it can be passed to tokio::spawn in tests/health_check.rs, to run the server in the background while we perform our tests.
}
