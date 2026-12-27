use anyhow::{anyhow, Context, Result};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;
use sqlx::PgPool;
use std::collections::{BTreeMap, HashMap};

const SURS_BASE_URL: &str = "https://pxweb.stat.si/SiStatData/api/v1/sl/Data";

/// 12 uradnih mestnih občin v Republiki Sloveniji (SURS šifre).
const URBAN_MUNICIPALITY_CODES: &[&str] = &[
    "011", // Celje
    "050", // Koper
    "052", // Kranj
    "054", // Krško
    "061", // Ljubljana
    "070", // Maribor
    "080", // Murska Sobota
    "084", // Nova Gorica
    "085", // Novo mesto
    "096", // Ptuj
    "112", // Slovenj Gradec
    "133", // Velenje
];

/// Zanesljiva preslikava slovenskih šumnikov za URL sluge.
pub fn slugify(name: &str) -> String {
    let base = name.split('/').next().unwrap_or(name).trim();
    let mut out = String::with_capacity(base.len());
    let mut prev_dash = false;

    for ch in base.chars() {
        let mapped = match ch {
            'č' | 'Č' | 'ć' | 'Ć' => Some('c'),
            'š' | 'Š' => Some('s'),
            'ž' | 'Ž' => Some('z'),
            'đ' | 'Đ' => Some('d'),
            c if c.is_ascii_alphanumeric() => Some(c.to_ascii_lowercase()),
            _ => None,
        };
        if let Some(c) = mapped {
            out.push(c);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }

    out.trim_matches('-').to_string()
}

/// Vrne slovensko ime občine (odstrani dvojezični dodatek za '/', npr. 'Koper/Capodistria' -> 'Koper').
fn clean_municipality_name(raw: &str) -> String {
    raw.split('/').next().unwrap_or(raw).trim().to_string()
}

#[derive(Debug, Deserialize)]
struct JsonStatDataset {
    id: Vec<String>,
    size: Vec<usize>,
    dimension: HashMap<String, JsonStatDimension>,
    value: Vec<Option<f64>>,
}

#[derive(Debug, Deserialize)]
struct JsonStatDimension {
    category: JsonStatCategory,
}

#[derive(Debug, Deserialize)]
struct JsonStatCategory {
    index: HashMap<String, usize>,
    label: HashMap<String, String>,
}

/// Splošna poizvedba na SURS SiStat PX-Web API v obliki `json-stat2`.
async fn query_json_stat(
    client: &Client,
    table_id: &str,
    query_items: serde_json::Value,
) -> Result<JsonStatDataset> {
    let url = format!("{SURS_BASE_URL}/{table_id}");
    let body = json!({
        "query": query_items,
        "response": { "format": "json-stat2" }
    });

    let resp = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .with_context(|| format!("HTTP POST na SURS tabelo {table_id} ni uspel"))?;

    let status = resp.status();
    if !status.is_success() {
        let text = resp.text().await.unwrap_or_default();
        return Err(anyhow!(
            "SURS tabela {table_id} je vrnila HTTP {status}: {}",
            text.chars().take(300).collect::<String>()
        ));
    }

    resp.json::<JsonStatDataset>()
        .await
        .with_context(|| format!("Napaka pri parsiranju json-stat2 za {table_id}"))
}

/// Izračuna raven indeks v linearnem `value` polju `json-stat2` po imenih dimenzij.
fn flat_index(ds: &JsonStatDataset, coords: &[(&str, &str)]) -> Option<usize> {
    let mut map: HashMap<&str, &str> = HashMap::with_capacity(coords.len());
    for &(k, v) in coords {
        map.insert(k, v);
    }

    let mut idx = 0usize;
    for (dim_pos, dim_id) in ds.id.iter().enumerate() {
        let dim = ds.dimension.get(dim_id)?;
        let val_code = map.get(dim_id.as_str())?;
        let pos = *dim.category.index.get(*val_code)?;
        idx = idx * ds.size[dim_pos] + pos;
    }
    Some(idx)
}

fn value_at(ds: &JsonStatDataset, coords: &[(&str, &str)]) -> Option<f64> {
    let idx = flat_index(ds, coords)?;
    ds.value.get(idx).copied().flatten()
}

#[derive(Default)]
struct YearMetrics {
    population: Option<i32>,
    foreign_citizens_count: Option<f64>,
    avg_age: Option<f64>,
    edu_total: Option<f64>,
    edu_higher: Option<f64>,
    net_monthly_wage: Option<f64>,
}

/// Izvede poln SURS SiStat uvoz za vseh 212 slovenskih občin (leta 2023–2025).
pub async fn run_surs_etl(pool: &PgPool) -> Result<()> {
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(45))
        .user_agent("si-municipalities-etl/0.1 (+https://obcine.glab.si)")
        .build()?;

    let years = [2023, 2024, 2025];
    let half_years: Vec<String> = years.iter().map(|y| format!("{y}H2")).collect();
    let year_strs: Vec<String> = years.iter().map(|y| y.to_string()).collect();

    println!("[ETL][SURS] 1/5 Prenašam seznam občin in površine (05C4010S.px)...");
    let area_ds = query_json_stat(
        &client,
        "05C4010S.px",
        json!([
            { "code": "OBČINE", "selection": { "filter": "all", "values": ["*"] } },
            { "code": "MERITVE", "selection": { "filter": "item", "values": ["2"] } },
            { "code": "POLLETJE", "selection": { "filter": "item", "values": ["2026H1"] } }
        ]),
    )
    .await?;

    let mun_dim = area_ds
        .dimension
        .get("OBČINE")
        .context("Dimenzija OBČINE manjka v 05C4010S.px")?;

    // Zberi vse občine razen agregata '0' (SLOVENIJA)
    let mut municipalities: BTreeMap<String, (String, Option<f64>)> = BTreeMap::new();
    for (code, raw_label) in &mun_dim.category.label {
        if code == "0" {
            continue;
        }
        let name = clean_municipality_name(raw_label);
        let area = value_at(
            &area_ds,
            &[
                ("OBČINE", code.as_str()),
                ("MERITVE", "2"),
                ("POLLETJE", "2026H1"),
            ],
        );
        municipalities.insert(code.clone(), (name, area));
    }
    println!("[ETL][SURS] Najdenih občin: {}", municipalities.len());

    println!("[ETL][SURS] 2/5 Prenašam prebivalstvo in tuje državljane (05E1022S.px)...");
    let pop_ds = query_json_stat(
        &client,
        "05E1022S.px",
        json!([
            { "code": "OBČINE", "selection": { "filter": "all", "values": ["*"] } },
            { "code": "MERITVE", "selection": { "filter": "item", "values": ["1", "3"] } },
            { "code": "SPOL", "selection": { "filter": "item", "values": ["0"] } },
            { "code": "POLLETJE", "selection": { "filter": "item", "values": half_years } }
        ]),
    )
    .await?;

    println!("[ETL][SURS] 3/5 Prenašam povprečno starost (05C4008S.px)...");
    let age_ds = query_json_stat(
        &client,
        "05C4008S.px",
        json!([
            { "code": "OBČINE", "selection": { "filter": "all", "values": ["*"] } },
            { "code": "KAZALNIK", "selection": { "filter": "item", "values": ["1"] } },
            { "code": "SPOL", "selection": { "filter": "item", "values": ["0"] } },
            { "code": "POLLETJE", "selection": { "filter": "item", "values": half_years } }
        ]),
    )
    .await?;

    println!("[ETL][SURS] 4/5 Prenašam izobrazbo 15+ (05G2014S.px)...");
    let edu_ds = query_json_stat(
        &client,
        "05G2014S.px",
        json!([
            { "code": "OBČINE", "selection": { "filter": "all", "values": ["*"] } },
            { "code": "IZOBRAZBA", "selection": { "filter": "item", "values": ["0", "23"] } },
            { "code": "SPOL", "selection": { "filter": "item", "values": ["0"] } },
            { "code": "LETO", "selection": { "filter": "item", "values": year_strs } }
        ]),
    )
    .await?;

    println!("[ETL][SURS] 5/5 Prenašam povprečne mesečne neto plače (0701024S.px)...");
    let wage_ds = query_json_stat(
        &client,
        "0701024S.px",
        json!([
            { "code": "OBČINE", "selection": { "filter": "all", "values": ["*"] } },
            { "code": "KAZALNIK", "selection": { "filter": "item", "values": ["PLA-MESEC-NETO"] } },
            { "code": "LETO", "selection": { "filter": "item", "values": year_strs } }
        ]),
    )
    .await?;

    let mut metrics: HashMap<(String, i32), YearMetrics> = HashMap::new();
    for code in municipalities.keys() {
        for &year in &years {
            let hy = format!("{year}H2");
            let ys = year.to_string();
            let entry = metrics.entry((code.clone(), year)).or_default();

            entry.population = value_at(
                &pop_ds,
                &[
                    ("OBČINE", code),
                    ("MERITVE", "1"),
                    ("SPOL", "0"),
                    ("POLLETJE", &hy),
                ],
            )
            .map(|v| v.round() as i32);

            entry.foreign_citizens_count = value_at(
                &pop_ds,
                &[
                    ("OBČINE", code),
                    ("MERITVE", "3"),
                    ("SPOL", "0"),
                    ("POLLETJE", &hy),
                ],
            );

            entry.avg_age = value_at(
                &age_ds,
                &[
                    ("OBČINE", code),
                    ("KAZALNIK", "1"),
                    ("SPOL", "0"),
                    ("POLLETJE", &hy),
                ],
            );

            entry.edu_total = value_at(
                &edu_ds,
                &[
                    ("OBČINE", code),
                    ("IZOBRAZBA", "0"),
                    ("SPOL", "0"),
                    ("LETO", &ys),
                ],
            );

            entry.edu_higher = value_at(
                &edu_ds,
                &[
                    ("OBČINE", code),
                    ("IZOBRAZBA", "23"),
                    ("SPOL", "0"),
                    ("LETO", &ys),
                ],
            );

            entry.net_monthly_wage = value_at(
                &wage_ds,
                &[
                    ("OBČINE", code),
                    ("KAZALNIK", "PLA-MESEC-NETO"),
                    ("LETO", &ys),
                ],
            );
        }
    }

    println!("[ETL][SURS] Zapisujem v PostgreSQL...");
    let mut tx = pool.begin().await?;
    let mut mun_count = 0usize;
    let mut demo_count = 0usize;

    for (code, (name, area_km2)) in &municipalities {
        let slug = slugify(name);
        let is_urban = URBAN_MUNICIPALITY_CODES.contains(&code.as_str());

        // Privzete koordinate = geometrično središče Slovenije (obstoječe koordinate v bazi ostanejo nespremenjene!)
        let municipality_id: i32 = sqlx::query_scalar(
            r#"
            INSERT INTO municipalities (code, slug, name, region, is_urban, area_km2, latitude, longitude, updated_at)
            VALUES ($1, $2, $3, 'Slovenija', $4, $5, 46.1512, 14.9955, NOW())
            ON CONFLICT (code) DO UPDATE SET
                name = EXCLUDED.name,
                is_urban = EXCLUDED.is_urban,
                area_km2 = COALESCE(EXCLUDED.area_km2, municipalities.area_km2),
                updated_at = NOW()
            RETURNING id
            "#,
        )
        .bind(code)
        .bind(&slug)
        .bind(name)
        .bind(is_urban)
        .bind(*area_km2)
        .fetch_one(&mut *tx)
        .await
        .with_context(|| format!("Napaka pri upsertu občine {code} ({name})"))?;

        mun_count += 1;

        for &year in &years {
            let Some(m) = metrics.get(&(code.clone(), year)) else {
                continue;
            };
            let Some(population) = m.population else {
                continue;
            };
            let Some(avg_age) = m.avg_age else {
                continue;
            };

            let foreign_citizens_pct = match m.foreign_citizens_count {
                Some(fc) if population > 0 => ((fc / population as f64) * 1000.0).round() / 10.0,
                _ => 0.0,
            };

            let higher_education_pct = match (m.edu_higher, m.edu_total) {
                (Some(h), Some(t)) if t > 0.0 => ((h / t) * 1000.0).round() / 10.0,
                _ => 0.0,
            };

            // Letna povprečna neto plača = 12 * povprečna mesečna neto plača (SURS 0701024S)
            let net_income_per_capita = m
                .net_monthly_wage
                .map(|w| (w * 12.0).round())
                .unwrap_or(0.0);

            sqlx::query(
                r#"
                INSERT INTO demographics (
                    municipality_id, year, population, avg_age,
                    net_income_per_capita, higher_education_pct,
                    foreign_citizens_pct, unemployment_rate, source, updated_at
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, NULL, 'SURS SiStat', NOW())
                ON CONFLICT (municipality_id, year) DO UPDATE SET
                    population = EXCLUDED.population,
                    avg_age = EXCLUDED.avg_age,
                    net_income_per_capita = EXCLUDED.net_income_per_capita,
                    higher_education_pct = EXCLUDED.higher_education_pct,
                    foreign_citizens_pct = EXCLUDED.foreign_citizens_pct,
                    source = EXCLUDED.source,
                    updated_at = NOW()
                "#,
            )
            .bind(municipality_id)
            .bind(year)
            .bind(population)
            .bind((avg_age * 10.0).round() / 10.0)
            .bind(net_income_per_capita)
            .bind(higher_education_pct)
            .bind(foreign_citizens_pct)
            .execute(&mut *tx)
            .await?;

            demo_count += 1;
        }
    }

    tx.commit().await?;
    println!(
        "[ETL][SURS] Končano! Posodobljenih občin: {mun_count}, demografskih zapisov: {demo_count}."
    );
    Ok(())
}
