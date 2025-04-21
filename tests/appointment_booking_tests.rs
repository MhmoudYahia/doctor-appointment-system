// This file contains unit tests for the appointment booking module.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::appointment_booking::application::commands::*;
    use crate::modules::appointment_booking::application::queries::*;
    use crate::modules::appointment_booking::domain::entities::*;
    use crate::modules::appointment_booking::infrastructure::repositories::*;
    use crate::shared::db;

    #[test]
    fn test_create_appointment() {
        // Setup test data
        let slot = Slot {
            id: uuid::Uuid::new_v4(),
            time: chrono::NaiveDateTime::from_timestamp(1677061800, 0), // Example timestamp
            doctor_id: uuid::Uuid::new_v4(),
            is_reserved: false,
            cost: 100.0,
        };

        let patient_id = uuid::Uuid::new_v4();
        let patient_name = "John Doe".to_string();

        // Create appointment
        let appointment = create_appointment(&slot, patient_id, patient_name.clone()).unwrap();

        // Assertions
        assert_eq!(appointment.patient_name, patient_name);
        assert_eq!(appointment.slot_id, slot.id);
    }

    #[test]
    fn test_view_available_slots() {
        // Setup test data
        let doctor_id = uuid::Uuid::new_v4();
        let available_slots = get_available_slots(doctor_id).unwrap();

        // Assertions
        assert!(!available_slots.is_empty());
    }

    #[test]
    fn test_book_slot() {
        // Setup test data
        let slot_id = uuid::Uuid::new_v4();
        let patient_id = uuid::Uuid::new_v4();
        let patient_name = "Jane Doe".to_string();

        // Book the slot
        let result = book_slot(slot_id, patient_id, patient_name.clone());

        // Assertions
        assert!(result.is_ok());
    }

    #[test]
    fn test_cancel_appointment() {
        // Setup test data
        let appointment_id = uuid::Uuid::new_v4();

        // Cancel the appointment
        let result = cancel_appointment(appointment_id);

        // Assertions
        assert!(result.is_ok());
    }
}