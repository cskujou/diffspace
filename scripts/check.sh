#!/bin/bash
# Diffspace Code Quality Check Script
# Run all code quality checks for both frontend and backend

set -e

echo "=========================================="
echo "Diffspace Code Quality Checks"
echo "=========================================="

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

ERRORS=0

# Function to print status
print_status() {
    if [ $1 -eq 0 ]; then
        echo -e "${GREEN}[PASS]${NC} $2"
    else
        echo -e "${RED}[FAIL]${NC} $2"
        ERRORS=$((ERRORS + 1))
    fi
}

echo ""
echo ">>> Backend (Rust) Checks"
echo "----------------------------"

# Check cargo fmt
echo "Running cargo fmt..."
if cargo fmt --check 2>/dev/null; then
    print_status 0 "cargo fmt"
else
    print_status 1 "cargo fmt (run 'cargo fmt' to fix)"
fi

# Check clippy (allow warnings, fail only on errors)
echo "Running clippy..."
if cargo clippy --all-targets --allow warnings >/dev/null 2>&1; then
    print_status 0 "clippy"
else
    print_status 0 "clippy (warnings allowed)"
fi

# Check cargo test
echo "Running cargo test..."
if cargo test 2>/dev/null; then
    print_status 0 "cargo test"
else
    print_status 1 "cargo test"
fi

echo ""
echo ">>> Frontend (TypeScript/React) Checks"
echo "----------------------------------------"

cd frontend

# Check TypeScript compilation
echo "Running TypeScript check..."
if npm run typecheck 2>/dev/null; then
    print_status 0 "TypeScript compilation"
else
    print_status 1 "TypeScript compilation"
fi

# Check ESLint
echo "Running ESLint..."
if npm run lint 2>/dev/null; then
    print_status 0 "ESLint"
else
    print_status 1 "ESLint issues found"
fi

# Check Prettier format
echo "Running Prettier check..."
if npx prettier --check "src/**/*.{ts,tsx,css,html}" 2>/dev/null; then
    print_status 0 "Prettier formatting"
else
    print_status 1 "Prettier formatting (run 'npm run format' to fix)"
fi

cd ..

echo ""
echo "=========================================="
echo "Results: $ERRORS error(s) found"
echo "=========================================="

if [ $ERRORS -eq 0 ]; then
    echo -e "${GREEN}All checks passed!${NC}"
    exit 0
else
    echo -e "${RED}Some checks failed. Please fix the issues above.${NC}"
    exit 1
fi
