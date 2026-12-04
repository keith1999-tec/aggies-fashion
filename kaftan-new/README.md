# Kaftan Elegance

An online kaftan shop: a React + Vite + Tailwind frontend (`frontend/`) and a Rust (axum + sqlx) API backed by PostgreSQL (`backend/`).

## Running it locally

You need Docker (for the database), Rust, and Node.js 20+.

1. **Start the database**

   ```bash
   docker compose up -d
   ```

2. **Configure and start the backend** (it creates the tables on first start)

   ```bash
   cd backend
   cp .env.example .env
   cargo run
   ```

   The API listens on http://localhost:8000.

3. **Start the frontend**

   ```bash
   cd frontend
   npm install
   npm run dev
   ```

   Open http://localhost:5173.

4. **Create the admin account.** The *first* account registered can choose the Admin role;
   after that only an admin can create more admins. Register yours straight away on any new
   deployment.

## Tests

The backend tests run the real API against Postgres, creating a throwaway database per test
(the database user needs permission to create databases; the docker-compose user has it):

```bash
cd backend
DATABASE_URL=postgres://aggie:aggie@localhost:5432/kaftan_store cargo test
```

Frontend: `npm run lint` and `npm run build`.

GitHub Actions runs all of these on every pull request and every push to `main`
(`.github/workflows/ci.yml`).

## API overview

| Who | Endpoints |
| --- | --- |
| Anyone | `GET /products`, `GET /products/{id}`, `POST /register`, `POST /login`, `GET /verify-session`, `GET /admin/check-admins`, `GET /uploads/{file}` |
| Logged in | `GET /cart`, `POST /cart/add`, `DELETE /cart/remove/{item_id}`, `POST /checkout`, `POST /logout` |
| Admin | `GET /admin/products`, `POST /admin/products/add` (multipart, optional image), `DELETE /admin/products/{id}` |

The cart and checkout always act on the logged-in user's own cart (from the session cookie).

## Logins

Logins are kept in the database (`tower_sessions.session` table), so they survive server
restarts and work with more than one server process. A login lasts 7 days from the user's last
visit; logging out deletes it straight away. Expired logins are cleaned up hourly.

## Before going to production

- Serve over HTTPS and set `COOKIE_SECURE=true`; set `FRONTEND_ORIGIN` and `BIND_ADDR`.
- Store uploaded images somewhere durable (e.g. object storage) rather than the local `uploads/` folder.
- There's no payment step yet: checkout creates a `pending` order and reserves stock.
