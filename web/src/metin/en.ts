// İngilizce arayüz metinleri. Kesin (proje sahibi, 27 Aralık 2026; metin tablosu
// docs/superpowers/specs/2026-12-24-v040-metin-tablosu.md). Tekil–çoğul her kalıp işlevinin
// içinde çözülür. Arayüz öğelerinin adları “…” içinde yazılır; grup adı cümle içinde
// "the {grup} group" biçimindedir.
import { sayiBicimle } from './sayi.ts';
import type { Metinler } from './tipler.ts';

const sayi = (n: number) => sayiBicimle('en', n);
const kisi = (n: number) => `${sayi(n)} ${n === 1 ? 'person' : 'people'}`;
const tirnak = (s: string) => `“${s}”`;
const AZ_KISILI = 'Small categories';
const HUCRE_SINIRI = 'exceeds Excel’s cell limit (32,767 characters). Shorten the cell and choose the file again.';
const DENGE_BULUNAMADI = 'No sufficiently balanced groups were found.';

export const en: Metinler = {
  ortak: {
    iptal: 'Cancel',
    vazgec: 'Cancel',
    geri: 'Back',
    devam: 'Continue',
    saniye: (n) => `${n} s`,
    sayi,
  },
  kabuk: {
    adimAdlari: ['File', 'Variables', 'Groups', 'Creating', 'Result'],
    adim: (n, toplam) => `Step ${n} of ${toplam}`,
    temaVeDil: 'Theme and language',
    tema: 'Theme',
    acik: 'Light',
    koyu: 'Dark',
    dil: 'Language',
  },
  hataKutusu: {
    ayrinti: 'Details',
    hataKodu: (kod) => `Error code: ${kod}`,
  },
  lisanslar: {
    baglanti: 'Licenses',
    baslik: 'Third-party licenses',
    aciklama:
      'Copyright notices and license texts of the third-party software included in Equiset. License texts are in their original language.',
    bolge: 'License texts',
    kapat: 'Close',
  },
  yeniDosyaOnayi: {
    gec: 'Switch to a new file',
  },
  dosya: {
    baslik: 'Choose your participant list',
    altBaslik: 'Excel file (xlsx, xls, xlsb, ods).',
    okunuyor: 'Reading the file…',
    okunuyorEtiketi: 'Reading the file',
    ozet: (k, bilgi) => `${kisi(k)} · ${sayi(bilgi)} ${bilgi === 1 ? 'variable' : 'variables'}`,
    sayfa: (ad) => `Sheet: ${ad}`,
    sayfaDegistir: 'Change sheet',
    degistir: 'change',
    sayfaSecimi: 'Sheet',
    baslikSatiri: (n) => `Header row: ${n}`,
    baslikSatiriDegistir: 'Change header row',
    baslikSatiriGirdisi: 'Header row',
    baskaDosya: 'Another file',
    birak: 'Drop the file here',
    birakAlt: 'or click to choose',
    yerelKalir: 'The file does not leave your computer.',
    sablonKullanilacak: (ad) => `✓ Settings from a previous study will be used (${ad}).`,
    sablonKullan: 'Use settings from a previous study',
  },
  gruplar: {
    baslik: 'Groups',
    kisiHesaplaniyor: 'Counting people…',
    kisiHesaplanamadi: 'The number of people could not be counted.',
    kisiSayisi: (kalan, eksik) =>
      eksik === null
        ? `${kisi(kalan)} can be assigned to groups.`
        : `${kisi(kalan)} can be assigned to groups. (${kisi(eksik)} with missing information will not be assigned.)`,
    kalanKisi: (n) => `${kisi(n)} will not be assigned to any group (chosen at random).`,
    herkesAlinacak: 'Everyone will be assigned to a group.',
    hazirlaniyor: 'Preparing…',
    grupAdiEtiketi: (sira) => `Name of the ${sira === 0 ? 'first' : 'second'} group`,
    grupSayisiEtiketi: (sira) => `Number of people in the ${sira === 0 ? 'first' : 'second'} group`,
    esitBol: 'Split equally',
    gelismis: 'Advanced',
    hassasiyetBasligi: 'Balance strictness (pₐ)',
    hassasiyetEtiketi: 'Balance strictness',
    hassasiyetler: {
      '0.05': { ad: '0.05', aciklama: 'Looks for an assignment as balanced as the most balanced 5% of random assignments.' },
      '0.01': { ad: '0.01', aciklama: 'Looks for an assignment as balanced as the most balanced 1% of random assignments.' },
      '0.001': {
        ad: '0.001',
        aciklama: 'Looks for an assignment as balanced as the most balanced 0.1% of random assignments.',
      },
    },
    eksikBasligi: 'People with missing information',
    eksikYontemleri: {
      mean_indicator: {
        ad: 'Include',
        aciklama:
          'Missing numbers are filled in with the mean; missing values in categorical variables form a separate “Missing” category. Everyone can be assigned to a group.',
      },
      exclude_rows: {
        ad: 'Exclude',
        aciklama: 'People with missing information are not assigned to groups; they are marked “Not assigned” in Excel.',
      },
    },
    tohumBasligi: 'Seed',
    kopyala: 'Copy',
    yeniSayi: 'New seed',
    kopyalandi: 'Copied.',
    tohumAciklamasi:
      'The same file, the same settings and the same seed always give the same groups. The seed is written to the Excel file.',
    sablonKaydet: 'Save settings as a template',
    olustur: 'Create groups',
  },
  olusturuluyor: {
    hazirlaniyor: 'Preparing the file…',
    olusturuluyor: 'Creating balanced groups…',
    ayrintilar: 'Details',
    denemeler: (n, enIyi) => `${sayi(n)} ${n === 1 ? 'attempt' : 'attempts'} made · best value ${enIyi}`,
  },
  // Görev 7b. Değerler çekirdeğin `Metinler::deger` İngilizce metinleriyle aynıdır (K7: yayımla donar).
  deger: {
    diger: 'Other',
    eksik: 'Missing',
    dogru: 'TRUE',
    yanlis: 'FALSE',
    azKisili: AZ_KISILI,
    azKisiliArti: (etiket) => `${AZ_KISILI} + ${etiket}`,
    tumKatilimcilar: 'All participants',
    atanmadi: 'Not assigned',
    gosterge: (baslik) => `Missing: ${baslik}`,
  },
  // K6 (proje sahibi, 27 Aralık 2026): çekirdeğin `Metinler::grup`'uyla aynı (crates/core/tests/metin.rs).
  grup: {
    varsayilanDeney: 'Treatment',
    varsayilanKontrol: 'Control',
  },
  hata: {
    metinler: {
      OKUNAMADI: 'The file could not be read. Check that it is an Excel file that opens, then choose it again.',
      BOS_DOSYA: 'The file is empty. Choose a file that contains data.',
      YAZILAMADI: 'The result file could not be created. Try again; if the problem persists, reload the page.',
      SAYFA_YOK: 'The selected sheet was not found in the file. Choose the file again and pick the sheet from the list.',
      BASLIK_SATIRI_GECERSIZ:
        'The row chosen as the header row lies outside the data on the sheet. Choose the row that contains the headers.',
      SUTUN_YAPILANDIRMASI_UYUMSUZ:
        'The columns in the file do not match the settings; the file may have changed after the settings were made. Choose the file again and check the settings.',
      BIRDEN_FAZLA_KIMLIK: 'More than one column is set as the ID. Keep only one column as the ID.',
      GRUP_BUYUKLUGU_ASIMI:
        'The two groups together are larger than the number of people who can be assigned. Make the groups smaller.',
      GRUP_COK_KUCUK: 'Each group needs at least 2 people. Make the groups larger.',
      AZAMI_CEKIM_ASILDI: `${DENGE_BULUNAMADI} Set the balance strictness to “0.05”. If the problem persists, try turning off variables that have small categories or empty cells.`,
      KABUL_YOK: `${DENGE_BULUNAMADI} Set the balance strictness to “0.05” and try again.`,
      GECERSIZ_YAPILANDIRMA: 'One of the settings is invalid. Check the seed and the other settings.',
      ONDALIK_AYIRICI_CELISKI:
        'In one column some numbers use a point and others a comma as the decimal separator; turn this variable off or fix the file.',
      ONDALIK_AYIRICI_BELIRSIZ:
        'For the numbers in one column it is unclear whether the decimal separator is a point or a comma. Choose one in the column’s setting.',
      DEGISKEN_SAYISI_COK_FAZLA:
        'There are too many variables to balance. Turn some variables off or merge small categories in columns with many categories.',
      MATRIS_COK_BUYUK: 'The data is too large for this tool. Reduce the number of people or of variables to balance.',
      HUCRE_COK_UZUN: `A cell ${HUCRE_SINIRI}`,
      BICIM_SURUMU_YENI:
        'This result file was created with a newer version of Equiset. Use the current version of Equiset.',
      PARAMETRELER_OKUNAMADI: 'No Equiset settings were found in this Excel file.',
      // K3; with sheet names: `parametrelerBirdenCok`.
      PARAMETRELER_BIRDEN_COK:
        'This file has Equiset settings on more than one sheet. Keep only one of them, delete the others and choose the file again.',
      SABLON_SURUMU_YENI:
        'This settings file was created with a newer version of Equiset. Use the current version of Equiset.',
      SABLON_OKUNAMADI: 'This file could not be read as an Equiset settings file or result file.',
      // K1, R0.
      ESIK_ULASILAMAZ:
        'No assignment can reach the required balance because of one variable: some people in it cannot be split evenly enough between the two groups. Try turning off variables that have small categories or empty cells.',
      IC_HATA: 'An unexpected internal error occurred. Reload the page and try again; if the problem persists, report it with the code below.',
      GECERSIZ_DURUM: 'Something went wrong while creating the groups. Start creating the groups again.',
      WORKER_ACILAMADI: 'The calculation engine could not be started. Reload the page; if the problem persists, update your browser.',
      WORKER_HATASI: 'The calculation engine stopped unexpectedly. Reload the page and try again.',
      BASLATMA_ZAMAN_ASIMI: 'The calculation engine did not start in time. Reload the page.',
      ISTEMCI_KAPALI: 'The calculation engine is closed. Reload the page.',
      ILETI_GONDERILEMEDI: 'The file could not be sent to the calculation engine. Choose the file again.',
      IS_SURUYOR: 'Groups are already being created. Wait for it to finish or cancel it.',
      // ABD yazımı (proje sahibi, 28 Aralık 2026).
      IPTAL_EDILDI: 'Canceled. You can change the settings and try again.',
      OKUMA_IPTAL_EDILDI: 'Canceled.',
      ANALIZ_YOK: 'The file’s information was not found in the calculation engine. Choose the file again.',
      WASM_BASLATILAMADI:
        'The calculation module could not be started in this browser. Update your browser and open the page again.',
      BILINMEYEN: 'An unexpected error occurred. Reload the page and try again.',
    },
    hucreSatirSutun: (satir, sutun) => `The cell in row ${satir}, column ${sutun} ${HUCRE_SINIRI}`,
    hucreSatir: (satir) => `A cell in row ${satir} ${HUCRE_SINIRI}`,
    ondalikCeliski: (sutun) =>
      `In the “${sutun}” column some numbers use a point and others a comma as the decimal separator; turn this variable off or fix the file.`,
    ondalikBelirsiz: (sutun) =>
      `It is unclear how to read the numbers in the “${sutun}” column; make a choice for this column on the Variables screen.`,
    grupCokKucuk: (nT, nC) =>
      `The groups are set to ${kisi(nT)} and ${kisi(nC)}; each group needs at least 2 people. Make the groups larger.`,
    // K1: R1, R2, R3a, R3b.
    esikEksik: (sutun) =>
      `No assignment can reach the required balance: the people with an empty “${sutun}” value cannot be split evenly enough between the two groups. Fill in the empty cells, choose “Exclude” under “People with missing information”, or turn this variable off.`,
    esikEksikSecenek: (sutun) =>
      `No assignment can reach the required balance: the people with an empty “${sutun}” value (the “Missing” category) cannot be split evenly enough between the two groups. Fill in the empty cells, choose “Exclude” under “People with missing information”, or turn this variable off.`,
    esikSecenekHassasiyet: (sutun, secenek) =>
      `No assignment can reach the required balance: the people in the “${secenek}” category of “${sutun}” cannot be split evenly enough between the two groups. Tick “Distribute each category proportionally between the groups” for this variable, set the balance strictness to “0.05”, or turn this variable off.`,
    esikSecenek: (sutun, secenek) =>
      `No assignment can reach the required balance: the people in the “${secenek}” category of “${sutun}” cannot be split evenly enough between the two groups. Tick “Distribute each category proportionally between the groups” for this variable, or turn this variable off.`,
    // Görev 12b (proje sahibi, 27 Aralık 2026).
    esikDiger: (liste) => `The same problem also affects: ${liste}.`,
    azamiCekim05:
      'No sufficiently balanced groups were found. Try turning off variables that have small categories or empty cells.',
    grupBuyukluguAsimi: (nT, nC, toplam, n) =>
      `The groups are set to ${kisi(nT)} and ${kisi(nC)}; the total of ${kisi(toplam)} is more than the ${kisi(n)} who can be assigned. Make the groups smaller.`,
    // Görev 9. Spec §4.5: the English name first.
    sayfaYok: (trAd, enAd) => `Sheet ${[enAd, trAd].filter((a): a is string => a !== null).map(tirnak).join(' / ')} is missing`,
    parametrelerBirdenCok: (liste) =>
      `This file has Equiset settings on more than one sheet: ${liste}. Keep only one of them, delete the others and choose the file again.`,
  },
  teknik: {
    isIptal: 'Job canceled',
    atamaSuruyor: 'An assignment is already running',
    zamanAsimi: (ms) => `Worker was not ready within ${ms} ms`,
    kullanilamaz: (kod, ayrinti) => `Worker unavailable (${kod}): ${ayrinti}`,
    sonucCozulemedi: (neden) => `Assignment result could not be decoded: ${neden}`,
    workerHatasi: 'Worker error',
    yanitCozulemedi: 'messageerror: Worker response could not be decoded',
    analizYok: 'A sheet must be set up with analizKur first',
  },
  uyari: {
    ve: ' and ',
    tirnak,
    satirKalan: (ilk, kalan) => `${ilk} and ${sayi(kalan)} more ${kalan === 1 ? 'row' : 'rows'}`,
    listeKalan: (ilk, kalan) => `${ilk} and ${sayi(kalan)} more`,
    kimlikOrnegi: (deger, satirlar, satirSayisi) => `${tirnak(deger)} (${satirSayisi === 1 ? 'row' : 'rows'} ${satirlar})`,
    yinelenenKimlik: (sutun, ornekler, kalan) =>
      `The same ID appears more than once in the ${tirnak(sutun)} column: ${ornekler}${kalan > 0 ? ` and ${sayi(kalan)} more ${kalan === 1 ? 'value' : 'values'}` : ''}. Fix the IDs and choose the file again.`,
    sabitSutun: (sutun) =>
      `Everyone has the same value in the ${tirnak(sutun)} column; this column adds nothing to the balancing.`,
    bosSutun: (sutun) => `The ${tirnak(sutun)} column has no values.`,
    cokDuzeyli: (sutun, n) =>
      `The ${tirnak(sutun)} column has ${sayi(n)} different categories. So many categories can weaken the balance of the other variables; consider merging small categories before turning this variable on.`,
    nadirDuzey: (sutun, liste) =>
      `The ${tirnak(sutun)} column has categories that very few people have: ${liste}. Consider merging them.`,
    birlesikHucre: (n) =>
      `The file has ${n === 1 ? 'one merged area' : `${sayi(n)} merged areas`}. The value of a merged area was written into every cell it covers. If this is not right, unmerge the cells in Excel and write each row’s own value.`,
    hataliHucre: (sutun, satirlar, satirSayisi) =>
      `Cells with Excel error values in the ${tirnak(sutun)} column were counted as missing (${satirSayisi === 1 ? 'row' : 'rows'} ${satirlar}).`,
    bosSatir: (n) => `${sayi(n)} empty ${n === 1 ? 'row was' : 'rows were'} skipped.`,
    yinelenenBaslik: (baslik, yeniAd) =>
      `The header ${tirnak(baslik)} appears in more than one column; this column was named ${tirnak(yeniAd)}.`,
    hataliBaslik: (sutun, yeniAd) => `The header of column ${sutun} could not be read; it was named ${tirnak(yeniAd)}.`,
    sayiOlmayanSatirlar: (sutun, satirlar, satirSayisi) =>
      `Values that are not numbers in the ${tirnak(sutun)} column were counted as missing (${satirSayisi === 1 ? 'row' : 'rows'} ${satirlar}).`,
    sayiOlmayan: (sutun, n, ornek, tekDeger, disarida) => {
      const ne = tekDeger
        ? `${tirnak(ornek)} instead of a number`
        : `a value that is not a number (for example ${tirnak(ornek)})`;
      const ek = disarida ? ' Because people with missing information are not assigned, these people will be left out too.' : '';
      return `For ${kisi(n)}, the ${tirnak(sutun)} cell contains ${ne}. Their ${tirnak(sutun)} value will be counted as empty.${ek}`;
    },
    // Grup adı cümle içinde "the … group" (proje sahibi, 27 Aralık 2026).
    eksikNedeniyleDisarida: (n, deney, kontrol) =>
      deney !== null && kontrol !== null
        ? `${kisi(n)} with some missing information ${n === 1 ? 'was' : 'were'} not assigned to the ${tirnak(deney)} or ${tirnak(kontrol)} group.`
        : `${kisi(n)} with some missing information ${n === 1 ? 'was' : 'were'} not assigned to a group.`,
    birlestirme: (liste, tek, ortak) => {
      const neden = `Because few people have ${tek ? 'the category' : 'the categories'} ${liste},`;
      if (ortak !== null) return `${neden} ${tek ? 'it was' : 'they were'} distributed proportionally together with ${tirnak(ortak)}.`;
      const ad = tirnak(AZ_KISILI);
      return tek
        ? `${neden} this category was distributed proportionally on its own as ${ad}.`
        : `${neden} these categories were distributed proportionally together as ${ad}.`;
    },
    birlestirmeCoktu:
      'This variable could not be distributed proportionally because its categories do not have enough people to split between the groups.',
    tabakalamaKapali: (liste, n) => {
      const coklu = n > 1;
      const bas = n === 0 ? 'Proportional distribution was not possible' : `Proportional distribution by ${liste} was not possible`;
      const bunlar = coklu ? 'These variables were' : 'This variable was';
      return `${bas}: some categories have so few people that the groups could not be split by ${coklu ? 'these variables' : 'this variable'}. ${bunlar} still balanced together with the others. If you need proportional distribution, try merging small categories or ticking the “distribute proportionally” box for fewer variables.`;
    },
    olcutYok: (durum) => {
      const ilk =
        durum === 'orantili'
          ? 'No further variable was left to balance. The groups were distributed proportionally by the variables you chose; the rest was decided at random.'
          : durum === 'rastgele'
            ? 'No variable was left to balance, so the groups were formed at random only.'
            : 'No further variable was left to balance, so the groups were formed without a further balance search.';
      return `${ilk} The variables you chose are either the same for everyone or already determined by the proportionally distributed variables. If you want other variables balanced too, add them on the Variables step.`;
    },
    rankDusuk:
      'Some of the variables you chose repeat each other: knowing one tells you the other. They were used once in the balancing; this does not affect the result. If you like, you can turn one of the repeating variables off.',
    sonluOlmayanIstatistik: (degisken) => `A statistic for ${tirnak(degisken)} could not be computed and “—” was shown.`,
    kullanilmayanSutunUyarilari: (sutunSayisi, uyariSayisi) =>
      `${sayi(sutunSayisi)} unused ${sutunSayisi === 1 ? 'column has' : 'columns have'} ${sayi(uyariSayisi)} reading ${uyariSayisi === 1 ? 'warning' : 'warnings'}.`,
    kapaliSutunAtlandi: (sutun) =>
      `The ${tirnak(sutun)} column was not included in the APA table because its decimal separator could not be determined. If you choose the separator on the Variables step, it will be included.`,
  },
  ornek: {
    baslik: 'Your file should look like this',
    devami: '…',
    kurallar: ['Headers in the first row', 'One person per row', 'One variable per column'],
    indir: 'Download the sample file',
  },
  apaTablosu: {
    baslik: 'APA table',
    dilGrubu: 'Table language and decimal separator',
    trVirgul: 'Turkish, comma',
    trNokta: 'Turkish, point',
    en: 'English',
    kopyala: 'Copy table',
    kopyalandi: 'Table copied.',
    secildi: (kisayol) => `Table selected; copy it with ${kisayol}.`,
  },
  grafik: {
    hepsiYakin: 'The two groups are very close on all variables.',
    disinda: (ogeler) => `The two groups are very close on all variables except ${ogeler}.`,
    cokFark: (k) => `There is a small difference between the groups on ${k} ${k === 1 ? 'variable' : 'variables'}; details below.`,
    karsilastirmaYok: 'There is nothing to compare in the chart because there is no variable to balance.',
    secenekSayisi: (n) => `${n} ${n === 1 ? 'category' : 'categories'}`,
    eksik: 'missing',
    yonerge:
      'The closer a dot is to the middle line, the more similar the two groups are on that variable. Shaded area: negligible difference.',
    serit: 'negligible difference (±0.1)',
    eksenAdi: 'Standardized mean difference',
    yon: (grup) => `Higher in the ${grup} group`,
    fark: 'Difference',
    tabloBaglantisi: 'The same information in the table below',
    grafikAdi: 'Balance chart',
    orantiliBilgiler: 'Proportionally distributed variables',
    ozetDegerleri: (deneyAdi, deney, kontrolAdi, kontrol) => `(${deneyAdi} ${deney} · ${kontrolAdi} ${kontrol})`,
    ozetGostergeEtiketi: (bilgi) => `People with an empty “${bilgi}” value`,
    ozetYakin: (n) => `On the other ${sayi(n)} ${n === 1 ? 'row' : 'rows'} of the chart the two groups are very close.`,
    ozetKalan: (n) => `and ${sayi(n)} more ${n === 1 ? 'row' : 'rows'} (in the detailed chart)`,
    ozetOrantili:
      'Small unavoidable differences remain in the proportionally distributed variables because people could not be split exactly; you can see them in the detailed chart.',
    ayrintiliGrafik: 'Detailed chart',
    isaretAciklamasi: '▲ small difference (|difference| ≥ 0.1)',
    okunan: (ad, fark, yon, kucukFark, degerler) => {
      const govde = fark === null ? 'difference could not be computed' : `difference ${fark}${yon === null ? '' : `; ${yon}`}`;
      return `${ad}: ${kucukFark ? 'small difference; ' : ''}${govde}${degerler ?? ''}.`;
    },
    okunanDegerler: (deneyAdi, deney, kontrolAdi, kontrol) => ` (${deneyAdi} ${deney}, ${kontrolAdi} ${kontrol})`,
    okunanAyni: 'the same in both groups',
    degerYok: 'no value',
  },
  bilgiler: {
    baslik: 'Which variables should be balanced?',
    altSatir:
      'Variables that are on are distributed so that the two groups are similar. Variables that are off are not used when forming the groups; if “Show in APA table” is ticked, they still appear in the table.',
    turYardimi:
      '“change type” decides whether a variable counts as a number or as categories: for a number the two groups’ means are compared, for categories the share of each category. Amounts such as scores and ages should be numbers; names such as school or province codes should be categories.',
    anahtarDurumu: (acik) => (acik ? 'balanced' : 'not balanced'),
    esitDagitEtiketi: 'Distribute each category proportionally between the groups',
    esitDagitYardimi:
      'If ticked, the people in each category of this variable are distributed between the two groups in proportion to the group sizes (equally if the groups are equal; if it does not divide exactly, there may be a difference of one person). If not ticked, the variable is still balanced, but small differences between the shares may remain.',
    tumuDurumu: (acik, toplam) => `On: ${acik} of ${toplam}`,
    tumunuAcKapa: 'Turn all variables on or off',
    kullanilamazTuru: 'unusable',
    secenekSayisi: (n) => `${n} ${n === 1 ? 'category' : 'categories'}`,
    sayi: 'Number',
    turuDegistir: 'change type',
    turuDegistirEtiketi: (baslik) => `change type: ${baslik}`,
    onayla: 'Confirm',
    onaylaEtiketi: (baslik) => `Confirm: ${baslik}`,
    dengelensinEtiketi: (baslik) => `Balance ${baslik}`,
    kimlikBenzeriNedeni:
      'Every value in this column belongs to only one person; showing it in the table could identify people, so it starts turned off.',
    tekDegerBos: (sutun, deger) =>
      `The “${sutun}” column has a single value (“${deger}”) and empty cells. Empty cells count as missing. If the empty cells mean another value (for example “No” or 0), write it in the file explicitly.`,
    apaGosterEtiketi: 'Show in APA table',
    cokSecenekBilgisi: (sutun, n) =>
      `“${sutun}” has ${sayi(n)} different categories. So many categories can weaken the balance of the other variables; consider merging small categories.`,
    sabitSutunAciklamasi: 'Same value for everyone.',
    bosSutunAciklamasi: 'No values; cannot be balanced.',
    kapaliCeliski: (sutun) =>
      `In the “${sutun}” column some numbers use a point and others a comma as the decimal separator. This variable is not balanced; choose the decimal separator for it to appear in the APA table. Numbers that do not fit the choice count as empty.`,
    rozetYeni: 'New',
    rozetGozden: 'Review',
    ondalikSorusu: (sutun, ornek, binlik, _binlikEk, ondalik, _ondalikEk) =>
      `The ${sutun} column contains ${ornek}. Is this ${binlik} or ${ondalik}?`,
    ondalikGenel: (sutun, ornek) =>
      ornek !== undefined
        ? `The ${sutun} column contains ${ornek}. Which is the decimal separator?`
        : `Which is the decimal separator for the numbers in the ${sutun} column?`,
    nokta: 'Point',
    virgul: 'Comma',
    ayiriciGrubu: (baslik) => `${baslik} decimal separator`,
    digerOnerisi: (n, duzeyler, hedef) => {
      const ozet = `${n} rare ${n === 1 ? 'category' : 'categories'} (${duzeyler})`;
      return hedef !== null ? `${ozet} will be treated together as “${hedef}”.` : `${ozet} will be kept separate.`;
    },
    ayriTut: 'Keep separate',
    birlestir: 'Merge',
    sablonUygulandi: 'Previous settings applied.',
    sablonYeni: (yeni) => [
      'This file has ',
      { kalin: `${yeni} new ${yeni === 1 ? 'variable' : 'variables'}` },
      '; review and confirm.',
    ],
    sablonGozden: (gozden) => ['Review and confirm ', { kalin: `${gozden} ${gozden === 1 ? 'variable' : 'variables'}` }, '.'],
    sablonYeniVeGozden: (yeni, gozden) => [
      'This file has ',
      { kalin: `${yeni} new ${yeni === 1 ? 'variable' : 'variables'}` },
      ' and ',
      { kalin: `${gozden} ${gozden === 1 ? 'variable' : 'variables'}` },
      ' to review; confirm them.',
    ],
    sablonDosyadaYok: (liste) => ` Not in this file and skipped: ${liste}.`,
    sablonDuzeyYok: (sutun, liste, sayi) => ` ${sutun}: ${sayi === 1 ? 'category' : 'categories'} not in this file: ${liste}.`,
    kimlikSorusu: (sablondaki, _sablondakiEk, yeni, _yeniEk) =>
      `Which column identifies the participants: “${sablondaki}” or “${yeni}”?`,
    kimlikEtiketi: 'Column identifying participants:',
    kimlikDegistirEtiketi: 'Change the column identifying participants',
    degistir: 'change',
    kimlikYok: 'No column identifying participants was found; participants will be identified by their Excel row number.',
    kimlikSecEtiketi: 'Choose the column identifying participants',
    sec: 'choose',
    kimlikSecimi: 'Column identifying participants',
    kimlikYokSecenegi: 'None (Excel row number)',
  },
  denetim: {
    onceDosya: 'Choose a file first.',
    eslestiriliyor: 'Matching the settings…',
    belirsizSecim: (baslik) => `Make a choice for the ${baslik} column.`,
    celiskiOkunamiyor: (baslik) =>
      `The numbers in the ${baslik} column cannot be read; turn this variable off or fix the file.`,
    gozdenOnayla: (n) => `Review and confirm ${n} ${n === 1 ? 'variable' : 'variables'}.`,
    yeniOnayla: (n) => `Confirm ${n} new ${n === 1 ? 'variable' : 'variables'}.`,
    kimlikSecin: 'Choose the column identifying participants.',
    enAzBir: 'Choose at least one variable.',
    adBos: 'A group name cannot be empty.',
    adYasak: (ad) => `A group name cannot be “${ad}”.`,
    adlarAyni: 'The two groups cannot have the same name.',
    adUzun: (sinir) => `A group name can be at most ${sinir} characters.`,
    sayiAz: 'Each group needs at least 2 people.',
    sayiToplam: (kalan) => `The total cannot exceed ${kalan} ${kalan === 1 ? 'person' : 'people'}.`,
    tohumGecersiz: 'The seed is invalid.',
  },
  sonuc: {
    pNotu:
      'p-values are descriptive only: this method selects balanced assignments, so they tend to be large, and it does not account for stratification. Judge the balance by the SMD.',
    testAdlari: { WelchT: 'Welch t', KiKare: 'Chi-square', FisherKesin: 'Fisher exact', Permutasyon: 'Permutation' },
    kucukFark: '▲ Small difference',
    dengeli: '● Balanced',
    herkesteAyni: '— Same for everyone',
    orantiliDagitildi: ' · distributed proportionally',
    orantiliDagitilamadi: '· could not be distributed proportionally',
    tabloBilgi: 'Variable',
    tabloSecenek: 'Category',
    tabloTest: 'Test',
    tabloEksik: 'missing',
    grupSayilari: (deneyAdi, nT, kontrolAdi, nC) => `${deneyAdi} ${kisi(nT)} · ${kontrolAdi} ${kisi(nC)}`,
    disarida: (n) => ` · ${sayi(n)} not assigned`,
    excelIndir: 'Download Excel',
    indirildi: 'Downloaded.',
    sablonKaydet: 'Save these settings for the next study',
    ayrintiliRapor: 'Detailed balance report',
    tablo: 'Table',
    teknikOzet: 'Technical summary',
    teknikOzetBas: (m, a, r) => `M = ${m} · threshold a = ${a} · r = ${sayi(r)} · p`,
    teknikOzetSon: (pA, cekim) => ` = ${pA} (nominal) · ${sayi(cekim)} ${cekim === 1 ? 'draw' : 'draws'} · seed `,
    uyarilar: 'Warnings',
    ayarlaraDon: 'Back to settings',
    yeniDosya: 'Start with a new file',
    oneri:
      'This small difference is not a problem for most studies. If this variable is very important to you, use “Distribute each category proportionally between the groups” in your next study.',
    farkSayisal: (grup) => `Slightly higher in the ${grup} group.`,
    farkDuzey: (secenek, grup, a, b) =>
      `The category “${secenek}” is slightly more common in the ${grup} group (${a} / ${b}).`,
    farkGosterge: (bilgi, grup, a, b) =>
      `People with an empty “${bilgi}” value are slightly more common in the ${grup} group (${a} / ${b}).`,
    olusturuldu: '● Groups created',
    orantiliEkAramaYok: 'The chosen variables were distributed proportionally; no further balance search was made.',
    rastgele: 'The groups were formed at random; there was no variable to balance.',
    gruplarDengeli: '● Groups are balanced',
    birFark: '▲ Small difference on one variable',
    cokFark: (k) => `▲ Small difference on ${k} variables`,
    eksikDokumu: (n, yuzde, liste) =>
      `Because of missing information, ${kisi(n)} (${yuzde} of the list) ${n === 1 ? 'was' : 'were'} not assigned: ${liste}.`,
    eksikDokumuKalan: (n) => `and ${sayi(n)} more ${n === 1 ? 'variable' : 'variables'}`,
    eksikDokumuCakisma: 'A person may be counted under more than one variable.',
    eksikDokumuRastgele: (n) =>
      `The other ${n === 1 ? 'person was' : `${sayi(n)} people were`} left out by random selection because the two groups together are smaller than the number of people who could be assigned.`,
    yuzde: (y) => `${y}%`,
    yuzdeBirdenAz: 'less than 1%',
    yuzdeDoksanDokuzdanFazla: 'more than 99%',
    alfaEtiketi: 'Significance level (α)',
    alfa: (alfa) => sayiBicimle('en', Number(alfa)),
    alfaIndirmeNotu: (alfa) => `The APA sheets are written with α = ${alfa}.`,
    tekrarUyarisi:
      'You have already created groups for this file in this session. Use a single result per study; picking the one you like can make the results misleading.',
    yeniDosyaSorusu: 'You have not downloaded the Excel file. Switch to a new file anyway?',
    yeniDosyaSorusuAlfa: (alfa) =>
      `You have not downloaded the Excel file written with α = ${alfa}. Switch to a new file anyway?`,
  },
  lisansCercevesi: {
    gomuluEtiket: (kimlik, paket, surum, lisans) => `${kimlik} [in ${paket} ${surum}; ${lisans}]`,
    telifMetinde: '(The copyright lines are in the license text below.)',
    telifYok: '(The license file has no copyright line.)',
    bolum: (sira, lisans, bilesen) => `${sira}. ${lisans} (${bilesen} ${bilesen === 1 ? 'component' : 'components'})`,
    lisansMetni: 'License text:',
    giris: (surum, bilesen) => `Equiset ${surum}: third-party licenses

Copyright notices and license texts of the ${bilesen} components whose code or
output is part of equiset-v${surum}.html. Each license text is written once; above it
the components that use it are listed, each with its own copyright lines. The
square brackets give the component's source and declared license; for licenses
with a choice, the one in the section heading was chosen. The JavaScript
generated by wasm-bindgen is covered by wasm-bindgen's notice.`,
    rustStd: 'Rust standard library',
    rustStdBolum: (yol) => `Rust standard library, ${yol}`,
    yolsuzBolum: 'section without a path in the document',
  },
};
