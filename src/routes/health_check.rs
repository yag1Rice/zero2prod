use actix_web::{HttpResponse};

// In Actix Web, functions needs to be asynchronous when used directly as a route handler with (e.g., .to(health_check)).
// The idiomatic approach is to use async fn, even when the handler doesn't perform any asynchronous operations:
pub async fn health_check() -> HttpResponse {
    HttpResponse::Ok().finish() // Returns a 200 OK response
}
// We were returning `impl Responder` at the very beginning.
// We are now spelling out the type explicitly given that we have
// become more familiar with `actix-web`.
// There is no performance difference! Just a stylistic choice :)
