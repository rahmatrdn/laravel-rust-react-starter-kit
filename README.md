# Laravel Rust + Inertia React Starter Kit

A full-stack starter kit built with **Laravel for Rust**, **Inertia.js v3**, **React 19**, **TypeScript**, **Tailwind CSS v4**, and **shadcn/ui**.

<img width="1609" height="1062" alt="image" src="https://github.com/user-attachments/assets/01027d69-9bf0-4baa-b52d-567d38e89fb0" />

## Prerequisites

- **Rust** `1.99+` (Edition 2024)
- **Node.js** `22.18+` (or `24.11+` / `>= 26.0.0`) & **npm**
- **SQLite** (default database)
- **Laravel CLI** (`laravel`) — optional; you can also run commands via `cargo run -- <command>`

## Installation

1. **Install frontend dependencies**

   ```bash
   npm install
   ```

2. **Configure environment**

   Copy `.env.example` to `.env`:

   ```bash
   cp .env.example .env
   ```

   This project uses **SQLite** by default. Update `.env` with your SQLite settings (or adjust `DB_CONNECTION` and `DATABASE_URL` to match your database setup):

   ```env
   DB_CONNECTION=sqlite
   DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
   ```

   Ensure `APP_KEY` is set in `.env` (e.g. via `laravel key:generate`).

3. **Run database migrations**

   ```bash
   laravel migrate
   ```

4. **Start development servers**

   ```bash
   laravel dev
   ```

   This starts the Rust HTTP server, background queue worker, and Vite dev server concurrently. The app will be available at `http://localhost:8000`.

## Architecture

The project separates backend domain logic from HTTP/Inertia delivery and frontend views:

```text
├── database/
│   ├── migrations/        # SQL database migrations
│   ├── schema/            # Schema snapshots
│   └── seeders/           # Database seeders
├── resources/js/
│   ├── components/        # Reusable UI components (shadcn/ui)
│   ├── layouts/           # Shared page layouts
│   ├── pages/             # Inertia React pages (Auth, Dashboard, Users, etc.)
│   └── types/             # TypeScript definitions
├── src/
│   ├── app.rs             # Application bootstrap, auth, routing & middleware
│   ├── routes/            # Web, API, and broadcast channel routes
│   ├── http/
│   │   ├── handlers/      # HTTP/Inertia request handlers
│   │   └── middleware/    # Request middleware (e.g. HandleInertiaRequests)
│   ├── usecases/          # Application business logic / use cases
│   ├── repositories/      # Data access abstractions & SQL implementations
│   ├── models/            # Database models & factories
│   ├── events/ & listeners/
│   └── console/           # Artisan-style console commands
└── tests/                 # Feature & integration tests
```

### Request Flow

1. **Routing & Middleware** (`src/routes/`, `src/http/middleware/`): Incoming requests pass through session, auth, and Inertia middleware.
2. **Handlers** (`src/http/handlers/`): Validate input, invoke use cases, and return Inertia responses or redirects.
3. **Use Cases & Repositories** (`src/usecases/`, `src/repositories/`): Encapsulate business rules and database queries decoupled from HTTP.
4. **Frontend** (`resources/js/`): Inertia renders React pages with typed props and shared layout state.

## Common Commands

| Task | Command |
| :--- | :--- |
| Run tests | `cargo test` |
| Lint Rust | `cargo clippy --all-targets` |
| Format Rust | `cargo fmt` |
| Typecheck frontend | `npm run types:check` |
| Lint & format frontend | `npm run check` / `npm run check:fix` |
| Build frontend assets | `npm run build` |
