use crate::domain::{NewSubscriber, SubscriberEmail, SubscriberName};
use actix_web::{HttpResponse, web};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

// Struct representing the form data for subscribing a new user that is received from the HTML form which collects the user's name and email.
#[derive(serde::Deserialize)]
pub struct FormData {
    name: String,
    email: String,
}
// Actix-Web's Form::from_request extracts the HTTP request body and attempts
// to deserialize it into FormData using serde_urlencoded.
//
// serde_urlencoded is responsible for interpreting the URL-encoded content,
// including decoding percent-encoded characters (e.g., %40 into @) and
// converting '+' characters into spaces.
//
// #[derive(serde::Deserialize)] automatically generates the Deserialize
// trait implementation for FormData, allowing Serde to construct an
// instance of FormData by mapping the decoded data to its corresponding fields.
//
// It is important to note that Deserialize itself does not perform URL
// decoding. It is format-agnostic and defines how a Rust type can be
// constructed from a compatible deserializer.
//
// This separation of concerns allows the same FormData struct to be
// deserialized from different formats (e.g., JSON, YAML, or URL-encoded
// data) without changing its Deserialize implementation.

// Generally speaking, what do we gain by implementing TryFrom/TryInto?
// Nothing shiny, no new functionality - we are “just” making our intent clearer.
// We are spelling out “This is a type conversion!”.
impl TryFrom<FormData> for NewSubscriber {
    type Error = String;

    // try_from (and try_into) takes care of the conversion from our wire format (the url-decoded data collected from a HTML form) to our domain model (NewSubscriber);
    // Input value is consumed by the function, meaning it cannot be used after the conversion attempt.
    fn try_from(value: FormData) -> Result<Self, Self::Error> {
        // Self refers to the type implementing the trait, in this case NewSubscriber.
        let name = SubscriberName::parse(value.name)?; // Parse the name from the form data into a SubscriberName type and return an error if it fails.
        let email = SubscriberEmail::parse(value.email)?; // Parse the email from the form data into a SubscriberEmail type and return an error if it fails.
        Ok(NewSubscriber { email, name }) // In Rust, you can omit field names when creating a struct if the variable names match the struct's field names (field init shorthand).
    }
    // Try From is the the function that attempts to convert one type into another, returning a Result to indicate success or failure.
    // Try Into is the method version of TryFrom because it takes self as the input and returns a Result indicating success or failure.
}

// An async task can be suspended at an .await, letting other tasks run on the same thread.
// Holding a `span.enter()` guard across an .await is therefore wrong: the span stays entered
// while the task is suspended, so other tasks' logs can end up attached to it.
// `Instrument::instrument` avoids this by entering the span on each poll and exiting when the poll returns.
// `#[tracing::instrument]` handles this for us when applied to an async function.
#[tracing::instrument(
    name = "Adding a new subscriber",
    skip(form, db_conn_pool),
    fields(
        subscriber_email = %form.email,
        subscriber_name= %form.name
    )
)]

// actix-web uses a type-map to represent its application state: a HashMap that stores arbitrary data
// (using the Any type) against their unique type identifier (obtained via TypeId::of).
// web::Data, when a new request comes in, computes the TypeId of the type you specified in the
// signature (in our case PgPool) and checks if there is a record corresponding to it in the typemap.
// If there is one, it casts the retrieved Any value to the type you specified (TypeId is unique, nothing to worry about) and passes it to your handler
// It is an interesting technique to perform what in other language ecosystems might be referred to as dependency injection!!!!

