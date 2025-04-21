mod tests {
    use super::*;
    use actix_web::{test, App};
    use crate::modules::doctor_availability::controllers::DoctorAvailabilityController;
    use crate::modules::doctor_availability::services::DoctorAvailabilityService;

    #[actix_web::test]
    async fn test_list_slots() {
        let app = test::init_service(App::new().configure(DoctorAvailabilityController::configure)).await;

        let req = test::TestRequest::get().uri("/api/slots").to_request();
        let resp: Vec<Slot> = test::call_and_read_body_json(&app, req).await;

        assert!(!resp.is_empty());
    }

    #[actix_web::test]
    async fn test_add_slot() {
        let app = test::init_service(App::new().configure(DoctorAvailabilityController::configure)).await;

        let new_slot = Slot {
            id: Uuid::new_v4(),
            time: "2023-02-22T16:30:00Z".to_string(),
            doctor_id: Uuid::new_v4(),
            is_reserved: false,
            cost: 50.0,
        };

        let req = test::TestRequest::post()
            .uri("/api/slots")
            .set_json(&new_slot)
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
    }
}