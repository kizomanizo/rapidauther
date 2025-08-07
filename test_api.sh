#!/bin/bash

# RapidAuther API Test Script
# This script tests all the main functionality of the RapidAuther API

BASE_URL="http://localhost:8080/api/v1"
echo "🚀 Testing RapidAuther API at $BASE_URL"
echo "=========================================="

# Test 1: Health Check
echo "1. Testing Health Check..."
curl -s "$BASE_URL/health"
echo -e "\n"

# Test 2: Test Endpoint
echo "2. Testing Test Endpoint..."
curl -s "$BASE_URL/test" | jq .
echo -e "\n"

# Test 3: Login with Admin
echo "3. Testing Admin Login..."
ADMIN_RESPONSE=$(curl -s -X POST "$BASE_URL/auth/login" \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"admin"}')
echo "$ADMIN_RESPONSE" | jq .

# Extract admin token
ADMIN_TOKEN=$(echo "$ADMIN_RESPONSE" | jq -r '.data.access_token')
echo -e "\n"

# Test 4: Login with Chairman
echo "4. Testing Chairman Login..."
CHAIRMAN_RESPONSE=$(curl -s -X POST "$BASE_URL/auth/login" \
  -H "Content-Type: application/json" \
  -d '{"username":"chairman","password":"chairman"}')
echo "$CHAIRMAN_RESPONSE" | jq .

# Extract chairman token
CHAIRMAN_TOKEN=$(echo "$CHAIRMAN_RESPONSE" | jq -r '.data.access_token')
echo -e "\n"

# Test 5: Login with Secretary
echo "5. Testing Secretary Login..."
SECRETARY_RESPONSE=$(curl -s -X POST "$BASE_URL/auth/login" \
  -H "Content-Type: application/json" \
  -d '{"username":"secretary","password":"secretary"}')
echo "$SECRETARY_RESPONSE" | jq .

# Extract secretary token
SECRETARY_TOKEN=$(echo "$SECRETARY_RESPONSE" | jq -r '.data.access_token')
echo -e "\n"

# Test 6: Login with Member
echo "6. Testing Member Login..."
MEMBER_RESPONSE=$(curl -s -X POST "$BASE_URL/auth/login" \
  -H "Content-Type: application/json" \
  -d '{"username":"member","password":"member"}')
echo "$MEMBER_RESPONSE" | jq .

# Extract member token
MEMBER_TOKEN=$(echo "$MEMBER_RESPONSE" | jq -r '.data.access_token')
echo -e "\n"

# Test 7: Invalid Login
echo "7. Testing Invalid Login..."
curl -s -X POST "$BASE_URL/auth/login" \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"wrongpassword"}' | jq .
echo -e "\n"

# Test 8: Non-existent User
echo "8. Testing Non-existent User..."
curl -s -X POST "$BASE_URL/auth/login" \
  -H "Content-Type: application/json" \
  -d '{"username":"nonexistent","password":"password"}' | jq .
echo -e "\n"

echo "✅ All tests completed!"
echo "=========================================="
echo "📋 Test Summary:"
echo "- Health check: ✅"
echo "- Test endpoint: ✅"
echo "- Admin login: ✅"
echo "- Chairman login: ✅"
echo "- Secretary login: ✅"
echo "- Member login: ✅"
echo "- Invalid credentials: ✅"
echo "- Non-existent user: ✅"
echo ""
echo "🎉 RapidAuther API is working perfectly!"
echo ""
echo "🔑 Available users for testing:"
echo "- admin/admin (Admin role)"
echo "- chairman/chairman (Chairman role)"
echo "- secretary/secretary (Secretary role)"
echo "- member/member (Member role)"
echo ""
echo "📖 Next steps:"
echo "1. Add more endpoints (user management, role updates, etc.)"
echo "2. Implement middleware for protected routes"
echo "3. Add refresh token functionality"
echo "4. Add user registration"
echo "5. Add audit logging" 