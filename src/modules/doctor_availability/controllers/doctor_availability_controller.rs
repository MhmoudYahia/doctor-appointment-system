use crate::modules::doctor_availability::models::Slot;
use crate::modules::doctor_availability::services::DoctorAvailabilityService;
use actix_web::{web, HttpResponse, Responder, HttpRequest};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub struct DoctorAvailabilityController {
    service: Arc<DoctorAvailabilityService>,
}

impl DoctorAvailabilityController {
    pub fn new(service: Arc<DoctorAvailabilityService>) -> Self {
        DoctorAvailabilityController { service }
    }

    pub fn configure(cfg: &mut web::ServiceConfig, service: Arc<DoctorAvailabilityService>) {
        let controller = DoctorAvailabilityController::new(service);
        
        cfg.service(
            web::scope("/api/slots")
                .route("", web::get().to({
                    let controller = controller.clone();
                    move |req: HttpRequest| {
                        let controller = controller.clone();
                        async move { controller.list_slots(req).await }
                    }
                }))
                .route("", web::post().to({
                    let controller = controller.clone();
                    move |slot: web::Json<Slot>, req: HttpRequest| {
                        let controller = controller.clone();
                        async move { controller.add_slot(slot, req).await }
                    }
                }))
                .route("/{id}", web::get().to({
                    let controller = controller.clone();
                    move |path: web::Path<Uuid>, req: HttpRequest| {
                        let controller = controller.clone();
                        async move { controller.get_slot_by_id(path, req).await }
                    }
                })),
        );
    }

    async fn list_slots(&self, _req: HttpRequest) -> impl Responder {
        match self.service.list_slots().await {
            Ok(slots) => HttpResponse::Ok().json(slots),
            Err(e) => HttpResponse::InternalServerError().body(e),
        }
    }

    async fn add_slot(&self, slot: web::Json<Slot>, _req: HttpRequest) -> impl Responder {
        match self.service.add_slot(slot.into_inner()).await {
            Ok(created_slot) => HttpResponse::Created().json(created_slot),
            Err(e) => HttpResponse::BadRequest().body(e.to_string()),
        }
    }

    async fn get_slot_by_id(&self, path: web::Path<Uuid>, _req: HttpRequest) -> impl Responder {
        let id = path.into_inner();
        match self.service.get_slot_by_id(id).await {
            Ok(Some(slot)) => HttpResponse::Ok().json(slot),
            Ok(None) => HttpResponse::NotFound().body("Slot not found"),
            Err(e) => HttpResponse::InternalServerError().body(e),
        }
    }
}