use equiset_testdata_gen::uret;

#[test]
fn iki_uretim_bayt_bayt_ayni() {
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let fa = uret(a.path()).unwrap();
    let fb = uret(b.path()).unwrap();
    assert_eq!(fa.len(), 11);
    for (x, y) in fa.iter().zip(&fb) {
        assert_eq!(
            std::fs::read(x).unwrap(),
            std::fs::read(y).unwrap(),
            "{x:?}"
        );
    }
    assert_eq!(
        std::fs::read(a.path().join("README.md")).unwrap(),
        std::fs::read(b.path().join("README.md")).unwrap()
    );
}

#[test]
fn beklenen_basliklar_tum_dosyalari_kapsar() {
    let b = equiset_testdata_gen::beklenen_basliklar();
    assert_eq!(b.len(), 11);
    let o = b.iter().find(|(ad, _)| *ad == "ornek-kucuk.xlsx").unwrap();
    assert_eq!(
        o.1,
        ["Kimlik", "Yaş", "Cinsiyet", "Öğrenim düzeyi", "İl", "Şube"]
    );
}
