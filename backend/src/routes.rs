use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;

use crate::{
    error::AppError,
    models::{
        DemographicsRecord, MunicipalitiesListResponse, MunicipalityDetailResponse,
        MunicipalityKpis, MunicipalityRecord, MunicipalitySummary, PaymentYearRecord,
        PublicProcurementRecord,
    },
};

#[derive(Debug, Deserialize)]
pub struct ListMunicipalitiesQuery {
    pub q: Option<String>,
    pub region: Option<String>,
    pub sort: Option<String>,
    pub order: Option<String>,
}

pub async fn health(State(pool): State<PgPool>) -> Result<Json<Value>, AppError> {
    sqlx::query("SELECT 1").execute(&pool).await?;
    Ok(Json(json!({
        "status": "ok",
        "service": "si-municipalities-backend",
        "database": "connected"
    })))
}

pub async fn list_municipalities(
    State(pool): State<PgPool>,
    Query(params): Query<ListMunicipalitiesQuery>,
) -> Result<Json<MunicipalitiesListResponse>, AppError> {
    let mut rows = sqlx::query_as::<_, MunicipalitySummary>(
        r#"
        SELECT
            m.id,
            m.code,
            m.slug,
            m.name,
            m.region,
            m.is_urban,
            m.area_km2,
            m.latitude,
            m.longitude,
            d.year AS demo_year,
            d.population,
            d.avg_age,
            d.net_income_per_capita,
            d.higher_education_pct,
            d.foreign_citizens_pct,
            d.unemployment_rate,
            p.year AS payments_year,
            p.total_amount AS total_payments,
            p.payment_count,
            CASE
                WHEN d.population IS NOT NULL AND d.population > 0 AND p.total_amount IS NOT NULL
                THEN ROUND((p.total_amount / d.population)::numeric, 2)::double precision
                ELSE NULL
            END AS payments_per_capita,
            COALESCE(pr.procurements_count, 0) AS procurements_count,
            COALESCE(pr.single_bid_count, 0) AS single_bid_count,
            CASE
                WHEN COALESCE(pr.awarded_count, 0) > 0
                THEN ROUND(((pr.single_bid_count::double precision / pr.awarded_count::double precision) * 100.0)::numeric, 1)::double precision
                ELSE NULL
            END AS single_bid_pct
        FROM municipalities m
        LEFT JOIN LATERAL (
            SELECT year, population, avg_age, net_income_per_capita,
                   higher_education_pct, foreign_citizens_pct, unemployment_rate
            FROM demographics
            WHERE municipality_id = m.id
            ORDER BY year DESC
            LIMIT 1
        ) d ON TRUE
        LEFT JOIN LATERAL (
            SELECT year, total_amount, payment_count
            FROM payments
            WHERE municipality_id = m.id
            ORDER BY year DESC
            LIMIT 1
        ) p ON TRUE
        LEFT JOIN LATERAL (
            SELECT
                COUNT(*)::bigint AS procurements_count,
                COUNT(*) FILTER (WHERE status = 'awarded' AND bids_count IS NOT NULL)::bigint AS awarded_count,
                COUNT(*) FILTER (WHERE is_single_bid IS TRUE)::bigint AS single_bid_count
            FROM public_procurements
            WHERE municipality_id = m.id
        ) pr ON TRUE
        ORDER BY m.name ASC
        "#,
    )
    .fetch_all(&pool)
    .await?;

    if let Some(q) = params.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let q_lower = q.to_lowercase();
        rows.retain(|m| {
            m.name.to_lowercase().contains(&q_lower)
                || m.region.to_lowercase().contains(&q_lower)
                || m.code.to_lowercase().contains(&q_lower)
        });
    }

    if let Some(region) = params
        .region
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let r_lower = region.to_lowercase();
        rows.retain(|m| m.region.to_lowercase() == r_lower);
    }

    let descending = params
        .order
        .as_deref()
        .map(|o| o.eq_ignore_ascii_case("desc"))
        .unwrap_or(false);

    if let Some(sort) = params.sort.as_deref() {
        rows.sort_by(|a, b| {
            let ord = match sort {
                "name" => a.name.cmp(&b.name),
                "region" => a.region.cmp(&b.region),
                "population" => a.population.cmp(&b.population),
                "avg_age" => cmp_opt_f64(a.avg_age, b.avg_age),
                "net_income_per_capita" => {
                    cmp_opt_f64(a.net_income_per_capita, b.net_income_per_capita)
                }
                "unemployment_rate" => cmp_opt_f64(a.unemployment_rate, b.unemployment_rate),
                "payments_per_capita" => cmp_opt_f64(a.payments_per_capita, b.payments_per_capita),
                "total_payments" => cmp_opt_f64(a.total_payments, b.total_payments),
                "procurements_count" => a.procurements_count.cmp(&b.procurements_count),
                "single_bid_pct" => cmp_opt_f64(a.single_bid_pct, b.single_bid_pct),
                _ => a.name.cmp(&b.name),
            };
            if descending {
                ord.reverse()
            } else {
                ord
            }
        });
    }

    Ok(Json(MunicipalityListResult { items: rows }.into()))
}

