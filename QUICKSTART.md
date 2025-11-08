# Quick Start Guide

## Prerequisites

Before running the application, make sure you have:
- **Rust** installed (https://rustup.rs/)
- **Node.js 18+** and npm installed (https://nodejs.org/)
- **PostgreSQL** installed and running (https://www.postgresql.org/download/)

## Step-by-Step Setup

### 1. Database Setup

First, create the PostgreSQL database and run migrations:

**Windows (PowerShell):**
```powershell
# Create database
createdb stardust

# Run migrations (adjust path if needed)
psql -d stardust -f backend\migrations\001_initial.sql
```

**Linux/Mac:**
```bash
# Create database
createdb stardust

# Run migrations
psql -d stardust -f backend/migrations/001_initial.sql
```

### 2. Backend Setup

**Windows (PowerShell):**
```powershell
# Navigate to backend directory
cd backend

# Copy environment file
Copy-Item env.example .env

# Edit .env file with your database credentials
# DATABASE_URL=postgresql://username:password@localhost/stardust
# JWT_SECRET=your-secret-key-change-in-production

# Build and run
cargo build
cargo run
```

**Linux/Mac:**
```bash
# Navigate to backend directory
cd backend

# Copy environment file
cp env.example .env

# Edit .env file with your database credentials
# DATABASE_URL=postgresql://username:password@localhost/stardust
# JWT_SECRET=your-secret-key-change-in-production

# Build and run
cargo build
cargo run
```

The backend will start on:
- **REST API**: http://localhost:3000
- **gRPC**: localhost:50051

### 3. Frontend Setup

Open a **new terminal window** (keep backend running):

**Windows (PowerShell):**
```powershell
# Navigate to frontend directory
cd frontend

# Install dependencies
npm install

# Create .env.local file
@"
NEXT_PUBLIC_API_URL=http://localhost:3000
"@ | Out-File -FilePath .env.local -Encoding utf8

# Run development server
npm run dev
```

**Linux/Mac:**
```bash
# Navigate to frontend directory
cd frontend

# Install dependencies
npm install

# Create .env.local file
echo "NEXT_PUBLIC_API_URL=http://localhost:3000" > .env.local

# Run development server
npm run dev
```

The frontend will start on **http://localhost:3001** (or next available port)

## Running the Application

1. **Start PostgreSQL** (if not already running)

2. **Start Backend** (Terminal 1):
   ```bash
   cd backend
   cargo run
   ```

3. **Start Frontend** (Terminal 2):
   ```bash
   cd frontend
   npm run dev
   ```

4. **Open Browser**: Navigate to http://localhost:3001

5. **Register/Login**: Create an account or login with existing credentials

6. **Manage Products**: Add, edit, delete products and generate barcodes!

## Troubleshooting

### Backend won't start
- Check PostgreSQL is running: `pg_isready`
- Verify database exists: `psql -l | grep stardust`
- Check `.env` file has correct `DATABASE_URL`
- Make sure ports 3000 and 50051 are not in use

### Frontend won't connect
- Verify backend is running on http://localhost:3000
- Check `.env.local` has correct `NEXT_PUBLIC_API_URL`
- Check browser console for errors

### Database connection errors
- Verify PostgreSQL is running
- Check database credentials in `.env`
- Ensure database `stardust` exists
- Run migrations: `psql -d stardust -f backend/migrations/001_initial.sql`

## Default Configuration

- **REST API Port**: 3000
- **gRPC Port**: 50051
- **Frontend Port**: 3001 (Next.js default)
- **Database**: stardust (PostgreSQL)

## Next Steps

- Customize JWT secret in `.env` for production
- Configure CORS settings if needed
- Set up proper database credentials
- Deploy to your preferred hosting platform


