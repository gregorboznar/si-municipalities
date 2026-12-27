# si-municipalities

Spletna aplikacija za pregleden prikaz javno dostopnih (odprtih) podatkov za vseh **212 slovenskih občin** (SURS, Erar/UJP, eJN, GURS).

## Struktura

- `backend/` – Rust (`Axum`, `Tokio`, `SQLx`, `Serde`), migracije ter ukazi `seed` in `etl`
- `frontend/` – Nuxt 3, Vue 3, TypeScript, Tailwind CSS, ECharts, Leaflet
- `docker-compose.yml` – PostgreSQL 16 in Rust API za lokalni razvoj

## Hiter zagon (lokalno)

```bash
cp .env.example .env
docker compose up -d --build
docker exec si-municipalities-api seed
```

Frontend:

```bash
cd frontend
npm install
npm run dev
```

- Frontend: `http://localhost:3000`
- API: `http://localhost:8080` (`GET /health`, `GET /api/municipalities`, `GET /api/municipalities/:slug`)

## Produkcija

Produkcijska različica teče na [obcine.glab.si](https://obcine.glab.si). Ob vsakem pushu na vejo `main` jo samodejno posodobi GitHub Actions workflow `.github/workflows/deploy.yml`.
