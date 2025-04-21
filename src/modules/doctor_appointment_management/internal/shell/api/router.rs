use actix_web::{web, Scope};

use crate::modules::doctor_appointment_management::internal::core::{
    commands::{CancelAppointmentHandler, MarkAppointmentCompletedHandler},
    queries::GetUpcomingAppointmentsHandler,
};

use super::controllers::{
    cancel_appointment::cancel_appointment, get_upcoming_appointments::get_upcoming_appointments,
    mark_appointment_completed::mark_appointment_completed,
};

pub fn configure_routes<M, C, G>(
    mark_completed_handler: M,
    cancel_handler: C,
    get_upcoming_handler: G,
) -> Scope
where
    M: MarkAppointmentCompletedHandler + 'static,
    C: CancelAppointmentHandler + 'static,
    G: GetUpcomingAppointmentsHandler + 'static,
{
    web::scope("/doctor-appointments")
        .app_data(web::Data::new(mark_completed_handler))
        .app_data(web::Data::new(cancel_handler))
        .app_data(web::Data::new(get_upcoming_handler))
        .route(
            "/{id}/complete",
            web::post().to(mark_appointment_completed::<M>),
        )
        .route("/{id}/cancel", web::post().to(cancel_appointment::<C>))
        .route("/upcoming", web::get().to(get_upcoming_appointments::<G>))
}
