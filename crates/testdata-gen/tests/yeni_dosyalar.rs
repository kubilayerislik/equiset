#[test]
fn yeni_dosyalar_tanimli_ve_sirasi_sonda() {
    let b = equiset_testdata_gen::beklenen_basliklar();
    assert_eq!(b.len(), 17);
    assert_eq!(b[11].0, "eksik-veri.xlsx");
    assert_eq!(b[12].0, "tabakali-600.xlsx");
    assert_eq!(b[13].0, "equiset-ornek.xlsx");
    assert_eq!(b[13].1, ["Kimlik", "Yaş", "Cinsiyet", "Öğrenim", "İl"]);
    assert_eq!(b[14].0, "el-denetimi.xlsx");
    assert_eq!(
        b[14].1,
        ["Kimlik", "Yaş", "Burs", "Puan", "Dönem", "Meslek"]
    );
    assert_eq!(b[15].0, "ozel-duzeyler.xlsx");
    assert_eq!(b[15].1, ["Kimlik", "Yaş", "Durum", "Yanıt"]);
    assert_eq!(b[16].0, "equiset-sample.xlsx");
    assert_eq!(b[16].1, ["ID", "Age", "Gender", "Education", "City"]);
}
