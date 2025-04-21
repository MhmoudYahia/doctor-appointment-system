use actix_web::{web, HttpResponse, Responder};
use uuid::Uuid;

use crate::modules::appointment_booking::internal::{
    api::dtos::AppointmentResponse,
    application::queries::get_appointment_details::GetAppointmentDetailsQuery,
};

pub async fn get_appointment<T: GetAppointmentDetailsQuery>(
    path: web::Path<Uuid>,
    query_handler: web::Data<T>,
) -> impl Responder {
    let appointment_id = path.into_inner();

    match query_handler.execute(appointment_id).await {
        Ok(Some(appointment)) => {
            let response = AppointmentResponse {
                id: appointment.id,
                slot_id: appointment.slot_id,
                patient_id: appointment.patient_id,
                patient_name: appointment.patient_name,
                reserved_at: appointment.reserved_at,
                status: format!("{:?}", appointment.status),
            };
            HttpResponse::Ok().json(response)
        }
        Ok(None) => HttpResponse::NotFound().body("Appointment not found"),
        Err(e) => HttpResponse::InternalServerError().body(e),
    }
}
