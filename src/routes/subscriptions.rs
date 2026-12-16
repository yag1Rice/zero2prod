use actix_web::{web, HttpResponse};
use sqlx::PgPool;
use chrono::Utc;
use uuid::Uuid;

#[derive(serde::Deserialize)]
pub struct FormData {
    name: String,
    email: String,
}


// actix-web uses a type-map to represent its application state: a HashMap that stores arbitrary data
// (using the Any type) against their unique type identifier (obtained via TypeId::of).
// web::Data, when a new request comes in, computes the TypeId of the type you specified in the
// signature (in our case PgPool) and checks if there is a record corresponding to it in the typemap. If there is one, it casts the retrieved Any value to the type you specified (TypeId is unique,
// nothing to worry about) and passes it to your handler.
// It is an interesting technique to perform what in other language ecosystems might be referred to as dependency injection!!!!
pub async fn subscribe(form : web::Form<FormData>, db_conn_pool: web::Data<PgPool>) -> HttpResponse {
    // We can access the fields of the form struct directly because `serde` deserialized the request body into our `FormData` struct.
    match sqlx::query!(
        r#"
        INSERT INTO subscriptions (id, email, name, subscribed_at)
        VALUES ($1, $2, $3, $4)
        "#,
        Uuid::new_v4(),
        form.email,
        form.name,
        Utc::now()
    )
    .execute(db_conn_pool.get_ref())    // We use `get_ref` to get an immutable reference to the `PgConnection` wrapped by `web::Data`.
    .await
    {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => {
            println!("Failed to execute query: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

// Form::from_request tries to deserialise the body into FormData according to the rules of URLencoding 
// leveraging serde_urlencoded and the Deserialize implementation of FormData, automatically generated for us by #[derive(serde::Deserialize)];
// if Form::from_request fails, a 400 BAD REQUEST is returned to the caller. If it succeeds, subscribe is invoked and we return a 200 OK. 
// -> Don't have to worry about manually parsing the body or returning a 400 BAD REQUEST ourselves.