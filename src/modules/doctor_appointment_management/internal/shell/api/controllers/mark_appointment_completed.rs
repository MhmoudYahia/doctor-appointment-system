use actix_web::{web, HttpResponse, Responder};
use serde::Deserialize;
use uuid::Uuid;

use crate::modules::doctor_appointment_management::internal::core::commands::{
    MarkAppointmentCompletedCommand, MarkAppointmentCompletedHandler,
};

#[derive(Deserialize)]
pub struct MarkCompletedRequest {
    pub doctor_name: String,
}

#[derive(Deserialize)]
pub struct CancelAppointmentRequest {
    pub doctor_name: String,
}

#[derive(Deserialize)]
pub struct GetUpcomingAppointmentsRequest {
    pub doctor_id: Uuid,
}

pub async fn mark_appointment_completed<T: MarkAppointmentCompletedHandler>(
    path: web::Path<Uuid>,
    req: web::Json<MarkCompletedRequest>,
    handler: web::Data<T>,
) -> impl Responder {
    let appointment_id = path.into_inner();
    let command = MarkAppointmentCompletedCommand {
        appointment_id,
        doctor_name: req.doctor_name.clone(),
    };

    match handler.handle(command).await {
        Ok(_) => HttpResponse::Ok()
            .json(serde_json::json!({ "status": "Appointment marked as completed" })),
        Err(e) => HttpResponse::BadRequest().json(serde_json::json!({ "error": e })),
    }
}
