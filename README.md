# {{ project_name }}

Production-ready x402 payment API with Axum, PostgreSQL, and SQLx.

## Overview

This is a full-featured starter kit for building production-grade payment APIs with x402. It demonstrates:

- ✅ Axum web framework
- ✅ PostgreSQL database with SQLx
- ✅ Database migrations
- ✅ RESTful API design
- ✅ Structured logging
- ✅ Docker Compose for dev environment
- ✅ x402 payment integration ready
- ✅ Production-ready patterns

## Quick Start

### Prerequisites

- Rust 1.70+ ([Install](https://rustup.rs/))
- PostgreSQL or Docker
- Cargo (comes with Rust)

### Setup Option 1: Using Docker Compose (Recommended)

1. **Start PostgreSQL**
   ```bash
   docker-compose up -d
   ```

2. **Create `.env`**
   ```bash
   cp .env.example .env
   ```

3. **Run migrations and server**
   ```bash
   cargo run
   ```

### Setup Option 2: Using Local PostgreSQL

1. **Create database**
   ```bash
   createdb {{ project_name }}
   ```

2. **Update `.env`** with your PostgreSQL credentials

3. **Run migrations and server**
   ```bash
   cargo run
   ```

## API Endpoints

### `GET /health`

Health check endpoint.

```bash
curl http://localhost:{{ port }}/health
```

**Response:**
```json
{
  "status": "healthy",
  "service": "x402-payment-api",
  "version": "0.1.0",
  "timestamp": "2024-01-01T12:00:00Z"
}
```

### `POST /api/payments`

Create a new payment.

```bash
curl -X POST http://localhost:{{ port }}/api/payments \
  -H "Content-Type: application/json" \
  -d '{"amount": 1000}'
```

**Response:**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "amount": 1000,
  "status": "pending",
  "created_at": "2024-01-01T12:00:00Z"
}
```

### `GET /api/payments/:id`

Get payment details.

```bash
curl http://localhost:{{ port }}/api/payments/550e8400-e29b-41d4-a716-446655440000
```

**Response:**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "amount": 1000,
  "status": "pending",
  "created_at": "2024-01-01T12:00:00Z"
}
```

## Project Structure

```
{{ project_name }}/
├── src/
│   └── main.rs              # Main application
├── migrations/
│   └── 20240101000001_init.sql  # Database schema
├── Cargo.toml               # Dependencies
├── docker-compose.yml       # Docker setup
├── .env.example             # Environment template
├── .gitignore               # Git ignore rules
└── README.md                # This file
```

## Development

### Running

```bash
cargo run
```

### Building

```bash
cargo build --release
```

### Testing

```bash
cargo test
```

### Database Migrations

Migrations run automatically on startup. To add new migrations:

1. Create a file: `migrations/YYYYMMDDHHMMSS_description.sql`
2. Write SQL statements
3. Migrations will run on next `cargo run`

Example migration:
```sql
-- migrations/20240102000000_add_payment_method.sql
ALTER TABLE payments ADD COLUMN method TEXT DEFAULT 'unknown';
```

### Code Quality

```bash
cargo fmt
cargo clippy
```

## Docker Deployment

Build and run in Docker:

```dockerfile
# Dockerfile
FROM rust:1.70 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates libpq5
COPY --from=builder /app/target/release/{{ project_name }} /usr/local/bin/
EXPOSE {{ port }}
CMD ["{{ project_name }}"]
```

Build:
```bash
docker build -t {{ project_name }} .
```

Run with PostgreSQL:
```bash
docker network create {{ project_name }}_net
docker run -d --name {{ project_name }}_db --network {{ project_name }}_net \
  -e POSTGRES_USER={{ db_user }} \
  -e POSTGRES_PASSWORD={{ db_password }} \
  -e POSTGRES_DB={{ project_name }} \
  postgres:16-alpine

docker run -p {{ port }}:{{ port }} --network {{ project_name }}_net \
  -e DATABASE_URL=postgres://{{ db_user }}:{{ db_password }}@{{ project_name }}_db:5432/{{ project_name }} \
  {{ project_name }}
```

## Database

### Schema

The template includes a `payments` table with:
- `id` - UUID primary key
- `amount` - Payment amount in cents
- `status` - Payment status (pending, completed, failed)
- `created_at` - Creation timestamp
- `updated_at` - Last update timestamp

### Running Queries

Via SQLx:
```rust
sqlx::query("SELECT * FROM payments WHERE status = $1")
    .bind("pending")
    .fetch_all(&pool)
    .await?
```

Via CLI (if connected to local DB):
```bash
psql -U {{ db_user }} -d {{ project_name }}
```

## Adding x402 Payment Support

To integrate x402 payments:

1. Update payment creation endpoint to accept x402 payload
2. Validate payment signature with x402 library
3. Mark payment as "completed" after verification
4. Settle payment with facilitator

Example:
```rust
async fn create_payment(
    Json(payload): Json<X402PaymentRequest>,
) -> impl IntoResponse {
    // Validate x402 signature
    // Create payment record
    // Settle with facilitator
}
```

## Troubleshooting

### "Connection refused" on database

Ensure PostgreSQL is running:
```bash
docker-compose up -d
# OR
brew services start postgresql
```

### "Database does not exist"

Create the database:
```bash
createdb {{ project_name }}
```

### "Port already in use"

Change `PORT` in `.env`:
```bash
PORT=3001 cargo run
```

### Migration errors

Check migration files in `migrations/` and database connection string in `.env`.

## Resources

- [Axum Documentation](https://docs.rs/axum/)
- [SQLx Documentation](https://docs.rs/sqlx/)
- [PostgreSQL Documentation](https://www.postgresql.org/docs/)
- [x402 Documentation](https://docs.cdp.coinbase.com/x402/)

## License

MIT

## Next Steps

1. Implement x402 payment validation in payment endpoints
2. Add request authentication/authorization
3. Implement settlement logic
4. Add comprehensive error handling
5. Deploy to production

---

**Created with cargo-x402** 🚀
