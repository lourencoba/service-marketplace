CREATE TABLE IF NOT EXISTS users (
  id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  login           VARCHAR(255) UNIQUE NOT NULL,  
  email           VARCHAR(255) UNIQUE NOT NULL,  
  full_name       VARCHAR(255) NOT NULL,
  phone           VARCHAR(15),
  cpf             VARCHAR(11),
  password_hash   TEXT,
  birth_date      DATE,
  is_active       BOOLEAN NOT NULL DEFAULT TRUE,
  is_connected    BOOLEAN NOT NULL DEFAULT FALSE,
  created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at      TIMESTAMPTZ
);