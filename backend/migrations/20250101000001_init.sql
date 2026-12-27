-- Inicialna shema za si-municipalities (MVP)
-- Opomba za PostGIS: ob nadgradnji na postgis/postgis omogoči:
--   CREATE EXTENSION IF NOT EXISTS postgis;
--   ALTER TABLE municipalities ADD COLUMN geom geometry(MultiPolygon, 4326);

CREATE TABLE IF NOT EXISTS municipalities (
    id SERIAL PRIMARY KEY,
    code VARCHAR(10) NOT NULL UNIQUE,
    slug VARCHAR(120) NOT NULL UNIQUE,
    name VARCHAR(120) NOT NULL,
    region VARCHAR(120) NOT NULL,
    is_urban BOOLEAN NOT NULL DEFAULT FALSE,
    area_km2 DOUBLE PRECISION,
    latitude DOUBLE PRECISION NOT NULL,
    longitude DOUBLE PRECISION NOT NULL,
    boundary_geojson JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_municipalities_slug ON municipalities (slug);
CREATE INDEX IF NOT EXISTS idx_municipalities_region ON municipalities (region);

CREATE TABLE IF NOT EXISTS demographics (
    id SERIAL PRIMARY KEY,
    municipality_id INTEGER NOT NULL REFERENCES municipalities(id) ON DELETE CASCADE,
    year INTEGER NOT NULL,
    population INTEGER NOT NULL,
    avg_age DOUBLE PRECISION NOT NULL,
    net_income_per_capita DOUBLE PRECISION NOT NULL, -- EUR / leto (povprečni neto dohodek na prebivalca)
    higher_education_pct DOUBLE PRECISION NOT NULL,  -- % prebivalcev z višje-/visokošolsko izobrazbo
    foreign_citizens_pct DOUBLE PRECISION NOT NULL,  -- % tujih državljanov
    unemployment_rate DOUBLE PRECISION NOT NULL,     -- % registrirane brezposelnosti
    source VARCHAR(50) NOT NULL DEFAULT 'SURS',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (municipality_id, year)
);

CREATE INDEX IF NOT EXISTS idx_demographics_municipality_year ON demographics (municipality_id, year DESC);

CREATE TABLE IF NOT EXISTS payments (
    id SERIAL PRIMARY KEY,
    municipality_id INTEGER NOT NULL REFERENCES municipalities(id) ON DELETE CASCADE,
    year INTEGER NOT NULL,
    total_amount DOUBLE PRECISION NOT NULL,          -- Skupna izplačila občine v EUR
    payment_count INTEGER NOT NULL,                  -- Število nakazil
    top_recipients JSONB NOT NULL DEFAULT '[]'::jsonb,
    source VARCHAR(50) NOT NULL DEFAULT 'ERAR',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (municipality_id, year)
);

CREATE INDEX IF NOT EXISTS idx_payments_municipality_year ON payments (municipality_id, year DESC);

CREATE TABLE IF NOT EXISTS public_procurements (
    id SERIAL PRIMARY KEY,
    municipality_id INTEGER NOT NULL REFERENCES municipalities(id) ON DELETE CASCADE,
    external_id VARCHAR(80) NOT NULL UNIQUE,
    title TEXT NOT NULL,
    category VARCHAR(80) NOT NULL,
    procedure_type VARCHAR(120) NOT NULL,
    estimated_value DOUBLE PRECISION,
    final_value DOUBLE PRECISION,
    bids_count INTEGER,
    is_single_bid BOOLEAN GENERATED ALWAYS AS (bids_count = 1) STORED,
    contractor_name VARCHAR(255),
    published_date DATE NOT NULL,
    awarded_date DATE,
    status VARCHAR(40) NOT NULL DEFAULT 'awarded',
    source_url TEXT,
    source VARCHAR(50) NOT NULL DEFAULT 'eJN',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_procurements_municipality_date ON public_procurements (municipality_id, published_date DESC);
CREATE INDEX IF NOT EXISTS idx_procurements_single_bid ON public_procurements (is_single_bid) WHERE is_single_bid = TRUE;
