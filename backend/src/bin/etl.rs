use si_municipalities_backend::{db, etl};

/// Vhodni ukaz za ETL skripte (SURS, Erar/UJP, eJN).
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let target = args.first().map(String::as_str).unwrap_or("help");

    if target == "help" || target == "--help" || target == "-h" {
        println!("Uporaba: etl <surs|erar|ejn>");
        println!("  surs  - Prenese vseh 212 občin in demografijo (SURS SiStat API)");
        println!("  erar  - (načrtovano) Erar / UJP odprti podatki");
        println!("  ejn   - (načrtovano) Portal javnih naročil (eJN)");
        return Ok(());
    }

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/si_municipalities".into());

    let pool = db::create_pool(&database_url).await?;
    db::run_migrations(&pool).await?;

    match target {
        "surs" => {
            etl::surs::run_surs_etl(&pool).await?;
        }
        "erar" => {
            println!("[ETL][ERAR] Še ni implementirano. Načrtovan vir: Erar / UJP odprti podatki.");
        }
        "ejn" => {
            println!("[ETL][eJN] Še ni implementirano. Načrtovan vir: Portal javnih naročil (eJN).");
        }
        other => {
            eprintln!("Neznan ETL ukaz: '{other}'. Uporaba: etl <surs|erar|ejn>");
            std::process::exit(1);
        }
    }

    Ok(())
}
