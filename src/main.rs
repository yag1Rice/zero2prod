use zero2prod::run;
use std::net::TcpListener;


#[tokio::main]
//We need main to be asynchronous because await is an asynchronous operation, but main, the entrypoint of our binary, cannot be an asynchronous function 
//-> Use #[tokio::main] to make main asynchronous
async fn main() -> Result<(), std::io::Error> {
    // Bubble up the io::Error if we failed to bind the address
    // Otherwise call .await on our Server to start accepting incoming connections
    let listener = TcpListener::bind("127.0.0.1:8000")?;
    run(listener)?.await
    // the ? operator is used for early error propagation. It lets you handle errors without writing a full match statement every time
    // If the operation is successful, it will return the value inside the Result. If it fails, it will return the error and exit the function early.
}