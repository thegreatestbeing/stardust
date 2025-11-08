# How to Run the Application

## Quick Start (Windows PowerShell)

### 1. Setup Database

```powershell
# Create PostgreSQL database
createdb stardust

# Run database migrations
psql -d stardust -f backend\migrations\001_initial.sql
```

### 2. Configure Backend

```powershell
cd backend

# Create .env file from example
Copy-Item env.example .env

# Edit .env file - update DATABASE_URL with your PostgreSQL credentials:
# DATABASE_URL=postgresql://your_username:your_password@localhost/stardust
```

### 3. Run Backend

```powershell
# In backend directory
cargo run
```

✅ Backend will start on:
- REST API: http://localhost:3000
- gRPC: localhost:50051

### 4. Configure Frontend (New Terminal)

```powershell
cd frontend

# Install dependencies (first time only)
npm install

# Create .env.local file
"NEXT_PUBLIC_API_URL=http://localhost:3000" | Out-File -FilePath .env.local -Encoding utf8
```

### 5. Run Frontend

```powershell
# In frontend directory
npm run dev
```

✅ Frontend will start on: http://localhost:3001

## Complete Command Sequence

**Terminal 1 - Backend:**
```powershell
cd backend
Copy-Item env.example .env
# Edit .env with your database credentials
cargo run
```

**Terminal 2 - Frontend:**
```powershell
cd frontend
npm install
"NEXT_PUBLIC_API_URL=http://localhost:3000" | Out-File -FilePath .env.local -Encoding utf8
npm run dev
```

## Access the Application

1. Open browser: http://localhost:3001
2. Register a new account
3. Login and start managing products!

## Troubleshooting

**Backend errors:**
- Ensure PostgreSQL is running
- Check `.env` file has correct `DATABASE_URL`
- Verify database exists: `psql -l | Select-String stardust`

**Frontend errors:**
- Ensure backend is running on port 3000
- Check `.env.local` file exists
- Clear browser cache and reload

**Port conflicts:**
- Change `REST_PORT` in backend `.env` if 3000 is taken
- Update `NEXT_PUBLIC_API_URL` in frontend `.env.local` accordingly


