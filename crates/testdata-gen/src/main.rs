use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => varsayilan(),
        [bayrak, yol] if bayrak == "--iptal-girdisi" => iptal_girdisi(Path::new(yol)),
        _ => {
            eprintln!("kullanım: equiset-testdata-gen [--iptal-girdisi <yol>]");
            std::process::exit(2);
        }
    }
}

fn varsayilan() {
    let kok = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let hedef = kok.join("testdata");
    match equiset_testdata_gen::uret(&hedef) {
        Ok(yollar) => {
            for y in yollar {
                println!("{}", y.display());
            }
        }
        Err(e) => {
            eprintln!("üretim başarısız: {e}");
            std::process::exit(1);
        }
    }
}

/// Uzun iptal girdisini yazar; stdout'a yalnızca `T_IPTAL` tohumunu ve bu tohumla
/// kabul edilen çekim sayısını (`IPTAL_CEKIM`) boşlukla ayrılmış ondalık metin olarak basar.
fn iptal_girdisi(yol: &Path) {
    match equiset_testdata_gen::uret_iptal_girdisi(yol) {
        Ok(()) => println!(
            "{} {}",
            equiset_testdata_gen::T_IPTAL,
            equiset_testdata_gen::IPTAL_CEKIM
        ),
        Err(e) => {
            eprintln!("üretim başarısız: {e}");
            std::process::exit(1);
        }
    }
}