// subscribe remains in charge of generating the HTTP response to the incoming HTTP request.
pub async fn subscribe(form: web::Form<FormData>, db_conn_pool: web::Data<PgPool>) -> HttpResponse {
    // `web::Form` is a wrapper around `FormData`
    // `form.0` gives us access to the underlying `FormData` which is consumed by the `try_into` conversion.
    let new_subscriber = match form.0.try_into() {
        Ok(valid_subscriber) => valid_subscriber,
        Err(_) => return HttpResponse::BadRequest().finish(),
        // The match type-checks because `return` is an expression of type `!` (never): it exits the function without producing a value, so it can be coerced to the type of the other arms.
    };

    // Through deref coercion, Rust automatically converts a reference to one type into a reference to another when the expected type calls for it.
    // This allows us to pass `&db_conn_pool` to `insert_subscriber` without worrying about the exact types.
    // This is because the web::Data types implement Deref, allowing us to pass references to the underlying types directly.
    // The rule is that if W: Deref<Target = T>, then &W can be coerced to &T. The compiler inserts the .deref() calls for you, as many as it needs
    // It only works on references.
    // If insert_subscriber took `db_conn_pool: PgPool` by value, passing `db_conn_pool` wouldn't compile:
    // it's a `web::Data<PgPool>`, and deref coercion only converts `&Data<PgPool>` to `&PgPool`, never owned values.
    match insert_subscriber(&new_subscriber, &db_conn_pool).await {
        Ok(_) => HttpResponse::Ok().finish(), // No semicolon here because we want to return the result of HttpResponse::Ok().finish() directly from the function
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

#[tracing::instrument(
    name = "Saving new subscriber details in the database",
    skip(subscriber, db_conn_pool)
)]
pub async fn insert_subscriber(
    subscriber: &NewSubscriber,
    db_conn_pool: &PgPool,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        INSERT INTO subscriptions (id, email, name, subscribed_at)
        VALUES ($1, $2, $3, $4)
        "#,
        Uuid::new_v4(),
        subscriber.email.as_ref(),
        subscriber.name.as_ref(),
        // `as_ref()` gives us a `&str` view of the validated name, in two steps:
        // 1. Auto-ref (done by the compiler): `as_ref` takes `&self`, but `subscriber.name` is a `SubscriberName`,
        //    so Rust borrows it for us: `subscriber.name` -> `&subscriber.name` (a `&SubscriberName`).
        // 2. `as_ref` (our `AsRef<str>` impl in domain.rs): takes that `&SubscriberName` and returns `&self.0`,
        //    a reference to the private inner `String`, which is coerced from `&String` to `&str`.
        // Equivalent to: AsRef::<str>::as_ref(&subscriber.name)
        // Nothing is moved or cloned: we only borrow the name for the query.
        Utc::now()
    )
    .execute(db_conn_pool)
    .await
    // This function can be used to pass through a successful result while handling an error.
    // This is useful when you want to log the error but still propagate it up the call stack
    // Essentially, you take in the Error result, log the error, and returns the original error e
    .map_err(|e| {
        tracing::error!("Failed to execute query: {:?}", e);
        e
    })?;
    // Using the `?` operator to return early if the function failed, returning a sqlx::Error
    // The `?` operator takes that resulting Result and if:
    // Ok(value) → unwraps the value and continues execution. (If the result is Ok(value), it unwraps the value and continues executing the function.)
    // Err(e) → immediately returns the error from the enclosing function (converting its type if necessary). (If the result is Err(e), it immediately returns the error from the enclosing function (converting the error type if necessary).)

    Ok(())
}
// insert_subscriber takes care of the database logic and it has no awareness of the surrounding
// web framework - i.e. we are not passing web::Form or web::Data wrappers as input types;

// before calling subscribe actix-web invokes the from_request method for all subscribe’s
// input arguments: in our case, Form::from_request;
// Form::from_request tries to deserialise the body into FormData according to the rules of URLencoding
// leveraging serde_urlencoded and the Deserialize implementation of FormData, automatically generated for us by #[derive(serde::Deserialize)];
// if Form::from_request fails, a 400 BAD REQUEST is returned to the caller. If it succeeds, subscribe is invoked and we return a 200 OK.
// -> Don't have to worry about manually parsing the body or returning a 400 BAD REQUEST ourselves.

// In Rust, automatic dereferencing (auto-deref) allows you to access the underlying value of a reference or smart pointer
// without explicitly using the dereference operator * in certain contexts.
// https://chatgpt.com/share/e/6b233798-f214-83ea-bf58-7dc1780aa210
// Using as_ref() on a smart pointer like web::Data<PgPool> returns a reference to the underlying value (PgPool in this case).
// It does this by doing an automatic dereference of the smart pointer (from web::Data to Arc<PgPool>) and then returning a reference to the value it points to using the as_ref() method of Arc.
// As_Ref: Converts this type into a shared reference of the (usually inferred) input type. For Arc<T>, as_ref() returns &T. For Option<T>, as_ref() returns Option<&T>. For Result<T, E>, as_ref() returns Result<&T, &E>.
// 1. Rust looks for an .as_ref() method on Data<PgPool>.
// 2. It doesn't find one.
// 3. Because Data<T> implements Deref<Target = Arc<T>>, Rust automatically dereferences it to Arc<PgPool>.
// 4. Rust finds .as_ref() on Arc<PgPool> and calls it, returning &PgPool

// Deref coercion: Satisfy an expected reference type
// Rust automatically applies deref coercion when a reference
// does not match the expected reference type.
//
// Form<T> implements Deref<Target = T>:
// &Form<FormData> -> &FormData
//
// Data<T> implements Deref<Target = Arc<T>>,
// and Arc<T> implements Deref<Target = T>:
// &Data<PgPool> -> &Arc<PgPool> -> &PgPool
//
// The compiler can apply multiple deref coercions to match
// the parameter types expected by insert_subscriber.
//
// No ownership transfer, cloning or allocation is required.
// let a = db_conn_pool.as_ref(); // &PgPool
// let b = &db_conn_pool;         // &Data<PgPool>
// - Auto-deref: Rust dereferences to find a method or field.
// - Deref coercion: Rust dereferences to satisfy an expected reference type.
// https://chatgpt.com/share/e/6b233888-a014-83e9-ab46-0dc59a9a8c05
// https://chatgpt.com/share/e/6b237829-6b10-83e9-9b07-465e0439f26f
// https://chatgpt.com/share/e/6b237cf6-8ff8-83e9-874c-7ba73e34745e
