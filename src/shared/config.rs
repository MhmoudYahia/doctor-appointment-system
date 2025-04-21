pub mod config {
    pub const DATABASE_URL: &str = "postgres://user:password@localhost:5432/doctor_appointment_db";
    pub const MAX_CONNECTIONS: u32 = 5;
}