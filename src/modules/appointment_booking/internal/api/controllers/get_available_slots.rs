use actix_web::{web, HttpResponse, Responder};

use crate::modules::appointment_booking::internal::{
    api::dtos::SlotResponse, application::queries::get_available_slots::GetAvailableSlotsQuery,
};

pub async fn get_available_slots<T: GetAvailableSlotsQuery>(
    query_handler: web::Data<T>,
) -> impl Responder {
    match query_handler.execute().await {
        Ok(slots) => {
            let response: Vec<SlotResponse> = slots
                .into_iter()
                .map(|slot| SlotResponse {
                    id: slot.id,
                    doctor_id: slot.doctor_id,
                    time: slot.time,
                    is_reserved: slot.is_reserved,
                    cost: slot.cost,
                })
                .collect();
            HttpResponse::Ok().json(response)
        }
        Err(e) => HttpResponse::InternalServerError().body(e),
    }
}
