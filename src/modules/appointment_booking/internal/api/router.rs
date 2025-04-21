use actix_web::{web, Scope};

use crate::modules::appointment_booking::internal::application::{
    commands::book_appointment::BookAppointmentHandler,
    queries::{
        get_appointment_details::GetAppointmentDetailsQuery,
        get_available_slots::GetAvailableSlotsQuery,
    },
};

use super::controllers as appointment_controller;

pub fn configure_routes<
    B: BookAppointmentHandler + 'static,
    S: GetAvailableSlotsQuery + 'static,
    A: GetAppointmentDetailsQuery + 'static,
>(
    book_appointment_handler: B,
    get_available_slots_query: S,
    get_appointment_details_query: A,
) -> Scope {
    web::scope("/appointments")
        .app_data(web::Data::new(book_appointment_handler))
        .app_data(web::Data::new(get_available_slots_query))
        .app_data(web::Data::new(get_appointment_details_query))
        .route(
            "",
            web::post().to(appointment_controller::book_appointment::<B>),
        )
        .route(
            "/available-slots",
            web::get().to(appointment_controller::get_available_slots::<S>),
        )
        .route(
            "/{id}",
            web::get().to(appointment_controller::get_appointment::<A>),
        )
}
