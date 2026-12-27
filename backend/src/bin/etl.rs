/// Osnovni vhodni ukaz za prihodnje ETL skripte (SURS, Erar/UJP, eJN).
/// Realni zajemalniki (scraperji) bodo dodani po potrditvi MVP sheme in API-ja.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let target = args.first().map(String::as_str).unwrap_or("help");

    match target {
        "surs" => {
            println!("[ETL][SURS] Še ni implementirano. Načrtovan vir: SURS SiStat API (212 občin).");
        }
        "erar" => {
            println!("[ETL][ERAR] Še ni implementirano. Načrtovan vir: Erar / UJP odprti podatki.");
        }
        "ejn" => {
            println!("[ETL][eJN] Še ni implementirano. Načrtovan vir: Portal javnih naročil (eJN).");
        }
        _ => {
            println!("Uporaba: cargo run --bin etl -- <surs|erar|ejn>");
            println!("Opomba: Za zdaj uporabi `cargo run --bin seed` za vzorčne podatke 5 občin.");
        }
    }
}
