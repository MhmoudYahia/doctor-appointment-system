use actix_web::{web, HttpResponse, Responder};
use serde::Deserialize;
use uuid::Uuid;

use crate::modules::doctor_appointment_management::internal::core::queries::{
    GetUpcomingAppointmentsHandler, GetUpcomingAppointmentsQuery,
};

#[derive(Deserialize)]
pub struct GetUpcomingAppointmentsRequest {
    pub doctor_id: Uuid,
}

pub async fn get_upcoming_appointments<T: GetUpcomingAppointmentsHandler>(
    req: web::Query<GetUpcomingAppointmentsRequest>,
    handler: web::Data<T>,
) -> impl Responder {
    let query = GetUpcomingAppointmentsQuery {
        doctor_id: req.doctor_id,
    };

    match handler.handle(query).await {
        Ok(appointments) => HttpResponse::Ok().json(appointments),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({ "error": e })),
    }
}
