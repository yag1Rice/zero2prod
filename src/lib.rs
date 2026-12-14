use actix_web::{web, App, HttpResponse, HttpServer};
use actix_web::dev::Server;
use std::net::TcpListener;

// In Actix Web, functions needs to be asynchronous when used directly as a route handler with .to(health_check).
// The idiomatic approach is to use async fn, even when the handler doesn't perform any asynchronous operations:
async fn health_check() -> HttpResponse {
    HttpResponse::Ok().finish() // Returns a 200 OK response
}

// We return `Server` and we dropped the `async` keyword
// We have no .await call, so it is not needed anymore.
// listener:  we will bind the port on our own with TcpListener and then hand that over to the HttpServer using listen
pub fn run(listener: TcpListener) -> Result<Server, std::io::Error> {
    let server = HttpServer::new(|| {
        App::new() // This creates a new Actix Web application. defines how incoming HTTP requests should be handled, including routing, middleware, and shared application state.
            .route("/health_check", web::get().to(health_check))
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
