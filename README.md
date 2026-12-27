# si-municipalities (MVP)

Monorepo spletne aplikacije za pregleden prikaz **izključno javno dostopnih (odprtih) podatkov za vseh 212 slovenskih občin** (SURS, Erar/UJP, eJN, GURS).

## Struktura projekta

```text
si-municipalities/
├── docker-compose.yml       # PostgreSQL 16 (pripravljen za nadgradnjo na PostGIS)
├── .env.example             # Predloga okoljskih spremenljivk
├── backend/                 # Rust (Axum + Tokio + SQLx + Serde)
│   ├── Cargo.toml
│   ├── migrations/
│   │   └── 20250101000001_init.sql
│   └── src/
│       ├── main.rs          # REST API strežnik
│       ├── lib.rs
│       ├── db.rs
│       ├── error.rs
│       ├── models.rs
│       ├── routes.rs
│       └── bin/
│           ├── seed.rs      # Seed skript za 5 občin
│           └── etl.rs       # Pripravljen vstop za prihodnje ETL skripte (SURS/Erar/eJN)
└── frontend/                # Nuxt 3 + Vue 3 + TypeScript + Tailwind + ECharts + Leaflet
    ├── nuxt.config.ts
    ├── package.json
    ├── types/municipality.ts
    ├── utils/format.ts
    ├── layouts/default.vue
    ├── components/
    │   ├── EChartBox.vue
    │   └── MunicipalityMap.vue
    └── pages/
        ├── index.vue
        └── obcina/[slug].vue
```

## Hiter zagon (lokalno)

### 1. Okoljske spremenljivke in PostgreSQL
```bash
cp .env.example .env
docker compose up -d
```

### 2. Backend (Rust API + migracije + seed)
```bash
cd backend
# Migracije se samodejno zaženejo ob zagonu seed ali API strežnika
cargo run --bin seed
cargo run
```
API bo na voljo na `http://localhost:8080`:
- `GET /health`
- `GET /api/municipalities` (neobvezni parametri: `q`, `region`, `sort`, `order`)
- `GET /api/municipalities/:slug` (npr. `ljubljana`, `maribor`, `koper`, `kranj`, `skofja-loka`)

### 3. Frontend (Nuxt 3)
```bash
cd frontend
npm install
npm run dev
```
Aplikacija bo na voljo na `http://localhost:3000`.

## Podatkovni sloj (PostgreSQL)

Migracija [20250101000001_init.sql](backend/migrations/20250101000001_init.sql) ustvari 4 tabele:
1. `municipalities` – osnovni podatki, koordinate in `boundary_geojson` (pripravljeno na kasnejši prehod na PostGIS `geometry(MultiPolygon, 4326)`).
2. `demographics` – letni kazalniki SURS (prebivalci, povprečna starost, neto dohodek, izobrazba, tuji državljani, brezposelnost).
3. `payments` – letna zbirna izplačila občine (Erar / UJP), št. nakazil in `top_recipients` (`JSONB`).
4. `public_procurements` – javna naročila (eJN), ocenjena in končna vrednost, št. ponudb in izračunan stolpec `is_single_bid` (`bids_count = 1`).

## Naslednji koraki (po potrditvi)

- Implementacija realnih Rust ETL zajemalnikov v `backend/src/bin/etl.rs` za:
  - **SURS SiStat API** (vseh 212 občin),
  - **Erar / UJP** (letna izplačila in top prejemniki),
  - **Portal javnih naročil (eJN)** (objave in število ponudb),
  - **GURS / eProstor** (meje vseh 212 občin kot GeoJSON / PostGIS).
