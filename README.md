# Doctor Appointment System

This project is a backend system for a doctor appointment booking application built using Rust with the Actix framework and PostgreSQL for database management. The system is designed to manage and book appointments for a single doctor, providing the necessary APIs and functionality to meet specific business requirements.

## Project Structure

The project follows a modular monolith architecture and is organized into several modules, each with its own architecture:

- **Doctor Availability Module**: Implements a traditional layered architecture to manage the doctor's available time slots.
- **Appointment Booking Module**: Follows clean architecture principles to handle the booking of appointments.
- **Appointment Confirmation Module**: Utilizes the simplest architecture for sending confirmation notifications.
- **Doctor Appointment Management Module**: Adopts hexagonal architecture for managing appointments.

## Business Requirements

1. **Doctor Availability**:
   - List available slots.
   - Add new slots with the following attributes:
     - Id: Guid
     - Time: Date
     - DoctorId: Guid
     - IsReserved: bool
     - Cost: Decimal

2. **Appointment Booking**:
   - View all available slots.
   - Book an appointment with the following attributes:
     - Id: Guid
     - SlotId: Guid
     - PatientId: Guid
     - PatientName: string
     - ReservedAt: Date

3. **Appointment Confirmation**:
   - Send confirmation notifications to both the patient and the doctor upon scheduling an appointment.

4. **Doctor Appointment Management**:
   - View upcoming appointments.
   - Mark appointments as completed or cancel them if necessary.

## Setup Instructions

1. **Clone the Repository**:
   ```bash
   git clone <repository-url>
   cd doctor-appointment-system
   ```

2. **Install Dependencies**:
   Ensure you have Rust and Cargo installed. Then run:
   ```bash
   cargo build
   ```

3. **Database Setup**:
   - Configure your PostgreSQL database connection in `src/shared/config.rs`.
   - Run the migration script to initialize the database:
   ```bash
   psql -U <username> -d <database> -f migrations/20230101_init.sql
   ```

4. **Run the Application**:
   ```bash
   cargo run
   ```

## Testing

Unit and integration tests are included in the `tests` directory. To run the tests, use:
```bash
cargo test
```

## Contributing

Contributions are welcome! Please open an issue or submit a pull request for any enhancements or bug fixes.

## License

This project is licensed under the MIT License. See the LICENSE file for details.