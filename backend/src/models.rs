use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MunicipalitySummary {
    pub id: i32,
    pub code: String,
    pub slug: String,
    pub name: String,
    pub region: String,
    pub is_urban: bool,
    pub area_km2: Option<f64>,
    pub latitude: f64,
    pub longitude: f64,
    // Najnovejši demografski podatki (SURS)
    pub demo_year: Option<i32>,
    pub population: Option<i32>,
    pub avg_age: Option<f64>,
    pub net_income_per_capita: Option<f64>,
    pub higher_education_pct: Option<f64>,
    pub foreign_citizens_pct: Option<f64>,
    pub unemployment_rate: Option<f64>,
    // Najnovejša letna izplačila (Erar / UJP)
    pub payments_year: Option<i32>,
    pub total_payments: Option<f64>,
    pub payment_count: Option<i32>,
    pub payments_per_capita: Option<f64>,
    // Javna naročila (eJN)
    pub procurements_count: i64,
    pub single_bid_count: i64,
    pub single_bid_pct: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MunicipalityRecord {
    pub id: i32,
    pub code: String,
    pub slug: String,
    pub name: String,
    pub region: String,
    pub is_urban: bool,
    pub area_km2: Option<f64>,
    pub latitude: f64,
    pub longitude: f64,
    pub boundary_geojson: Option<serde_json::Value>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DemographicsRecord {
    pub id: i32,
    pub year: i32,
    pub population: i32,
    pub avg_age: f64,
    pub net_income_per_capita: f64,
    pub higher_education_pct: f64,
    pub foreign_citizens_pct: f64,
    pub unemployment_rate: Option<f64>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopRecipient {
    pub name: String,
    pub tax_id: Option<String>,
    pub amount: f64,
    pub count: i32,
    pub category: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PaymentYearRecord {
    pub id: i32,
    pub year: i32,
    pub total_amount: f64,
    pub payment_count: i32,
    pub top_recipients: serde_json::Value,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PublicProcurementRecord {
    pub id: i32,
    pub external_id: String,
    pub title: String,
    pub category: String,
    pub procedure_type: String,
    pub estimated_value: Option<f64>,
    pub final_value: Option<f64>,
    pub bids_count: Option<i32>,
    pub is_single_bid: Option<bool>,
    pub contractor_name: Option<String>,
    pub published_date: NaiveDate,
    pub awarded_date: Option<NaiveDate>,
    pub status: String,
    pub source_url: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MunicipalityKpis {
    pub population: Option<i32>,
    pub avg_age: Option<f64>,
    pub net_income_per_capita: Option<f64>,
    pub higher_education_pct: Option<f64>,
    pub foreign_citizens_pct: Option<f64>,
    pub unemployment_rate: Option<f64>,
    pub latest_payments_year: Option<i32>,
    pub latest_total_payments: Option<f64>,
    pub latest_payments_per_capita: Option<f64>,
    pub latest_payment_count: Option<i32>,
    pub procurements_count: i64,
    pub awarded_procurements_count: i64,
    pub single_bid_count: i64,
    pub single_bid_pct: Option<f64>,
    pub total_procurement_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MunicipalityDetailResponse {
    pub municipality: MunicipalityRecord,
    pub kpis: MunicipalityKpis,
    pub demographics_history: Vec<DemographicsRecord>,
    pub payments_history: Vec<PaymentYearRecord>,
    pub procurements: Vec<PublicProcurementRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MunicipalitiesListResponse {
    pub count: usize,
    pub items: Vec<MunicipalitySummary>,
}
