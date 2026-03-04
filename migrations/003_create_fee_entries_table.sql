CREATE TABLE IF NOT EXISTS fee_entries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    student_id UUID NOT NULL REFERENCES students(id) ON DELETE CASCADE,
    fee_type_id UUID NOT NULL REFERENCES fee_types(id) ON DELETE CASCADE,
    amount_paid DECIMAL(10, 2) NOT NULL,
    payment_date DATE NOT NULL,
    receipt_number VARCHAR(100) NOT NULL,
    notes TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Create indexes for faster searches
CREATE INDEX idx_fee_entries_student_id ON fee_entries(student_id);
CREATE INDEX idx_fee_entries_fee_type_id ON fee_entries(fee_type_id);
CREATE INDEX idx_fee_entries_payment_date ON fee_entries(payment_date);
CREATE INDEX idx_fee_entries_receipt_number ON fee_entries(receipt_number);