use async_trait::async_trait;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::modules::appointment_booking::internal::domain::contracts::AppointmentRepository;
use crate::modules::appointment_booking::internal::domain::models::appointment::{
    Appointment, AppointmentStatus,
};

#[derive(Clone)]
pub struct PostgresAppointmentRepository {
    pool: PgPool,
}

impl PostgresAppointmentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AppointmentRepository for PostgresAppointmentRepository {
    async fn save(&self, appointment: Appointment) -> Result<Appointment, String> {
        let status = match appointment.status {
            AppointmentStatus::Reserved => "scheduled",
            AppointmentStatus::Completed => "completed",
            AppointmentStatus::Cancelled => "cancelled",
        };

        sqlx::query(
            r#"
            INSERT INTO appointments (id, slot_id, patient_id, patient_name, reserved_at, status)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id
            "#,
        )
        .bind(appointment.id)
        .bind(appointment.slot_id)
        .bind(appointment.patient_id)
        .bind(&appointment.patient_name)
        .bind(appointment.reserved_at)
        .bind(status)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Failed to save appointment: {}", e))?;

        Ok(appointment)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Appointment>, String> {
        let result = sqlx::query(
            r#"
            SELECT id, slot_id, patient_id, patient_name, reserved_at, status
            FROM appointments
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| format!("Failed to find appointment: {}", e))?;

        match result {
            Some(row) => {
                let status = match row.get::<String, _>("status").as_str() {
                    "scheduled" => AppointmentStatus::Reserved,
                    "completed" => AppointmentStatus::Completed,
                    "cancelled" => AppointmentStatus::Cancelled,
                    _ => return Err("Invalid appointment status".to_string()),
                };

                let appointment = Appointment {
                    id: row.get("id"),
                    slot_id: row.get("slot_id"),
                    patient_id: row.get("patient_id"),
                    patient_name: row.get("patient_name"),
                    reserved_at: row.get("reserved_at"),
                    cancelled_at: None,
                    status,
                };

                Ok(Some(appointment))
            }
            None => Ok(None),
        }
    }

    async fn find_by_slot_id(&self, slot_id: Uuid) -> Result<Option<Appointment>, String> {
        let result = sqlx::query(
            r#"
            SELECT id, slot_id, patient_id, patient_name, reserved_at, status
            FROM appointments
            WHERE slot_id = $1
            "#,
        )
        .bind(slot_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| format!("Failed to find appointment by slot: {}", e))?;

        match result {
            Some(row) => {
                let status = match row.get::<String, _>("status").as_str() {
                    "scheduled" => AppointmentStatus::Reserved,
                    "completed" => AppointmentStatus::Completed,
                    "cancelled" => AppointmentStatus::Cancelled,
                    _ => return Err("Invalid appointment status".to_string()),
                };

                let appointment = Appointment {
                    id: row.get("id"),
                    slot_id: row.get("slot_id"),
                    patient_id: row.get("patient_id"),
                    patient_name: row.get("patient_name"),
                    reserved_at: row.get("reserved_at"),
                    cancelled_at: None,
                    status,
                };

                Ok(Some(appointment))
            }
            None => Ok(None),
        }
    }

    async fn find_by_patient_id(&self, patient_id: Uuid) -> Result<Vec<Appointment>, String> {
        let rows = sqlx::query(
            r#"
            SELECT id, slot_id, patient_id, patient_name, reserved_at, status
            FROM appointments
            WHERE patient_id = $1
            "#,
        )
        .bind(patient_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to find appointments by patient: {}", e))?;

        let mut appointments = Vec::new();
        for row in rows {
            let status = match row.get::<String, _>("status").as_str() {
                "scheduled" => AppointmentStatus::Reserved,
                "completed" => AppointmentStatus::Completed,
                "cancelled" => AppointmentStatus::Cancelled,
                _ => return Err("Invalid appointment status".to_string()),
            };

            let appointment = Appointment {
                id: row.get("id"),
                slot_id: row.get("slot_id"),
                patient_id: row.get("patient_id"),
                patient_name: row.get("patient_name"),
                reserved_at: row.get("reserved_at"),
                cancelled_at: None,
                status,
            };

            appointments.push(appointment);
        }

        Ok(appointments)
    }

    async fn delete(&self, id: Uuid) -> Result<(), String> {
        sqlx::query("DELETE FROM appointments WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| format!("Failed to delete appointment: {}", e))?;

        Ok(())
    }
}
