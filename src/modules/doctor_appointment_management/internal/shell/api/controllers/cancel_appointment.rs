use actix_web::{web, HttpResponse, Responder};
use serde::Deserialize;
use uuid::Uuid;

use crate::modules::doctor_appointment_management::internal::core::commands::{
    CancelAppointmentCommand, CancelAppointmentHandler,
};

#[derive(Deserialize)]
pub struct CancelAppointmentRequest {
    pub doctor_name: String,
}

pub async fn cancel_appointment<T: CancelAppointmentHandler>(
    path: web::Path<Uuid>,
    req: web::Json<CancelAppointmentRequest>,
    handler: web::Data<T>,
) -> impl Responder {
    let appointment_id = path.into_inner();
    let command = CancelAppointmentCommand {
        appointment_id,
        doctor_name: req.doctor_name.clone(),
    };

    match handler.handle(command).await {
        Ok(_) => HttpResponse::Ok().json(serde_json::json!({ "status": "Appointment cancelled" })),
        Err(e) => HttpResponse::BadRequest().json(serde_json::json!({ "error": e })),
    }
}
