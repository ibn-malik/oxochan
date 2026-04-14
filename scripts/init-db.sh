#!/usr/bin/env bash
set -euo pipefail

DB_NAME="oxochan"
DB_USER="oxochan"
DB_PASS="password"

echo "Ensuring Postgres dev environment..."

role_exists() {
  psql -U postgres -tAc \
    "SELECT 1 FROM pg_roles WHERE rolname='$DB_USER'" \
    | grep -q 1
}

create_role() {
  psql -U postgres -c \
    "CREATE ROLE $DB_USER WITH LOGIN PASSWORD '$DB_PASS';"
}

db_exists() {
  psql -U postgres -tAc \
    "SELECT 1 FROM pg_database WHERE datname='$DB_NAME'" \
    | grep -q 1
}

create_db() {
  createdb -U postgres "$DB_NAME"
}

grant_privileges() {
  psql -U postgres -d "$DB_NAME" -qc \
    "ALTER SCHEMA public OWNER TO $DB_USER;"
  psql -U postgres -d "$DB_NAME" -qc \
    "GRANT ALL ON SCHEMA public TO $DB_USER;"
}

role_exists || create_role
db_exists || create_db
grant_privileges

export DATABASE_URL="postgres://$DB_USER:$DB_PASS@localhost:5432/$DB_NAME"

echo "Done"
