use std::path::Path;

fn main() {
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
