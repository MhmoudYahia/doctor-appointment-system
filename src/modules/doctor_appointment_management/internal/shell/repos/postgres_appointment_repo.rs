use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::modules::doctor_appointment_management::internal::core::{
    contracts::AppointmentRepository,
    models::{Appointment, AppointmentStatus},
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
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Appointment>, String> {
        let row = sqlx::query(
            r#"
            SELECT id, slot_id, patient_id, patient_name, reserved_at, status
            FROM appointments
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| e.to_string())?;

        match row {
            Some(row) => {
                let status_str: String = row.get("status");
                let status = match status_str.as_str() {
                    "Scheduled" => AppointmentStatus::Scheduled,
                    "Completed" => AppointmentStatus::Completed,
                    "Cancelled" => AppointmentStatus::Cancelled,
                    _ => return Err("Invalid appointment status".to_string()),
                };

                Ok(Some(Appointment {
                    id: row.get("id"),
                    slot_id: row.get("slot_id"),
                    patient_id: row.get("patient_id"),
                    patient_name: row.get("patient_name"),
                    reserved_at: row.get("reserved_at"),
                    status,
                }))
            }
            None => Ok(None),
        }
    }

    async fn find_upcoming_by_doctor_id(
        &self,
        doctor_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Vec<Appointment>, String> {
        // This query assumes that appointments are linked to slots which have a doctor_id
        let rows = sqlx::query(
            r#"
            SELECT a.id, a.slot_id, a.patient_id, a.patient_name, a.reserved_at, a.status
            FROM appointments a
            JOIN slots s ON a.slot_id = s.id
            WHERE s.doctor_id = $1 
              AND a.status = 'Scheduled'
              AND s.time > $2
            ORDER BY s.time ASC
            "#,
        )
        .bind(doctor_id)
        .bind(now)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| e.to_string())?;

        let mut appointments = Vec::new();
        for row in rows {
            let status_str: String = row.get("status");
            let status = match status_str.as_str() {
                "Scheduled" => AppointmentStatus::Scheduled,
                "Completed" => AppointmentStatus::Completed,
                "Cancelled" => AppointmentStatus::Cancelled,
                _ => return Err("Invalid appointment status".to_string()),
            };

            appointments.push(Appointment {
                id: row.get("id"),
                slot_id: row.get("slot_id"),
                patient_id: row.get("patient_id"),
                patient_name: row.get("patient_name"),
                reserved_at: row.get("reserved_at"),
                status,
            });
        }

        Ok(appointments)
    }

    async fn update(&self, appointment: &Appointment) -> Result<(), String> {
        let status = match appointment.status {
            AppointmentStatus::Scheduled => "Scheduled",
            AppointmentStatus::Completed => "Completed",
            AppointmentStatus::Cancelled => "Cancelled",
        };

        sqlx::query(
            r#"
            UPDATE appointments
            SET patient_id = $2, patient_name = $3, reserved_at = $4, status = $5
            WHERE id = $1
            "#,
        )
        .bind(appointment.id)
        .bind(appointment.patient_id)
        .bind(&appointment.patient_name)
        .bind(appointment.reserved_at)
        .bind(status)
        .execute(&self.pool)
        .await
        .map_err(|e| e.to_string())?;

        Ok(())
    }
}
