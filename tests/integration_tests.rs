// This file contains integration tests for the overall application.

#[cfg(test)]
mod tests {
    use actix_web::{test, App};
    use crate::api; // Assuming the API routes are defined in api.rs

    #[actix_web::test]
    async fn test_get_available_slots() {
        let app = test::init_service(App::new().configure(api::config)).await;

        let req = test::TestRequest::get()
            .uri("/api/available_slots") // Adjust the URI based on your API design
            .send_request(&app)
            .await;

        assert!(req.status().is_success());
        // Additional assertions can be added here to validate the response
    }

    #[actix_web::test]
    async fn test_book_appointment() {
        let app = test::init_service(App::new().configure(api::config)).await;

        let req = test::TestRequest::post()
            .uri("/api/book_appointment") // Adjust the URI based on your API design
            .set_json(json!({
                "slot_id": "some-slot-id",
                "patient_id": "some-patient-id",
                "patient_name": "John Doe"
            }))
            .send_request(&app)
            .await;

        assert!(req.status().is_success());
        // Additional assertions can be added here to validate the response
    }

    #[actix_web::test]
    async fn test_get_upcoming_appointments() {
        let app = test::init_service(App::new().configure(api::config)).await;

        let req = test::TestRequest::get()
            .uri("/api/upcoming_appointments") // Adjust the URI based on your API design
            .send_request(&app)
            .await;

        assert!(req.status().is_success());
        // Additional assertions can be added here to validate the response
    }
}