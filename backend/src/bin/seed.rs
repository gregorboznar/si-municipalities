use chrono::NaiveDate;
use serde_json::json;
use si_municipalities_backend::db;

struct SeedMunicipality {
    code: &'static str,
    slug: &'static str,
    name: &'static str,
    region: &'static str,
    is_urban: bool,
    area_km2: f64,
    lat: f64,
    lon: f64,
    radius_lat: f64,
    radius_lon: f64,
    demographics: Vec<(i32, i32, f64, f64, f64, f64, f64)>,
    payments: Vec<(i32, f64, i32, serde_json::Value)>,
    procurements: Vec<SeedProcurement>,
}

struct SeedProcurement {
    external_id: &'static str,
    title: &'static str,
    category: &'static str,
    procedure_type: &'static str,
    estimated_value: f64,
    final_value: Option<f64>,
    bids_count: Option<i32>,
    contractor_name: Option<&'static str>,
    published_date: &'static str,
    awarded_date: Option<&'static str>,
    status: &'static str,
}

fn approx_polygon_geojson(name: &str, lat: f64, lon: f64, dlat: f64, dlon: f64) -> serde_json::Value {
    // Poenostavljen testni poligon za MVP zemljevid (kasneje nadomesti z GURS / eProstor podatki)
    let coords = vec![
        vec![lon - dlon, lat - dlat * 0.6],
        vec![lon - dlon * 0.5, lat - dlat],
        vec![lon + dlon * 0.4, lat - dlat * 0.9],
        vec![lon + dlon, lat - dlat * 0.3],
        vec![lon + dlon * 0.85, lat + dlat * 0.6],
        vec![lon + dlon * 0.2, lat + dlat],
        vec![lon - dlon * 0.65, lat + dlat * 0.8],
        vec![lon - dlon, lat - dlat * 0.6],
    ];
    json!({
        "type": "Feature",
        "properties": {
            "name": name,
            "note": "Poenostavljen MVP obris (nadomesti z GURS/eProstor)"
        },
        "geometry": {
            "type": "Polygon",
            "coordinates": [coords]
        }
    })
}

