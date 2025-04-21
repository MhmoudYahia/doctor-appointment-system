use actix_web::{web, App, HttpServer};
use std::sync::Arc;

mod modules;
mod shared;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Create a sqlx pool from the deadpool
    let db_url = Arc::new(shared::config::config::DATABASE_URL.to_string());

    let max_connections = Arc::new(shared::config::config::MAX_CONNECTIONS);

    let db_pool = shared::init_db(&db_url, max_connections.to_be())
        .await
        .expect("Failed to initialize database");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(db_pool.clone()))
            .service(
                web::scope("/api")
                    .service(
                        modules::appointment_booking::shared::registeration::register(
                            db_pool.clone(),
                        ),
                    )
                    .service(modules::doctor_appointment_management::shared::register(
                        db_pool.clone(),
                    ))
                    .service(modules::doctor_availability::shared::register(
                        db_pool.clone(),
                    ))
            )
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}