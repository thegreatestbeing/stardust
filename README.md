# Stardust - Product Management System

A full-stack web application with Rust backend and Next.js frontend, featuring REST and gRPC APIs, JWT authentication, and barcode generation.

## Features

- **Backend (Rust)**
  - REST API using Axum framework
  - gRPC API using Tonic
  - JWT authentication with refresh tokens
  - PostgreSQL database integration
  - Barcode generation (Code128) for products
  - Password hashing with bcrypt

- **Frontend (Next.js)**
  - TypeScript
  - User authentication (login/register)
  - Product management (CRUD operations)
  - Barcode generation and display
  - Responsive UI

## Project Structure

```
stardust/
├── backend/          # Rust backend
│   ├── src/
│   ├── proto/        # gRPC proto definitions
│   └── migrations/   # Database migrations
├── frontend/         # Next.js frontend
│   ├── app/
│   └── lib/
└── README.md
```

## Prerequisites

- Rust (latest stable version)
- Node.js 18+ and npm
- PostgreSQL database

## Backend Setup

1. Navigate to the backend directory:
```bash
cd backend
```

2. Create a `.env` file (copy from `.env.example`):
```bash
cp .env.example .env
```

3. Update the `.env` file with your database credentials:
```
DATABASE_URL=postgresql://username:password@localhost/stardust
JWT_SECRET=your-secret-key-change-in-production
REST_PORT=3000
GRPC_PORT=50051
```

4. Create the database:
```bash
createdb stardust
```

5. Run migrations:
```bash
psql -d stardust -f migrations/001_initial.sql
```

6. Build and run the backend:
```bash
cargo build
cargo run
```

The backend will start on:
- REST API: http://localhost:3000
- gRPC: localhost:50051

## Frontend Setup

1. Navigate to the frontend directory:
```bash
cd frontend
```

2. Install dependencies:
```bash
npm install
```

3. Create a `.env.local` file:
```
NEXT_PUBLIC_API_URL=http://localhost:3000
```

4. Run the development server:
```bash
npm run dev
```

The frontend will start on http://localhost:3001 (or next available port)

## API Endpoints

### REST API

#### Authentication
- `POST /api/auth/register` - Register a new user
- `POST /api/auth/login` - Login
- `POST /api/auth/refresh` - Refresh access token

#### Products
- `GET /api/products` - List products (with pagination)
- `GET /api/products/:id` - Get a product
- `POST /api/products` - Create a product
- `PUT /api/products/:id` - Update a product
- `DELETE /api/products/:id` - Delete a product
- `POST /api/products/:id/barcode` - Generate barcode for a product

### gRPC API

The gRPC API provides the same functionality as the REST API. See `backend/proto/` for service definitions.

## Usage

1. Start the backend server
2. Start the frontend development server
3. Navigate to http://localhost:3001
4. Register a new account or login
5. Manage products and generate barcodes

## Development

### Backend
- The backend uses Axum for REST and Tonic for gRPC
- Database migrations are in `backend/migrations/`
- Proto files are in `backend/proto/`

### Frontend
- Uses Next.js 14 with App Router
- API client is in `frontend/lib/api.ts`
- Pages are in `frontend/app/`

## License

MIT