fn build_seed_data() -> Vec<SeedMunicipality> {
    vec![
        SeedMunicipality {
            code: "061",
            slug: "ljubljana",
            name: "Ljubljana",
            region: "Osrednjeslovenska",
            is_urban: true,
            area_km2: 275.0,
            lat: 46.0569,
            lon: 14.5058,
            radius_lat: 0.065,
            radius_lon: 0.105,
            demographics: vec![
                (2022, 294464, 42.9, 17240.0, 41.2, 14.3, 4.1),
                (2023, 296228, 43.1, 18110.0, 41.8, 15.1, 3.8),
                (2024, 298842, 43.2, 18980.0, 42.4, 15.7, 3.5),
            ],
            payments: vec![
                (2021, 368_420_000.0, 48_120, json!([
                    {"name": "LPP d.o.o.", "tax_id": "12345678", "amount": 32400000.0, "count": 420, "category": "Javni prevoz"},
                    {"name": "VO-KA SNAGA d.o.o.", "tax_id": "23456789", "amount": 28100000.0, "count": 380, "category": "Komunala"},
                    {"name": "CGP d.d.", "tax_id": "34567890", "amount": 19450000.0, "count": 96, "category": "Gradbeništvo"},
                    {"name": "Energetika Ljubljana d.o.o.", "tax_id": "45678901", "amount": 16200000.0, "count": 215, "category": "Energetika"},
                    {"name": "KPL d.o.o.", "tax_id": "56789012", "amount": 14800000.0, "count": 140, "category": "Vzdrževanje cest"}
                ])),
                (2022, 402_180_000.0, 51_430, json!([
                    {"name": "LPP d.o.o.", "tax_id": "12345678", "amount": 35900000.0, "count": 438, "category": "Javni prevoz"},
                    {"name": "VO-KA SNAGA d.o.o.", "tax_id": "23456789", "amount": 30400000.0, "count": 401, "category": "Komunala"},
                    {"name": "CGP d.d.", "tax_id": "34567890", "amount": 22700000.0, "count": 102, "category": "Gradbeništvo"},
                    {"name": "Energetika Ljubljana d.o.o.", "tax_id": "45678901", "amount": 19800000.0, "count": 230, "category": "Energetika"},
                    {"name": "KPL d.o.o.", "tax_id": "56789012", "amount": 16300000.0, "count": 152, "category": "Vzdrževanje cest"}
                ])),
                (2023, 449_650_000.0, 54_880, json!([
                    {"name": "LPP d.o.o.", "tax_id": "12345678", "amount": 39200000.0, "count": 452, "category": "Javni prevoz"},
                    {"name": "VO-KA SNAGA d.o.o.", "tax_id": "23456789", "amount": 33900000.0, "count": 419, "category": "Komunala"},
                    {"name": "KPL d.o.o.", "tax_id": "56789012", "amount": 24100000.0, "count": 164, "category": "Vzdrževanje cest"},
                    {"name": "Energetika Ljubljana d.o.o.", "tax_id": "45678901", "amount": 22400000.0, "count": 244, "category": "Energetika"},
                    {"name": "Makro 5 gradnje d.o.o.", "tax_id": "67890123", "amount": 18750000.0, "count": 78, "category": "Gradbeništvo"}
                ])),
                (2024, 478_910_000.0, 56_910, json!([
                    {"name": "LPP d.o.o.", "tax_id": "12345678", "amount": 42150000.0, "count": 465, "category": "Javni prevoz"},
                    {"name": "VO-KA SNAGA d.o.o.", "tax_id": "23456789", "amount": 36200000.0, "count": 432, "category": "Komunala"},
                    {"name": "KPL d.o.o.", "tax_id": "56789012", "amount": 26400000.0, "count": 171, "category": "Vzdrževanje cest"},
                    {"name": "Energetika Ljubljana d.o.o.", "tax_id": "45678901", "amount": 23800000.0, "count": 251, "category": "Energetika"},
                    {"name": "Makro 5 gradnje d.o.o.", "tax_id": "67890123", "amount": 21100000.0, "count": 84, "category": "Gradbeništvo"}
                ])),
            ],
            procurements: vec![
                SeedProcurement {
                    external_id: "JN001420/2024",
                    title: "Rekonstrukcija vodovodnega in kanalizacijskega omrežja – odsek Linhartova cesta",
                    category: "Gradnje",
                    procedure_type: "Odprti postopek",
                    estimated_value: 8_400_000.0,
                    final_value: Some(8_120_500.0),
                    bids_count: Some(3),
                    contractor_name: Some("KPL d.o.o. in partnerji"),
                    published_date: "2024-02-14",
                    awarded_date: Some("2024-04-28"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN003105/2024",
                    title: "Dobava električnih nizkopodnih mestnih avtobusov",
                    category: "Blago",
                    procedure_type: "Odprti postopek",
                    estimated_value: 11_200_000.0,
                    final_value: Some(11_050_000.0),
                    bids_count: Some(1),
                    contractor_name: Some("Solaris Bus & Coach (zastopnik)"),
                    published_date: "2024-04-03",
                    awarded_date: Some("2024-06-19"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN004882/2024",
                    title: "Energetska sanacija treh osnovnih šol v Mestni občini Ljubljana",
                    category: "Gradnje",
                    procedure_type: "Odprti postopek",
                    estimated_value: 4_650_000.0,
                    final_value: Some(4_390_000.0),
                    bids_count: Some(4),
                    contractor_name: Some("Makro 5 gradnje d.o.o."),
                    published_date: "2024-06-11",
                    awarded_date: Some("2024-08-22"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN005910/2024",
                    title: "Vzdrževanje informacijskega sistema za upravljanje prometa",
                    category: "Storitve",
                    procedure_type: "Postopek s pogajanji brez objave",
                    estimated_value: 620_000.0,
                    final_value: Some(612_000.0),
                    bids_count: Some(1),
                    contractor_name: Some("Iskra Sistemi d.o.o."),
                    published_date: "2024-08-05",
                    awarded_date: Some("2024-09-12"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN007201/2024",
                    title: "Ureditev kolesarskih povezav na jugozahodnem obrobju mesta",
                    category: "Gradnje",
                    procedure_type: "Postopek naročila male vrednosti",
                    estimated_value: 490_000.0,
                    final_value: None,
                    bids_count: None,
                    contractor_name: None,
                    published_date: "2024-11-04",
                    awarded_date: None,
                    status: "published",
                },
            ],
        },
        SeedMunicipality {
            code: "070",
            slug: "maribor",
            name: "Maribor",
            region: "Podravska",
            is_urban: true,
            area_km2: 147.5,
            lat: 46.5547,
            lon: 15.6459,
            radius_lat: 0.052,
            radius_lon: 0.075,
            demographics: vec![
                (2022, 112682, 45.4, 14890.0, 31.1, 10.6, 7.2),
                (2023, 113000, 45.5, 15540.0, 31.6, 11.2, 6.7),
                (2024, 113415, 45.6, 16180.0, 32.0, 11.8, 6.3),
            ],
            payments: vec![
                (2021, 129_400_000.0, 22_340, json!([
                    {"name": "Marprom d.o.o.", "tax_id": "11223344", "amount": 11400000.0, "count": 210, "category": "Javni prevoz"},
                    {"name": "Nigrad d.o.o.", "tax_id": "22334455", "amount": 10200000.0, "count": 195, "category": "Komunala"},
                    {"name": "Pomgrad d.d.", "tax_id": "33445566", "amount": 8900000.0, "count": 62, "category": "Gradbeništvo"},
                    {"name": "Energetika Maribor d.o.o.", "tax_id": "44556677", "amount": 6300000.0, "count": 124, "category": "Energetika"},
                    {"name": "Snaga d.o.o. Maribor", "tax_id": "55667788", "amount": 5400000.0, "count": 148, "category": "Odpadki"}
                ])),
                (2022, 141_250_000.0, 23_890, json!([
                    {"name": "Nigrad d.o.o.", "tax_id": "22334455", "amount": 12100000.0, "count": 208, "category": "Komunala"},
                    {"name": "Marprom d.o.o.", "tax_id": "11223344", "amount": 11900000.0, "count": 218, "category": "Javni prevoz"},
                    {"name": "Pomgrad d.d.", "tax_id": "33445566", "amount": 9600000.0, "count": 68, "category": "Gradbeništvo"},
                    {"name": "Energetika Maribor d.o.o.", "tax_id": "44556677", "amount": 7100000.0, "count": 130, "category": "Energetika"},
                    {"name": "Snaga d.o.o. Maribor", "tax_id": "55667788", "amount": 5800000.0, "count": 152, "category": "Odpadki"}
                ])),
                (2023, 156_700_000.0, 25_120, json!([
                    {"name": "Nigrad d.o.o.", "tax_id": "22334455", "amount": 13400000.0, "count": 225, "category": "Komunala"},
                    {"name": "Marprom d.o.o.", "tax_id": "11223344", "amount": 13100000.0, "count": 229, "category": "Javni prevoz"},
                    {"name": "Pomgrad d.d.", "tax_id": "33445566", "amount": 10800000.0, "count": 74, "category": "Gradbeništvo"},
                    {"name": "Energetika Maribor d.o.o.", "tax_id": "44556677", "amount": 7900000.0, "count": 136, "category": "Energetika"},
                    {"name": "Snaga d.o.o. Maribor", "tax_id": "55667788", "amount": 6100000.0, "count": 159, "category": "Odpadki"}
                ])),
                (2024, 168_320_000.0, 26_400, json!([
                    {"name": "Nigrad d.o.o.", "tax_id": "22334455", "amount": 14500000.0, "count": 236, "category": "Komunala"},
                    {"name": "Marprom d.o.o.", "tax_id": "11223344", "amount": 13850000.0, "count": 240, "category": "Javni prevoz"},
                    {"name": "Pomgrad d.d.", "tax_id": "33445566", "amount": 11400000.0, "count": 79, "category": "Gradbeništvo"},
                    {"name": "Energetika Maribor d.o.o.", "tax_id": "44556677", "amount": 8300000.0, "count": 142, "category": "Energetika"},
                    {"name": "Snaga d.o.o. Maribor", "tax_id": "55667788", "amount": 6450000.0, "count": 164, "category": "Odpadki"}
                ])),
            ],
            procurements: vec![
                SeedProcurement {
                    external_id: "JN001890/2024",
                    title: "Obnova mestne knjižnice – zaključna gradbeno-obrtniška dela",
                    category: "Gradnje",
                    procedure_type: "Odprti postopek",
                    estimated_value: 5_200_000.0,
                    final_value: Some(4_980_000.0),
                    bids_count: Some(2),
                    contractor_name: Some("Pomgrad d.d."),
                    published_date: "2024-01-29",
                    awarded_date: Some("2024-04-08"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN002944/2024",
                    title: "Zimsko in letno vzdrževanje lokalnih cest – sklop Center",
                    category: "Storitve",
                    procedure_type: "Odprti postopek",
                    estimated_value: 2_300_000.0,
                    final_value: Some(2_285_000.0),
                    bids_count: Some(1),
                    contractor_name: Some("Nigrad d.o.o."),
                    published_date: "2024-03-18",
                    awarded_date: Some("2024-05-05"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN004120/2024",
                    title: "Dobava opreme za prenovljeni športni park Tabor",
                    category: "Blago",
                    procedure_type: "Postopek naročila male vrednosti",
                    estimated_value: 340_000.0,
                    final_value: Some(318_500.0),
                    bids_count: Some(5),
                    contractor_name: Some("Športna oprema d.o.o."),
                    published_date: "2024-05-22",
                    awarded_date: Some("2024-07-03"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN006055/2024",
                    title: "Prenova javne razsvetljave v LED tehnologiji – faza 2",
                    category: "Gradnje",
                    procedure_type: "Odprti postopek",
                    estimated_value: 1_850_000.0,
                    final_value: Some(1_790_000.0),
                    bids_count: Some(1),
                    contractor_name: Some("Javna razsvetljava d.d."),
                    published_date: "2024-08-19",
                    awarded_date: Some("2024-10-14"),
                    status: "awarded",
                },
            ],
        },
        SeedMunicipality {
            code: "050",
            slug: "koper",
            name: "Koper",
            region: "Obalno-kraška",
            is_urban: true,
            area_km2: 303.2,
            lat: 45.5481,
            lon: 13.7302,
            radius_lat: 0.055,
            radius_lon: 0.088,
            demographics: vec![
                (2022, 53571, 44.3, 16320.0, 33.8, 13.9, 4.9),
                (2023, 53875, 44.4, 17050.0, 34.2, 14.6, 4.6),
                (2024, 54210, 44.5, 17690.0, 34.7, 15.2, 4.3),
            ],
            payments: vec![
                (2021, 78_200_000.0, 14_920, json!([
                    {"name": "Marjetica Koper d.o.o.", "tax_id": "31122334", "amount": 9200000.0, "count": 215, "category": "Komunala"},
                    {"name": "Rižanski vodovod Koper d.o.o.", "tax_id": "32233445", "amount": 5800000.0, "count": 102, "category": "Vodooskrba"},
                    {"name": "Grafist d.o.o.", "tax_id": "33344556", "amount": 7400000.0, "count": 58, "category": "Gradbeništvo"},
                    {"name": "CPK d.d.", "tax_id": "34455667", "amount": 6100000.0, "count": 88, "category": "Vzdrževanje cest"}
                ])),
                (2022, 85_900_000.0, 15_680, json!([
                    {"name": "Marjetica Koper d.o.o.", "tax_id": "31122334", "amount": 10100000.0, "count": 228, "category": "Komunala"},
                    {"name": "Grafist d.o.o.", "tax_id": "33344556", "amount": 8300000.0, "count": 64, "category": "Gradbeništvo"},
                    {"name": "CPK d.d.", "tax_id": "34455667", "amount": 6900000.0, "count": 92, "category": "Vzdrževanje cest"},
                    {"name": "Rižanski vodovod Koper d.o.o.", "tax_id": "32233445", "amount": 6200000.0, "count": 110, "category": "Vodooskrba"}
                ])),
                (2023, 94_400_000.0, 16_410, json!([
                    {"name": "Marjetica Koper d.o.o.", "tax_id": "31122334", "amount": 11200000.0, "count": 241, "category": "Komunala"},
                    {"name": "Grafist d.o.o.", "tax_id": "33344556", "amount": 9500000.0, "count": 72, "category": "Gradbeništvo"},
                    {"name": "CPK d.d.", "tax_id": "34455667", "amount": 7400000.0, "count": 99, "category": "Vzdrževanje cest"},
                    {"name": "Rižanski vodovod Koper d.o.o.", "tax_id": "32233445", "amount": 6800000.0, "count": 115, "category": "Vodooskrba"}
                ])),
                (2024, 102_150_000.0, 17_230, json!([
                    {"name": "Marjetica Koper d.o.o.", "tax_id": "31122334", "amount": 12100000.0, "count": 254, "category": "Komunala"},
                    {"name": "Grafist d.o.o.", "tax_id": "33344556", "amount": 10200000.0, "count": 76, "category": "Gradbeništvo"},
                    {"name": "CPK d.d.", "tax_id": "34455667", "amount": 8100000.0, "count": 104, "category": "Vzdrževanje cest"},
                    {"name": "Rižanski vodovod Koper d.o.o.", "tax_id": "32233445", "amount": 7200000.0, "count": 118, "category": "Vodooskrba"}
                ])),
            ],
            procurements: vec![
                SeedProcurement {
                    external_id: "JN001502/2024",
                    title: "Ureditev obmorskega parka Žusterna – 3. faza",
                    category: "Gradnje",
                    procedure_type: "Odprti postopek",
                    estimated_value: 3_100_000.0,
                    final_value: Some(2_940_000.0),
                    bids_count: Some(3),
                    contractor_name: Some("Grafist d.o.o."),
                    published_date: "2024-02-08",
                    awarded_date: Some("2024-04-16"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN003488/2024",
                    title: "Storitve čiščenja in urejanja javnih plaž",
                    category: "Storitve",
                    procedure_type: "Postopek naročila male vrednosti",
                    estimated_value: 420_000.0,
                    final_value: Some(415_000.0),
                    bids_count: Some(1),
                    contractor_name: Some("Marjetica Koper d.o.o."),
                    published_date: "2024-04-20",
                    awarded_date: Some("2024-05-28"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN005310/2024",
                    title: "Izgradnja komunalne infrastrukture v naselju Bertoki",
                    category: "Gradnje",
                    procedure_type: "Odprti postopek",
                    estimated_value: 2_650_000.0,
                    final_value: Some(2_510_000.0),
                    bids_count: Some(2),
                    contractor_name: Some("CPK d.d."),
                    published_date: "2024-07-02",
                    awarded_date: Some("2024-09-10"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN007118/2024",
                    title: "Nakup električnih koles za sistem souporabe",
                    category: "Blago",
                    procedure_type: "Postopek naročila male vrednosti",
                    estimated_value: 280_000.0,
                    final_value: None,
                    bids_count: None,
                    contractor_name: None,
                    published_date: "2024-10-29",
                    awarded_date: None,
                    status: "published",
                },
            ],
        },
        SeedMunicipality {
            code: "052",
            slug: "kranj",
            name: "Kranj",
            region: "Gorenjska",
            is_urban: true,
            area_km2: 148.0,
            lat: 46.2389,
            lon: 14.3556,
            radius_lat: 0.048,
            radius_lon: 0.072,
            demographics: vec![
                (2022, 57185, 43.2, 16580.0, 32.6, 13.1, 4.3),
                (2023, 57420, 43.3, 17320.0, 33.1, 13.8, 4.0),
                (2024, 57890, 43.5, 18040.0, 33.6, 14.4, 3.7),
            ],
            payments: vec![
                (2021, 67_800_000.0, 13_410, json!([
                    {"name": "Komunala Kranj d.o.o.", "tax_id": "41122334", "amount": 8600000.0, "count": 190, "category": "Komunala"},
                    {"name": "Gorenjska gradbena družba d.d.", "tax_id": "42233445", "amount": 7900000.0, "count": 71, "category": "Gradbeništvo"},
                    {"name": "Arriva d.o.o.", "tax_id": "43344556", "amount": 4200000.0, "count": 64, "category": "Javni prevoz"},
                    {"name": "Domplan d.d.", "tax_id": "44455667", "amount": 3600000.0, "count": 112, "category": "Energetika"}
                ])),
                (2022, 74_300_000.0, 14_150, json!([
                    {"name": "Komunala Kranj d.o.o.", "tax_id": "41122334", "amount": 9400000.0, "count": 204, "category": "Komunala"},
                    {"name": "Gorenjska gradbena družba d.d.", "tax_id": "42233445", "amount": 8800000.0, "count": 78, "category": "Gradbeništvo"},
                    {"name": "Arriva d.o.o.", "tax_id": "43344556", "amount": 4600000.0, "count": 68, "category": "Javni prevoz"},
                    {"name": "Domplan d.d.", "tax_id": "44455667", "amount": 3950000.0, "count": 119, "category": "Energetika"}
                ])),
                (2023, 81_900_000.0, 14_820, json!([
                    {"name": "Gorenjska gradbena družba d.d.", "tax_id": "42233445", "amount": 10300000.0, "count": 86, "category": "Gradbeništvo"},
                    {"name": "Komunala Kranj d.o.o.", "tax_id": "41122334", "amount": 10100000.0, "count": 212, "category": "Komunala"},
                    {"name": "Arriva d.o.o.", "tax_id": "43344556", "amount": 4950000.0, "count": 71, "category": "Javni prevoz"},
                    {"name": "Domplan d.d.", "tax_id": "44455667", "amount": 4300000.0, "count": 124, "category": "Energetika"}
                ])),
                (2024, 88_450_000.0, 15_390, json!([
                    {"name": "Gorenjska gradbena družba d.d.", "tax_id": "42233445", "amount": 11200000.0, "count": 91, "category": "Gradbeništvo"},
                    {"name": "Komunala Kranj d.o.o.", "tax_id": "41122334", "amount": 10850000.0, "count": 220, "category": "Komunala"},
                    {"name": "Arriva d.o.o.", "tax_id": "43344556", "amount": 5300000.0, "count": 73, "category": "Javni prevoz"},
                    {"name": "Domplan d.d.", "tax_id": "44455667", "amount": 4650000.0, "count": 129, "category": "Energetika"}
                ])),
            ],
            procurements: vec![
                SeedProcurement {
                    external_id: "JN001611/2024",
                    title: "Izgradnja vrtca Bitnje – gradbeno-obrtniška in instalacijska dela",
                    category: "Gradnje",
                    procedure_type: "Odprti postopek",
                    estimated_value: 3_800_000.0,
                    final_value: Some(3_620_000.0),
                    bids_count: Some(4),
                    contractor_name: Some("Gorenjska gradbena družba d.d."),
                    published_date: "2024-02-22",
                    awarded_date: Some("2024-05-03"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN003770/2024",
                    title: "Nadgradnja senzorjev pametnega mesta in upravljanja prometa",
                    category: "Storitve",
                    procedure_type: "Postopek naročila male vrednosti",
                    estimated_value: 310_000.0,
                    final_value: Some(304_000.0),
                    bids_count: Some(1),
                    contractor_name: Some("KranjTech d.o.o."),
                    published_date: "2024-05-14",
                    awarded_date: Some("2024-06-21"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN005804/2024",
                    title: "Rekonstrukcija lokalne ceste Kranj–Britof",
                    category: "Gradnje",
                    procedure_type: "Odprti postopek",
                    estimated_value: 1_950_000.0,
                    final_value: Some(1_840_000.0),
                    bids_count: Some(3),
                    contractor_name: Some("GGD d.d."),
                    published_date: "2024-07-29",
                    awarded_date: Some("2024-10-02"),
                    status: "awarded",
                },
            ],
        },
        SeedMunicipality {
            code: "122",
            slug: "skofja-loka",
            name: "Škofja Loka",
            region: "Gorenjska",
            is_urban: false,
            area_km2: 146.0,
            lat: 46.1655,
            lon: 14.3063,
            radius_lat: 0.045,
            radius_lon: 0.068,
            demographics: vec![
                (2022, 23682, 43.0, 16920.0, 34.1, 8.9, 3.1),
                (2023, 23815, 43.1, 17680.0, 34.5, 9.3, 2.9),
                (2024, 24010, 43.2, 18390.0, 34.9, 9.7, 2.7),
            ],
            payments: vec![
                (2021, 24_100_000.0, 5_620, json!([
                    {"name": "Loška komunala d.d.", "tax_id": "51122334", "amount": 3200000.0, "count": 118, "category": "Komunala"},
                    {"name": "Gorenjska gradbena družba d.d.", "tax_id": "42233445", "amount": 2850000.0, "count": 32, "category": "Gradbeništvo"},
                    {"name": "KGP d.o.o.", "tax_id": "52233445", "amount": 1950000.0, "count": 28, "category": "Ceste"},
                    {"name": "LTH Elektro d.o.o.", "tax_id": "53344556", "amount": 920000.0, "count": 41, "category": "Energetika"}
                ])),
                (2022, 26_400_000.0, 5_890, json!([
                    {"name": "Loška komunala d.d.", "tax_id": "51122334", "amount": 3550000.0, "count": 124, "category": "Komunala"},
                    {"name": "Gorenjska gradbena družba d.d.", "tax_id": "42233445", "amount": 3100000.0, "count": 35, "category": "Gradbeništvo"},
                    {"name": "KGP d.o.o.", "tax_id": "52233445", "amount": 2120000.0, "count": 30, "category": "Ceste"},
                    {"name": "LTH Elektro d.o.o.", "tax_id": "53344556", "amount": 980000.0, "count": 44, "category": "Energetika"}
                ])),
                (2023, 29_200_000.0, 6_210, json!([
                    {"name": "Loška komunala d.d.", "tax_id": "51122334", "amount": 3900000.0, "count": 131, "category": "Komunala"},
                    {"name": "Gorenjska gradbena družba d.d.", "tax_id": "42233445", "amount": 3480000.0, "count": 39, "category": "Gradbeništvo"},
                    {"name": "KGP d.o.o.", "tax_id": "52233445", "amount": 2340000.0, "count": 33, "category": "Ceste"},
                    {"name": "LTH Elektro d.o.o.", "tax_id": "53344556", "amount": 1050000.0, "count": 47, "category": "Energetika"}
                ])),
                (2024, 31_850_000.0, 6_490, json!([
                    {"name": "Loška komunala d.d.", "tax_id": "51122334", "amount": 4250000.0, "count": 138, "category": "Komunala"},
                    {"name": "Gorenjska gradbena družba d.d.", "tax_id": "42233445", "amount": 3790000.0, "count": 42, "category": "Gradbeništvo"},
                    {"name": "KGP d.o.o.", "tax_id": "52233445", "amount": 2580000.0, "count": 35, "category": "Ceste"},
                    {"name": "LTH Elektro d.o.o.", "tax_id": "53344556", "amount": 1140000.0, "count": 49, "category": "Energetika"}
                ])),
            ],
            procurements: vec![
                SeedProcurement {
                    external_id: "JN001920/2024",
                    title: "Poplavna sanacija cestnega mostu in brežine Poljanske Sore",
                    category: "Gradnje",
                    procedure_type: "Odprti postopek",
                    estimated_value: 2_100_000.0,
                    final_value: Some(1_980_000.0),
                    bids_count: Some(3),
                    contractor_name: Some("Gorenjska gradbena družba d.d."),
                    published_date: "2024-03-04",
                    awarded_date: Some("2024-04-29"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN004011/2024",
                    title: "Obnova strehe in fasade kulturnega doma v Škofji Loki",
                    category: "Gradnje",
                    procedure_type: "Postopek naročila male vrednosti",
                    estimated_value: 540_000.0,
                    final_value: Some(532_000.0),
                    bids_count: Some(1),
                    contractor_name: Some("Krovstvo & Gradnje Loka d.o.o."),
                    published_date: "2024-05-27",
                    awarded_date: Some("2024-07-08"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN006302/2024",
                    title: "Dobava opreme za prostovoljna gasilska društva",
                    category: "Blago",
                    procedure_type: "Postopek naročila male vrednosti",
                    estimated_value: 260_000.0,
                    final_value: Some(244_500.0),
                    bids_count: Some(2),
                    contractor_name: Some("GasTech d.o.o."),
                    published_date: "2024-08-30",
                    awarded_date: Some("2024-10-11"),
                    status: "awarded",
                },
                SeedProcurement {
                    external_id: "JN007410/2024",
                    title: "Ureditev pešpoti in kolesarske steze ob Sori",
                    category: "Gradnje",
                    procedure_type: "Postopek naročila male vrednosti",
                    estimated_value: 380_000.0,
                    final_value: None,
                    bids_count: None,
                    contractor_name: None,
                    published_date: "2024-11-12",
                    awarded_date: None,
                    status: "published",
                },
            ],
        },
    ]
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/si_municipalities".into());

    println!("Povezovanje z bazo: {database_url}");
    let pool = db::create_pool(&database_url).await?;
    db::run_migrations(&pool).await?;

    let data = build_seed_data();

    for m in data {
        let boundary = approx_polygon_geojson(m.name, m.lat, m.lon, m.radius_lat, m.radius_lon);

        let municipality_id: i32 = sqlx::query_scalar(
            r#"
            INSERT INTO municipalities (code, slug, name, region, is_urban, area_km2, latitude, longitude, boundary_geojson, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, NOW())
            ON CONFLICT (slug) DO UPDATE SET
                code = EXCLUDED.code,
                name = EXCLUDED.name,
                region = EXCLUDED.region,
                is_urban = EXCLUDED.is_urban,
                area_km2 = EXCLUDED.area_km2,
                latitude = EXCLUDED.latitude,
                longitude = EXCLUDED.longitude,
                boundary_geojson = EXCLUDED.boundary_geojson,
                updated_at = NOW()
            RETURNING id
            "#,
        )
        .bind(m.code)
        .bind(m.slug)
        .bind(m.name)
        .bind(m.region)
        .bind(m.is_urban)
        .bind(m.area_km2)
        .bind(m.lat)
        .bind(m.lon)
        .bind(boundary)
        .fetch_one(&pool)
        .await?;

        for (year, pop, avg_age, net_income, edu, foreign, unemp) in m.demographics {
            sqlx::query(
                r#"
                INSERT INTO demographics (
                    municipality_id, year, population, avg_age,
                    net_income_per_capita, higher_education_pct,
                    foreign_citizens_pct, unemployment_rate, source, updated_at
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'SURS (seed)', NOW())
                ON CONFLICT (municipality_id, year) DO UPDATE SET
                    population = EXCLUDED.population,
                    avg_age = EXCLUDED.avg_age,
                    net_income_per_capita = EXCLUDED.net_income_per_capita,
                    higher_education_pct = EXCLUDED.higher_education_pct,
                    foreign_citizens_pct = EXCLUDED.foreign_citizens_pct,
                    unemployment_rate = EXCLUDED.unemployment_rate,
                    source = EXCLUDED.source,
                    updated_at = NOW()
                "#,
            )
            .bind(municipality_id)
            .bind(year)
            .bind(pop)
            .bind(avg_age)
            .bind(net_income)
            .bind(edu)
            .bind(foreign)
            .bind(unemp)
            .execute(&pool)
            .await?;
        }

        for (year, total_amount, payment_count, top_recipients) in m.payments {
            sqlx::query(
                r#"
                INSERT INTO payments (
                    municipality_id, year, total_amount, payment_count,
                    top_recipients, source, updated_at
                )
                VALUES ($1, $2, $3, $4, $5, 'ERAR (seed)', NOW())
                ON CONFLICT (municipality_id, year) DO UPDATE SET
                    total_amount = EXCLUDED.total_amount,
                    payment_count = EXCLUDED.payment_count,
                    top_recipients = EXCLUDED.top_recipients,
                    source = EXCLUDED.source,
                    updated_at = NOW()
                "#,
            )
            .bind(municipality_id)
            .bind(year)
            .bind(total_amount)
            .bind(payment_count)
            .bind(top_recipients)
            .execute(&pool)
            .await?;
        }

        for p in m.procurements {
            let published_date = NaiveDate::parse_from_str(p.published_date, "%Y-%m-%d")?;
            let awarded_date = p
                .awarded_date
                .map(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d"))
                .transpose()?;
            let source_url = format!("https://www.enarocanje.si/#/pregled-objav/{}", p.external_id);

            sqlx::query(
                r#"
                INSERT INTO public_procurements (
                    municipality_id, external_id, title, category, procedure_type,
                    estimated_value, final_value, bids_count, contractor_name,
                    published_date, awarded_date, status, source_url, source, updated_at
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, 'eJN (seed)', NOW())
                ON CONFLICT (external_id) DO UPDATE SET
                    title = EXCLUDED.title,
                    category = EXCLUDED.category,
                    procedure_type = EXCLUDED.procedure_type,
                    estimated_value = EXCLUDED.estimated_value,
                    final_value = EXCLUDED.final_value,
                    bids_count = EXCLUDED.bids_count,
                    contractor_name = EXCLUDED.contractor_name,
                    published_date = EXCLUDED.published_date,
                    awarded_date = EXCLUDED.awarded_date,
                    status = EXCLUDED.status,
                    source_url = EXCLUDED.source_url,
                    source = EXCLUDED.source,
                    updated_at = NOW()
                "#,
            )
            .bind(municipality_id)
            .bind(p.external_id)
            .bind(p.title)
            .bind(p.category)
            .bind(p.procedure_type)
            .bind(p.estimated_value)
            .bind(p.final_value)
            .bind(p.bids_count)
            .bind(p.contractor_name)
            .bind(published_date)
            .bind(awarded_date)
            .bind(p.status)
            .bind(source_url)
            .execute(&pool)
            .await?;
        }

        println!("Seedano: {} ({})", m.name, m.slug);
    }

    println!("Seed uspešno zaključen (5 občin).");
    Ok(())
}
