CREATE TABLE slots (
    id UUID PRIMARY KEY,
    time TIMESTAMPTZ NOT NULL,
    doctor_id UUID NOT NULL,
    is_reserved BOOLEAN NOT NULL DEFAULT FALSE,
    cost DECIMAL(10, 2) NOT NULL
);

CREATE TABLE appointments (
    id UUID PRIMARY KEY,
    slot_id UUID NOT NULL REFERENCES slots(id),
    patient_id UUID NOT NULL,
    patient_name VARCHAR(255) NOT NULL,
    reserved_at TIMESTAMP NOT NULL,
    cancelled_at TIMESTAMP,
    status VARCHAR(50) NOT NULL
);