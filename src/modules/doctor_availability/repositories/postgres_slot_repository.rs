use crate::modules::doctor_availability::models::Slot;
use async_trait::async_trait;
use sqlx::{PgPool, Row};
use uuid::Uuid;

#[async_trait]
pub trait SlotRepository: Send + Sync {
    async fn list_slots(&self) -> Result<Vec<Slot>, String>;
    async fn add_slot(&self, slot: Slot) -> Result<Slot, String>;
    async fn get_slot_by_id(&self, id: Uuid) -> Result<Option<Slot>, String>;
    async fn update_slot(&self, slot: Slot) -> Result<Slot, String>;
}

pub struct PostgresSlotRepository {
    pool: PgPool,
}

impl PostgresSlotRepository {
    pub fn new(pool: PgPool) -> Self {
        PostgresSlotRepository { pool }
    }
}

#[async_trait]
impl SlotRepository for PostgresSlotRepository {
    async fn list_slots(&self) -> Result<Vec<Slot>, String> {
        let rows = sqlx::query(
            r#"
            SELECT 
                id, 
                time, 
                doctor_id, 
                is_reserved, 
                cost 
            FROM 
                slots
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to fetch slots: {}", e))?;

        let mut slots = Vec::new();
        for row in rows {
            let slot = Slot {
                id: row.get("id"),
                time: row.get("time"),
                doctor_id: row.get("doctor_id"),
                is_reserved: row.get("is_reserved"),
                cost: row.get("cost"),
            };
            slots.push(slot);
        }

        Ok(slots)
    }

    async fn add_slot(&self, slot: Slot) -> Result<Slot, String> {
        sqlx::query(
            r#"
            INSERT INTO slots (id, time, doctor_id, is_reserved, cost)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(slot.id)
        .bind(slot.time)
        .bind(slot.doctor_id)
        .bind(slot.is_reserved)
        .bind(slot.cost)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to insert slot: {}", e))?;

        Ok(slot)
    }

    async fn get_slot_by_id(&self, id: Uuid) -> Result<Option<Slot>, String> {
        let result = sqlx::query(
            r#"
            SELECT 
                id, 
                time, 
                doctor_id, 
                is_reserved, 
                cost 
            FROM 
                slots 
            WHERE 
                id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| format!("Failed to fetch slot: {}", e))?;

        match result {
            Some(row) => {
                let slot = Slot {
                    id: row.get("id"),
                    time: row.get("time"),
                    doctor_id: row.get("doctor_id"),
                    is_reserved: row.get("is_reserved"),
                    cost: row.get("cost"),
                };
                Ok(Some(slot))
            }
            None => Ok(None),
        }
    }

    async fn update_slot(&self, slot: Slot) -> Result<Slot, String> {
        sqlx::query(
            r#"
            UPDATE slots
            SET 
                time = $2,
                doctor_id = $3,
                is_reserved = $4,
                cost = $5
            WHERE
                id = $1
            "#,
        )
        .bind(slot.id)
        .bind(slot.time)
        .bind(slot.doctor_id)
        .bind(slot.is_reserved)
        .bind(slot.cost)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to update slot: {}", e))?;

        Ok(slot)
    }
}