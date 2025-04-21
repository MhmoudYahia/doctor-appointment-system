use async_trait::async_trait;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::modules::appointment_booking::internal::domain::{
    contracts::SlotRepository, models::slot::Slot,
};

#[derive(Clone)]
pub struct PostgresSlotRepository {
    pool: PgPool,
}

impl PostgresSlotRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SlotRepository for PostgresSlotRepository {
    async fn save(&self, slot: Slot) -> Result<Slot, String> {
        sqlx::query(
            r#"
            INSERT INTO slots (id, doctor_id, time, is_reserved, cost)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(slot.id)
        .bind(slot.doctor_id)
        .bind(slot.time)
        .bind(slot.is_reserved)
        .bind(slot.cost)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to save slot: {}", e))?;

        Ok(slot)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Slot>, String> {
        let result = sqlx::query(
            r#"
            SELECT id, doctor_id, time, is_reserved, cost
            FROM slots
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| format!("Failed to find slot: {}", e))?;

        match result {
            Some(row) => {
                let slot = Slot {
                    id: row.get("id"),
                    doctor_id: row.get("doctor_id"),
                    time: row.get("time"),
                    is_reserved: row.get("is_reserved"),
                    cost: row.get("cost"),
                };

                Ok(Some(slot))
            }
            None => Ok(None),
        }
    }

    async fn find_available_slots(&self) -> Result<Vec<Slot>, String> {
        let rows = sqlx::query(
            r#"
            SELECT id, doctor_id, time, is_reserved, cost
            FROM slots
            WHERE is_reserved = false AND time > NOW()
            ORDER BY time ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to find available slots: {}", e))?;

        let mut slots = Vec::new();
        for row in rows {
            let slot = Slot {
                id: row.get("id"),
                doctor_id: row.get("doctor_id"),
                time: row.get("time"),
                is_reserved: row.get("is_reserved"),
                cost: row.get("cost"),
            };

            slots.push(slot);
        }

        Ok(slots)
    }

    async fn find_by_doctor_id(&self, doctor_id: Uuid) -> Result<Vec<Slot>, String> {
        let rows = sqlx::query(
            r#"
            SELECT id, doctor_id, time, is_reserved, cost
            FROM slots
            WHERE doctor_id = $1
            ORDER BY time ASC
            "#,
        )
        .bind(doctor_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to find slots by doctor: {}", e))?;

        let mut slots = Vec::new();
        for row in rows {
            let slot = Slot {
                id: row.get("id"),
                doctor_id: row.get("doctor_id"),
                time: row.get("time"),
                is_reserved: row.get("is_reserved"),
                cost: row.get("cost"),
            };

            slots.push(slot);
        }

        Ok(slots)
    }

    async fn update(&self, slot: Slot) -> Result<Slot, String> {
        sqlx::query(
            r#"
            UPDATE slots
            SET doctor_id = $2, time = $3, is_reserved = $4, cost = $5
            WHERE id = $1
            "#,
        )
        .bind(slot.id)
        .bind(slot.doctor_id)
        .bind(slot.time)
        .bind(slot.is_reserved)
        .bind(slot.cost)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to update slot: {}", e))?;

        Ok(slot)
    }
}