struct MunicipalityListResult {
    items: Vec<MunicipalitySummary>,
}

impl From<MunicipalityListResult> for MunicipalitiesListResponse {
    fn from(value: MunicipalityListResult) -> Self {
        Self {
            count: value.items.len(),
            items: value.items,
        }
    }
}

fn cmp_opt_f64(a: Option<f64>, b: Option<f64>) -> std::cmp::Ordering {
    match (a, b) {
        (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
        (Some(_), None) => std::cmp::Ordering::Greater,
        (None, Some(_)) => std::cmp::Ordering::Less,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

pub async fn get_municipality_by_slug(
    State(pool): State<PgPool>,
    Path(slug): Path<String>,
) -> Result<Json<MunicipalityDetailResponse>, AppError> {
    let municipality = sqlx::query_as::<_, MunicipalityRecord>(
        r#"
        SELECT id, code, slug, name, region, is_urban, area_km2,
               latitude, longitude, boundary_geojson, updated_at
        FROM municipalities
        WHERE slug = $1
        "#,
    )
    .bind(&slug)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Občina s slugom '{slug}' ne obstaja.")))?;

    let demographics_history = sqlx::query_as::<_, DemographicsRecord>(
        r#"
        SELECT id, year, population, avg_age, net_income_per_capita,
               higher_education_pct, foreign_citizens_pct, unemployment_rate, source
        FROM demographics
        WHERE municipality_id = $1
        ORDER BY year ASC
        "#,
    )
    .bind(municipality.id)
    .fetch_all(&pool)
    .await?;

    let payments_history = sqlx::query_as::<_, PaymentYearRecord>(
        r#"
        SELECT id, year, total_amount, payment_count, top_recipients, source
        FROM payments
        WHERE municipality_id = $1
        ORDER BY year ASC
        "#,
    )
    .bind(municipality.id)
    .fetch_all(&pool)
    .await?;

    let procurements = sqlx::query_as::<_, PublicProcurementRecord>(
        r#"
        SELECT id, external_id, title, category, procedure_type,
               estimated_value, final_value, bids_count, is_single_bid,
               contractor_name, published_date, awarded_date, status,
               source_url, source
        FROM public_procurements
        WHERE municipality_id = $1
        ORDER BY published_date DESC, id DESC
        "#,
    )
    .bind(municipality.id)
    .fetch_all(&pool)
    .await?;

    let latest_demo = demographics_history.last();
    let latest_payment = payments_history.last();

    let latest_payments_per_capita = match (latest_demo, latest_payment) {
        (Some(d), Some(p)) if d.population > 0 => {
            Some(((p.total_amount / d.population as f64) * 100.0).round() / 100.0)
        }
        _ => None,
    };

    let procurements_count = procurements.len() as i64;
    let awarded_procurements_count = procurements
        .iter()
        .filter(|p| p.status == "awarded" && p.bids_count.is_some())
        .count() as i64;
    let single_bid_count = procurements
        .iter()
        .filter(|p| p.is_single_bid == Some(true))
        .count() as i64;
    let single_bid_pct = if awarded_procurements_count > 0 {
        Some(
            ((single_bid_count as f64 / awarded_procurements_count as f64) * 1000.0).round()
                / 10.0,
        )
    } else {
        None
    };

    let total_procurement_value = procurements
        .iter()
        .filter_map(|p| p.final_value.or(p.estimated_value))
        .sum();

    let kpis = MunicipalityKpis {
        population: latest_demo.map(|d| d.population),
        avg_age: latest_demo.map(|d| d.avg_age),
        net_income_per_capita: latest_demo.map(|d| d.net_income_per_capita),
        higher_education_pct: latest_demo.map(|d| d.higher_education_pct),
        foreign_citizens_pct: latest_demo.map(|d| d.foreign_citizens_pct),
        unemployment_rate: latest_demo.and_then(|d| d.unemployment_rate),
        latest_payments_year: latest_payment.map(|p| p.year),
        latest_total_payments: latest_payment.map(|p| p.total_amount),
        latest_payments_per_capita,
        latest_payment_count: latest_payment.map(|p| p.payment_count),
        procurements_count,
        awarded_procurements_count,
        single_bid_count,
        single_bid_pct,
        total_procurement_value,
    };

    Ok(Json(MunicipalityDetailResponse {
        municipality,
        kpis,
        demographics_history,
        payments_history,
        procurements,
    }))
}
