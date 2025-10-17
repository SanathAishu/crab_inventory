# Inventory Management API

A high-performance REST API built with Rust and Axum for inventory management system.

## Features

- ✅ **Async/Await** - Built with Tokio runtime
- ✅ **Type-Safe** - Leverages Rust's type system
- ✅ **OpenAPI/Swagger** - Auto-generated API documentation
- ✅ **Database Integration** - PostgreSQL with SQLx
- ✅ **Health Checks** - Simple and detailed endpoints
- ✅ **Error Handling** - Comprehensive error responses
- ✅ **Logging** - Tracing and logging support

## Quick Start

### Prerequisites

- Rust 1.70+
- PostgreSQL 14+ (or use Docker)
- Cargo

### Setup

1. **Clone and enter directory**
   ```bash
   cd backend
   ```

2. **Copy environment file**
   ```bash
   cp .env.example .env
   ```

3. **Build the project**
   ```bash
   cargo build
   ```

4. **Run the server**
   ```bash
   cargo run
   ```

The server will start on `http://0.0.0.0:3000`

### Access API

- **API Endpoints**: http://localhost:3000
- **Swagger UI**: http://localhost:3000/docs
- **OpenAPI JSON**: http://localhost:3000/api-doc/openapi.json

## API Endpoints

### Health Checks

#### Simple Health Check
```bash
curl http://localhost:3000/health
```

Response:
```json
{
  "status": "ok",
  "timestamp": "2025-10-17T12:00:00Z"
}
```

#### Detailed Health Check
```bash
curl http://localhost:3000/health/detailed
```

Response:
```json
{
  "status": "ok",
  "version": "0.1.0",
  "timestamp": "2025-10-17T12:00:00Z",
  "database": {
    "connected": true,
    "db_type": "PostgreSQL",
    "message": "Connected"
  }
}
```

## Development

### Build in Debug Mode
```bash
cargo build
```

### Run with Logging
```bash
RUST_LOG=debug cargo run
```

### Run Tests
```bash
cargo test
```

### Format Code
```bash
cargo fmt
```

### Lint
```bash
cargo clippy
```

## Docker

### Build Image
```bash
docker build -t inventory-api:latest .
```

### Run Container
```bash
docker run -p 3000:3000 \
  -e DATABASE_URL=postgres://user:pass@postgres:5432/db \
  inventory-api:latest
```

## Project Structure

```
backend/
├── src/
│   ├── main.rs           # Application entry point
│   ├── models.rs         # Data models
│   ├── handlers.rs       # Route handlers
│   ├── errors.rs         # Error handling
│   └── db.rs             # Database utilities
├── Cargo.toml            # Dependencies
├── Cargo.lock            # Lock file
├── .env                  # Environment variables
├── .env.example          # Example environment
└── Dockerfile            # Docker configuration
```

## Dependencies

- **tokio** - Async runtime
- **axum** - Web framework
- **sqlx** - SQL toolkit and query builder
- **utoipa** - OpenAPI/Swagger auto-generation
- **serde** - Serialization framework
- **uuid** - UUID generation
- **chrono** - Date and time handling

## Environment Variables

```env
DATABASE_URL=postgres://user:password@host:port/database
RUST_LOG=info|debug|trace
```

## Architecture

The API follows a layered architecture:

1. **Main** - Server setup and routing
2. **Handlers** - HTTP request handlers
3. **Models** - Data structures and types
4. **Errors** - Error handling and responses
5. **DB** - Database operations

## Performance

- **Language**: Rust (zero-cost abstractions)
- **Runtime**: Tokio (efficient async handling)
- **Framework**: Axum (minimal overhead)
- **Database**: SQLx (compile-time checked queries)

Typical response time: < 1ms for health checks

## Contributing

1. Format code: `cargo fmt`
2. Run linter: `cargo clippy`
3. Write tests for new features
4. Update documentation

## License

MIT

## Support

For issues and questions, please open an issue in the repository.
