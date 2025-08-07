# RapidAuther - Role-Based Authentication API

A comprehensive, production-ready role-based authentication API built with Rust and Actix-web framework. This API provides secure authentication, authorization, and user management with support for multiple user roles.

## Features

- 🔐 **JWT-based Authentication** with access and refresh tokens
- 👥 **Role-Based Access Control** with 4 roles: Admin, Chairman, Secretary, Member
- 🛡️ **Security Features**: Password hashing with bcrypt, token refresh, audit logging
- 📊 **PostgreSQL Database** with optimized schema and indexes
- 🔍 **Comprehensive Audit Logging** for all user actions
- 📝 **Input Validation** with detailed error messages
- 🌐 **CORS Support** for cross-origin requests
- 📄 **Pagination** for user listing
- 🚀 **High Performance** with async/await and connection pooling

## Role Hierarchy

| Role          | Level | Permissions                                        |
| ------------- | ----- | -------------------------------------------------- |
| **Admin**     | 4     | Full system access, can manage all users and roles |
| **Chairman**  | 3     | Can manage secretaries and members, view all users |
| **Secretary** | 2     | Can manage members, limited user access            |
| **Member**    | 1     | Basic access, can view own profile                 |

## Prerequisites

- Rust 1.70+ ([Install Rust](https://rustup.rs/))
- PostgreSQL 12+ with the following credentials:
  - Username: `postgres`
  - Password: `P057gr35`
  - Database: `rapidauther_db`

## Installation

1. **Clone the repository**

   ```bash
   git clone <repository-url>
   cd rapidauther
   ```

2. **Create PostgreSQL database**

   ```bash
   sudo -u postgres psql
   CREATE DATABASE rapidauther_db;
   \q
   ```

3. **Install dependencies and build**

   ```bash
   cargo build --release
   ```

4. **Run the application**
   ```bash
   cargo run --release
   ```

The API will be available at `http://localhost:8080`

## Initial Users

The system automatically creates these initial users with the same username and password:

| Username    | Password    | Role      |
| ----------- | ----------- | --------- |
| `admin`     | `admin`     | Admin     |
| `chairman`  | `chairman`  | Chairman  |
| `secretary` | `secretary` | Secretary |
| `member`    | `member`    | Member    |

## API Endpoints

### Authentication

#### POST `/api/v1/auth/login`

Login with username and password.

**Request:**

```json
{
  "username": "admin",
  "password": "admin"
}
```

**Response:**

```json
{
  "success": true,
  "message": "Login successful",
  "data": {
    "access_token": "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9...",
    "refresh_token": "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9...",
    "token_type": "Bearer",
    "expires_in": 86400,
    "user": {
      "id": "uuid",
      "username": "admin",
      "email": "admin@example.com",
      "role": "admin",
      "is_active": true
    }
  },
  "timestamp": "2024-01-01T00:00:00Z"
}
```

#### POST `/api/v1/auth/register`

Register a new user (defaults to member role).

**Request:**

```json
{
  "username": "newuser",
  "email": "newuser@example.com",
  "password": "SecurePass123!",
  "password_confirmation": "SecurePass123!"
}
```

#### POST `/api/v1/auth/refresh`

Refresh access token using refresh token.

**Request:**

```json
{
  "refresh_token": "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9..."
}
```

#### POST `/api/v1/auth/logout`

Logout and revoke refresh token.

**Request:**

```json
{
  "refresh_token": "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9..."
}
```

### User Management

All user endpoints require authentication. Include the access token in the Authorization header:

```
Authorization: Bearer <access_token>
```

#### GET `/api/v1/users`

Get paginated list of users (Admin, Chairman only).

**Query Parameters:**

- `page` (optional): Page number (default: 1)
- `per_page` (optional): Items per page (default: 10, max: 100)
- `role` (optional): Filter by role
- `search` (optional): Search in username and email

#### GET `/api/v1/users/me`

Get current user's profile.

#### GET `/api/v1/users/{id}`

Get specific user by ID (requires appropriate permissions).

#### PUT `/api/v1/users/{id}`

Update user information (requires appropriate permissions).

**Request:**

```json
{
  "username": "updated_username",
  "email": "updated@example.com",
  "is_active": true
}
```

#### DELETE `/api/v1/users/{id}`

Soft delete user (requires appropriate permissions).

#### PUT `/api/v1/users/{id}/role`

Update user role (Admin only).

**Request:**

```json
{
  "role": "secretary"
}
```

### Health Check

#### GET `/api/v1/health`

Check API health status.

## Environment Variables

Create a `.env` file in the project root:

```env
# Database Configuration
DATABASE_URL=postgresql://postgres:P057gr35@localhost:5432/rapidauther_db

# JWT Configuration
JWT_SECRET=your-super-secret-jwt-key-change-this-in-production
JWT_EXPIRATION=24h

# Server Configuration
SERVER_HOST=127.0.0.1
SERVER_PORT=8080
RUST_LOG=info

# Application Configuration
APP_NAME=RapidAuther
APP_VERSION=0.1.0
ENVIRONMENT=development

# Security Configuration
BCRYPT_COST=12
PASSWORD_MIN_LENGTH=8
PASSWORD_MAX_LENGTH=128

# Rate Limiting (requests per minute)
RATE_LIMIT_PER_MINUTE=100

# CORS Configuration
ALLOWED_ORIGINS=http://localhost:3000,http://localhost:8080
```

## Database Schema

The application automatically creates the following tables:

### Users Table

```sql
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(50) UNIQUE NOT NULL,
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    role VARCHAR(20) NOT NULL DEFAULT 'member',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);
```

### Refresh Tokens Table

```sql
CREATE TABLE refresh_tokens (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token VARCHAR(255) UNIQUE NOT NULL,
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    is_revoked BOOLEAN NOT NULL DEFAULT false
);
```

### Audit Logs Table

```sql
CREATE TABLE audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    action VARCHAR(100) NOT NULL,
    resource_type VARCHAR(50),
    resource_id UUID,
    details JSONB,
    ip_address INET,
    user_agent TEXT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);
```

## Security Features

- **Password Hashing**: Uses bcrypt with configurable cost
- **JWT Tokens**: Secure token-based authentication
- **Token Refresh**: Automatic token refresh mechanism
- **Role-Based Access Control**: Hierarchical permission system
- **Input Validation**: Comprehensive request validation
- **Audit Logging**: Complete audit trail of all actions
- **CORS Protection**: Configurable cross-origin resource sharing
- **SQL Injection Protection**: Parameterized queries with SQLx

## Error Handling

The API returns consistent error responses:

```json
{
  "success": false,
  "message": "Error description",
  "errors": ["Detailed error 1", "Detailed error 2"],
  "timestamp": "2024-01-01T00:00:00Z"
}
```

Common HTTP status codes:

- `200`: Success
- `201`: Created
- `400`: Bad Request (validation errors)
- `401`: Unauthorized (invalid/missing token)
- `403`: Forbidden (insufficient permissions)
- `404`: Not Found
- `409`: Conflict (duplicate resource)
- `500`: Internal Server Error

## Development

### Running Tests

```bash
cargo test
```

### Code Formatting

```bash
cargo fmt
```

### Linting

```bash
cargo clippy
```

### Database Migrations

The application uses SQLx for database management. Schema changes are handled automatically on startup.

## Production Deployment

1. **Set Environment Variables**

   - Change `JWT_SECRET` to a strong, unique secret
   - Set `ENVIRONMENT=production`
   - Configure production database URL
   - Set appropriate CORS origins

2. **Database Setup**

   - Ensure PostgreSQL is properly configured
   - Set up connection pooling
   - Configure backups

3. **Security Considerations**

   - Use HTTPS in production
   - Implement rate limiting
   - Set up monitoring and logging
   - Regular security updates

4. **Docker Deployment** (Optional)

   ```dockerfile
   FROM rust:1.70 as builder
   WORKDIR /app
   COPY . .
   RUN cargo build --release

   FROM debian:bullseye-slim
   RUN apt-get update && apt-get install -y libpq-dev && rm -rf /var/lib/apt/lists/*
   COPY --from=builder /app/target/release/rapidauther /usr/local/bin/
   CMD ["rapidauther"]
   ```

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests for new functionality
5. Ensure all tests pass
6. Submit a pull request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Support

For support and questions:

- Create an issue in the repository
- Check the documentation
- Review the audit logs for debugging

## Roadmap

- [ ] Rate limiting middleware
- [ ] Email verification
- [ ] Password reset functionality
- [ ] Two-factor authentication
- [ ] API documentation with OpenAPI/Swagger
- [ ] GraphQL support
- [ ] Microservices architecture support
- [ ] Kubernetes deployment manifests
- [ ] Performance monitoring and metrics
