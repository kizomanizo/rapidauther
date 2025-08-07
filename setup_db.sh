#!/bin/bash

# RapidAuther Database Setup Script

echo "Setting up RapidAuther database..."

# Check if PostgreSQL is running
if ! pg_isready -h localhost -p 5432 -U postgres > /dev/null 2>&1; then
    echo "Error: PostgreSQL is not running or not accessible"
    echo "Please start PostgreSQL and ensure it's accessible with:"
    echo "  - Username: postgres"
    echo "  - Password: P057gr35"
    echo "  - Port: 5432"
    exit 1
fi

# Create database if it doesn't exist
echo "Creating database 'rapidauther_db'..."
psql -h localhost -U postgres -c "CREATE DATABASE rapidauther_db;" 2>/dev/null || echo "Database already exists or error occurred"

# Enable required extensions
echo "Enabling required extensions..."
psql -h localhost -U postgres -d rapidauther_db -c "CREATE EXTENSION IF NOT EXISTS \"uuid-ossp\";"
psql -h localhost -U postgres -d rapidauther_db -c "CREATE EXTENSION IF NOT EXISTS \"pgcrypto\";"

echo "Database setup complete!"
echo ""
echo "You can now run the application with:"
echo "  cargo run"
echo ""
echo "Or use Docker Compose:"
echo "  docker-compose up -d" 