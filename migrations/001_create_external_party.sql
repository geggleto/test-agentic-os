CREATE TABLE IF NOT EXISTS external_party (
    uuid UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    external_party_id VARCHAR(255) NOT NULL UNIQUE,
    url VARCHAR(255) NOT NULL,
    address VARCHAR(255) NOT NULL,
    private_key VARCHAR(255) NOT NULL
);
