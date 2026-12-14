use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, web};

// This function returns some type that implements the Responder trait (which is a trait that allows a type to be returned from a handler). 
// String implements the Responder trait, so we can return a String from this function.

// In Actix Web, greet needs to be asynchronous when used directly as a route handler with .to(greet)
// The idiomatic approach is to use async fn, even when the handler doesn't perform any asynchronous operations:
async fn greet(req: HttpRequest) -> impl Responder {
    let name = req.match_info().get("name").unwrap_or("World");
    format!("Hello {}!", name)
}

// We said that Responder is nothing more than a conversion trait into a HttpResponse. 
// Returning an instance of HttpResponse directly should work
async fn health_check() -> impl Responder {
    HttpResponse::Ok() // Returns a 200 OK response
}

#[tokio::main]
//We need main to be asynchronous because HttpServer::run is an asynchronous method but main, the entrypoint of our binary, cannot be an asynchronous function 
//-> Use #[tokio::main] to make main asynchronous
async fn main() -> Result<(), std::io::Error> {
    HttpServer::new(|| {
        App::new() // This creates a new Actix Web application. defines how incoming HTTP requests should be handled, including routing, middleware, and shared application state.
        .route("/", web::get().to(greet)) // the request should be passed to the handler if and only if its HTTP method is GET
        .route("/{name}", web::get().to(greet))
        .route("/health_check", web::get().to(health_check))
    })
    .bind("127.0.0.1:8000")? // This binds the server to the specified address and port. The ? operator is used to propagate any errors that may occur during binding.
    .run()
    .await
}