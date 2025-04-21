use actix_web::{web, HttpResponse, Responder};

use crate::modules::appointment_booking::internal::{
    api::dtos::{AppointmentResponse, BookAppointmentRequest},
    application::commands::book_appointment::{BookAppointmentCommand, BookAppointmentHandler},
};

pub async fn book_appointment<T: BookAppointmentHandler>(
    req: web::Json<BookAppointmentRequest>,
    handler: web::Data<T>,
) -> impl Responder {
    let command = BookAppointmentCommand {
        slot_id: req.slot_id,
        patient_id: req.patient_id,
        patient_name: req.patient_name.clone(),
    };

    match handler.handle(command).await {
        Ok(appointment) => {
            let response = AppointmentResponse {
                id: appointment.id,
                slot_id: appointment.slot_id,
                patient_id: appointment.patient_id,
                patient_name: appointment.patient_name,
                reserved_at: appointment.reserved_at,
                status: format!("{:?}", appointment.status),
            };
            HttpResponse::Created().json(response)
        }
        Err(e) => HttpResponse::BadRequest().body(e),
    }
}
