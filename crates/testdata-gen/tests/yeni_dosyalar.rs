#[test]
fn yeni_dosyalar_tanimli_ve_sirasi_sonda() {
    let b = equiset_testdata_gen::beklenen_basliklar();
    assert_eq!(b.len(), 14);
    assert_eq!(b[11].0, "eksik-veri.xlsx");
    assert_eq!(b[12].0, "tabakali-600.xlsx");
    assert_eq!(b[13].0, "equiset-ornek.xlsx");
    assert_eq!(b[13].1, ["Kimlik", "Yaş", "Cinsiyet", "Öğrenim", "İl"]);
}
