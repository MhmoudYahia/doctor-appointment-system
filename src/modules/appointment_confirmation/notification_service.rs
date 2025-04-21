use chrono::NaiveDateTime;
use log::{info, error};
use uuid::Uuid;

/// Type of notification to send
pub enum NotificationType {
    AppointmentBooked,
    AppointmentCancelled,
    AppointmentCompleted,
}

/// Details needed for appointment notification
pub struct AppointmentDetails {
    pub appointment_id: Uuid,
    pub patient_id: Uuid,
    pub patient_name: String,
    pub doctor_id: Uuid,
    pub doctor_name: String,  // Assuming we know the doctor's name (single doctor system)
    pub appointment_time: NaiveDateTime,
}

/// A simple notification service that logs messages
pub struct NotificationService;

impl NotificationService {
    /// Creates a new notification service
    pub fn new() -> Self {
        NotificationService
    }

    /// Sends a notification to both patient and doctor
    pub async fn send_notification(
        &self,
        notification_type: NotificationType,
        details: AppointmentDetails,
    ) -> Result<(), String> {
        match notification_type {
            NotificationType::AppointmentBooked => {
                self.notify_appointment_booked(details).await
            }
            NotificationType::AppointmentCancelled => {
                self.notify_appointment_cancelled(details).await
            }
            NotificationType::AppointmentCompleted => {
                self.notify_appointment_completed(details).await
            }
        }
    }

    /// Notifies both patient and doctor about a new booking
    async fn notify_appointment_booked(&self, details: AppointmentDetails) -> Result<(), String> {
        // In a real application, these would be sent via email, SMS, etc.
        // For this assessment, we'll just log the notifications
        
        // Notify patient
        let patient_message = format!(
            "Hello {}, your appointment with Dr. {} has been confirmed for {}. Appointment ID: {}",
            details.patient_name,
            details.doctor_name,
            details.appointment_time,
            details.appointment_id
        );
        
        // Notify doctor
        let doctor_message = format!(
            "Dr. {}, a new appointment has been booked by patient {} for {}. Appointment ID: {}",
            details.doctor_name,
            details.patient_name,
            details.appointment_time,
            details.appointment_id
        );
        
        // Log instead of actually sending
        info!("[PATIENT NOTIFICATION] {}", patient_message);
        info!("[DOCTOR NOTIFICATION] {}", doctor_message);
        
        Ok(())
    }

    /// Notifies both patient and doctor about a cancelled appointment
    async fn notify_appointment_cancelled(&self, details: AppointmentDetails) -> Result<(), String> {
        // Notify patient
        let patient_message = format!(
            "Hello {}, your appointment with Dr. {} scheduled for {} has been cancelled. Appointment ID: {}",
            details.patient_name,
            details.doctor_name,
            details.appointment_time,
            details.appointment_id
        );
        
        // Notify doctor
        let doctor_message = format!(
            "Dr. {}, the appointment with patient {} scheduled for {} has been cancelled. Appointment ID: {}",
            details.doctor_name,
            details.patient_name,
            details.appointment_time,
            details.appointment_id
        );
        
        // Log instead of actually sending
        info!("[PATIENT NOTIFICATION] {}", patient_message);
        info!("[DOCTOR NOTIFICATION] {}", doctor_message);
        
        Ok(())
    }

    /// Notifies both patient and doctor about a completed appointment
    async fn notify_appointment_completed(&self, details: AppointmentDetails) -> Result<(), String> {
        // Notify patient
        let patient_message = format!(
            "Hello {}, your appointment with Dr. {} scheduled for {} has been marked as completed. Appointment ID: {}",
            details.patient_name,
            details.doctor_name,
            details.appointment_time,
            details.appointment_id
        );
        
        // Notify doctor
        let doctor_message = format!(
            "Dr. {}, the appointment with patient {} scheduled for {} has been marked as completed. Appointment ID: {}",
            details.doctor_name,
            details.patient_name,
            details.appointment_time,
            details.appointment_id
        );
        
        // Log instead of actually sending
        info!("[PATIENT NOTIFICATION] {}", patient_message);
        info!("[DOCTOR NOTIFICATION] {}", doctor_message);
        
        Ok(())
    }
}