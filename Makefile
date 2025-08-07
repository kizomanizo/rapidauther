.PHONY: help build test run clean docker-build docker-run docker-stop fmt clippy check

# Default target
help:
	@echo "RapidAuther - Role-Based Authentication API"
	@echo ""
	@echo "Available commands:"
	@echo "  build        - Build the application in release mode"
	@echo "  test         - Run all tests"
	@echo "  run          - Run the application in development mode"
	@echo "  clean        - Clean build artifacts"
	@echo "  fmt          - Format code with rustfmt"
	@echo "  clippy       - Run clippy linter"
	@echo "  check        - Check code without building"
	@echo "  docker-build - Build Docker image"
	@echo "  docker-run   - Run with Docker Compose"
	@echo "  docker-stop  - Stop Docker Compose services"

# Build the application
build:
	cargo build --release

# Run tests
test:
	cargo test

# Run the application
run:
	cargo run

# Clean build artifacts
clean:
	cargo clean

# Format code
fmt:
	cargo fmt

# Run clippy
clippy:
	cargo clippy -- -D warnings

# Check code
check:
	cargo check

# Build Docker image
docker-build:
	docker build -t rapidauther .

# Run with Docker Compose
docker-run:
	docker-compose up -d

# Stop Docker Compose services
docker-stop:
	docker-compose down

# Development setup
dev-setup:
	@echo "Setting up development environment..."
	@echo "1. Installing dependencies..."
	cargo build
	@echo "2. Setting up database..."
	@echo "   Make sure PostgreSQL is running with:"
	@echo "   - Username: postgres"
	@echo "   - Password: P057gr35"
	@echo "   - Database: rapidauther_db"
	@echo "3. Running tests..."
	cargo test
	@echo "Setup complete! Run 'make run' to start the application."

# Production build
prod-build:
	@echo "Building for production..."
	cargo build --release
	@echo "Production build complete!"

# Database setup
db-setup:
	@echo "Setting up database..."
	@echo "Make sure PostgreSQL is running and accessible with the credentials in .env"
	@echo "The application will automatically create the necessary tables on first run."

# Security check
security-check:
	@echo "Running security checks..."
	cargo audit
	cargo clippy -- -D warnings
	@echo "Security checks complete!" 