use actix_web::{HttpResponse, web};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(serde::Deserialize)]
pub struct FormData {
    name: String,
    email: String,
}

// When you use .await, your async task can temporarily suspend, allowing another task to execute on the same thread. Use .instrument() instead.
//It is important to point out that tracing::instrument takes care as well to use Instrument::instrument if it is applied to an asynchronous function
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
// signature (in our case PgPool) and checks if there is a record corresponding to it in the typemap. If there is one, it casts the retrieved Any value to the type you specified (TypeId is unique,
// nothing to worry about) and passes it to your handler.
// It is an interesting technique to perform what in other language ecosystems might be referred to as dependency injection!!!!
pub async fn subscribe(form: web::Form<FormData>, db_conn_pool: web::Data<PgPool>) -> HttpResponse {
    match insert_subscriber(&form, &db_conn_pool).await {
        Ok(_) => HttpResponse::Ok().finish(), // No semicolon here because we want to return the result of HttpResponse::Ok().finish() directly from the function
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}
// subscribe orchestrates the work to be done by calling the required routines and translates
//their outcome into the proper response according to the rules and conventions of the HTTP protocol

#[tracing::instrument(
    name = "Saving new subscriber details in the database",
    skip(form, db_conn_pool)
)]
pub async fn insert_subscriber(form: &FormData, db_conn_pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        INSERT INTO subscriptions (id, email, name, subscribed_at)
        VALUES ($1, $2, $3, $4)
        "#,
        Uuid::new_v4(),
        form.email,
        form.name,
        Utc::now()
    )
    .execute(db_conn_pool)
    .await
    // This function can be used to pass through a successful result while handling an error.
    // This is useful when you want to log the error but still propagate it up the call stack.
    .map_err(|e| {
        tracing::error!("Failed to execute query: {:?}", e);
        e
    })?;
    // Using the `?` operator to return early if the function failed, returning a sqlx::Error
    // The `?` operator takes that resulting Result and: Ok(value) → unwraps the value and continues execution.
    // Err(e) → immediately returns the error from the enclosing function (converting its type if necessary).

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
