# RapidAuther Setup Guide

## Quick Start

### Prerequisites

- Rust 1.88+ (already installed)
- PostgreSQL 12+ with credentials:
  - Username: `postgres`
  - Password: `P057gr35`
  - Database: `rapidauther_db`

### Option 1: Local Development Setup

1. **Set up the database:**

   ```bash
   ./setup_db.sh
   ```

2. **Build and run the application:**

   ```bash
   cargo build --release
   cargo run
   ```

3. **Test the API:**

   ```bash
   # Health check
   curl http://localhost:8080/api/v1/health

   # Login with admin user
   curl -X POST http://localhost:8080/api/v1/auth/login \
     -H "Content-Type: application/json" \
     -d '{"username": "admin", "password": "admin"}'
   ```

### Option 2: Docker Setup

1. **Start with Docker Compose:**

   ```bash
   docker-compose up -d
   ```

2. **Check logs:**

   ```bash
   docker-compose logs -f rapidauther
   ```

3. **Test the API:**

   ```bash
   # Health check
   curl http://localhost:8080/api/v1/health

   # Login with admin user
   curl -X POST http://localhost:8080/api/v1/auth/login \
     -H "Content-Type: application/json" \
     -d '{"username": "admin", "password": "admin"}'
   ```

## Initial Users

The system automatically creates these users with the same username and password:

| Username    | Password    | Role      | Permissions                    |
| ----------- | ----------- | --------- | ------------------------------ |
| `admin`     | `admin`     | Admin     | Full system access             |
| `chairman`  | `chairman`  | Chairman  | Manage secretaries and members |
| `secretary` | `secretary` | Secretary | Manage members                 |
| `member`    | `member`    | Member    | Basic access                   |

## API Documentation

### OpenAPI/Swagger

- View the API documentation: `openapi.yaml`
- Import into Swagger UI or similar tools

### Key Endpoints

#### Authentication

- `POST /api/v1/auth/login` - User login
- `POST /api/v1/auth/register` - User registration
- `POST /api/v1/auth/refresh` - Refresh access token
- `POST /api/v1/auth/logout` - User logout

#### User Management

- `GET /api/v1/users` - List users (Admin/Chairman only)
- `GET /api/v1/users/me` - Get current user
- `GET /api/v1/users/{id}` - Get specific user
- `PUT /api/v1/users/{id}` - Update user
- `DELETE /api/v1/users/{id}` - Delete user
- `PUT /api/v1/users/{id}/role` - Update user role (Admin only)

#### System

- `GET /api/v1/health` - Health check

## Development Commands

```bash
# Build
cargo build --release

# Run tests
cargo test

# Format code
cargo fmt

# Lint code
cargo clippy

# Check code
cargo check

# Run in development mode
cargo run
```

## Environment Variables

The application uses the following environment variables (configured in `.env`):

- `DATABASE_URL` - PostgreSQL connection string
- `JWT_SECRET` - Secret key for JWT tokens
- `JWT_EXPIRATION` - Token expiration time
- `SERVER_HOST` - Server host address
- `SERVER_PORT` - Server port
- `RUST_LOG` - Logging level
- `BCRYPT_COST` - Password hashing cost
- `ALLOWED_ORIGINS` - CORS allowed origins

## Troubleshooting

### Database Connection Issues

1. Ensure PostgreSQL is running
2. Check credentials in `.env` file
3. Run `./setup_db.sh` to create database

### Build Issues

1. Update Rust: `rustup update`
2. Clean build: `cargo clean && cargo build`

### Permission Issues

1. Check file permissions: `chmod +x setup_db.sh`
2. Ensure PostgreSQL user has proper permissions

## Security Notes

- Change `JWT_SECRET` in production
- Use strong passwords in production
- Enable HTTPS in production
- Configure proper CORS origins
- Set up rate limiting
- Regular security updates

## Next Steps

1. **Production Deployment:**

   - Set up production database
   - Configure environment variables
   - Set up reverse proxy (nginx)
   - Enable HTTPS
   - Set up monitoring

2. **Microservices Architecture:**

   - Split into separate services
   - Set up service discovery
   - Configure inter-service communication
   - Set up centralized logging

3. **Additional Features:**
   - Email verification
   - Password reset
   - Two-factor authentication
   - Rate limiting
   - API versioning
   - GraphQL support

## Support

For issues and questions:

1. Check the logs: `docker-compose logs` or application logs
2. Review the audit logs in the database
3. Check the OpenAPI documentation
4. Create an issue in the repository
