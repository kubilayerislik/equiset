// Equiset kullanım kılavuzu — Typst kitap şablonu.
// Gövde (web/kilavuz/typst.ts'in ürettiği kaynak) bu dosyayı içe aktarır ve `#show: kilavuz` ile başlar.
// Derleme: typst compile --root <depo> --ignore-system-fonts --font-path docs/kullanim-kilavuzu/yazitipleri
// Paket (@preview/…) kullanılmaz; ağ isteği yoktur. Görsel yolları depo köküne göre mutlaktır (/docs/…).

#let renk = (
  vurgu: rgb("#0071E3"),
  vurgu-acik: rgb("#EAF2FD"),
  murekkep: rgb("#1D1D1F"),
  murekkep-2: rgb("#6E6E73"),
  cizgi: rgb("#E5E5EA"),
  cizgi-koyu: rgb("#D2D2D7"),
  yuzey: rgb("#F5F5F7"),
  bilgi: rgb("#0058B0"), bilgi-zemin: rgb("#EAF2FD"),
  basari: rgb("#1E7B34"), basari-zemin: rgb("#EAF6EC"),
  uyari: rgb("#8A4B00"), uyari-zemin: rgb("#FFF4E0"),
  // Önemli: GitHub uyarılarındaki gibi mor (Not'un mavisinden ayrı).
  mor: rgb("#8250DF"), mor-zemin: rgb("#F3EEFC"),
)

// A4 sayfa ve kenar boşlukları; şekil yerleşimi metin alanını bunlardan hesaplar.
#let sayfa-duzeni = {
  let kenar = (left: 32mm, right: 22mm, top: 26mm, bottom: 22mm)
  (
    kenar: kenar,
    metin-genisligi: 210mm - kenar.left - kenar.right,
    metin-alti: 297mm - kenar.bottom,
    metin-yuksekligi: 297mm - kenar.top - kenar.bottom,
  )
}

#let serif = "Libertinus Serif"
#let sans = "Inter"

// Türkçe büyük harf: upper() dile duyarlı değil (i → I olurdu). Önce i/ı çevrilir; İngilizcede (`dil: "en"`)
// düz upper. Şablonda büyük harfli her etiket bununla yazılır; düz upper( yalnızca bu satırda geçer (test denetler).
#let buyuk(s, dil: "tr") = upper(if dil == "tr" { s.replace("i", "İ").replace("ı", "I") } else { s })
// İlk harf büyük (yalnızca dizgide; kaynak metin değişmez).
#let ilk-buyuk(s, dil: "tr") = {
  let k = s.clusters()
  if k.len() == 0 { s } else { buyuk(k.first(), dil: dil) + k.slice(1).join() }
}

// ---- Dil (Görev 16) ----
// Derlemenin dili `--input dil=en` ile verilir (typst-derle.ts); verilmezse Türkçe. Şablonun sabit etiketleri
// buradan okunur: kılavuzun metni değil, yalnızca dizginin kendi yazıları. Gövde `kilavuz.with(dil: …)` ile kendi
// dilini de söyler; ikisi tutmazsa derleme durur (bir dilin gövdesi öbür dilin etiketleriyle dizilmesin).
#let derleme-dili = sys.inputs.at("dil", default: "tr")
#let _etiketler = (
  tr: (
    belge: "Equiset kullanım kılavuzu",
    kapak: "Kullanım kılavuzu",
    surum: "Sürüm",
    tarih: "Tarih",
    baski: "Bu baskı",
    depo: "Kaynak depo",
    yontem: "Yöntem kılavuzu",
    yazitipleri: "Yazı tipleri",
    yazitipi-satiri: "Inter 4.1 ve Libertinus Serif, SIL Open Font License 1.1",
    icindekiler: "İçindekiler",
    bolum: "Bölüm",
    ek: "Ek",
    kisim: "Kısım",
    ekler-no: "Ek",
    sekil: "Şekil",
    degistirilmis: "Değiştirilmiş örnek dosya",
    sayfa: "s.",
    soru: "S",
    "not": "Not",
    ipucu: "İpucu",
    onemli: "Önemli",
    dikkat: "Dikkat",
    kontrol: "Kontrol listesi",
    // "ya": "ya da"nın ilk sözcüğü.
    baglaclar: ("ve", "ile", "veya", "ya"),
  ),
  en: (
    belge: "Equiset user guide",
    kapak: "User guide",
    surum: "Version",
    tarih: "Date",
    baski: "This printing",
    depo: "Source repository",
    yontem: "Method guide",
    yazitipleri: "Typefaces",
    yazitipi-satiri: "Inter 4.1 and Libertinus Serif, SIL Open Font License 1.1",
    icindekiler: "Contents",
    bolum: "Section",
    ek: "Appendix",
    kisim: "Part",
    ekler-no: "App.",
    sekil: "Figure",
    degistirilmis: "Modified sample file",
    sayfa: "p.",
    soru: "Q",
    "not": "Note",
    ipucu: "Tip",
    onemli: "Important",
    dikkat: "Warning",
    kontrol: "Checklist",
    baglaclar: ("and", "or", "with"),
  ),
)
#assert(derleme-dili in _etiketler, message: "kılavuz: bilinmeyen dil: " + derleme-dili + " (tr ya da en)")
#let _e(anahtar) = _etiketler.at(derleme-dili).at(anahtar)
// Büyük harfli etiketler derlemenin diliyle.
#let _buyuk(s) = buyuk(s, dil: derleme-dili)

// ---- Yapı işaretleri ----
// Her başlık bir <baslik> metadata'sı bırakır: (tur: "kisim" | "bolum" | "alt", no, ad).
// İçindekiler, kısım içindekileri ve üst bilgi bunları sorgular. Bölüm ve ek açılış sayfaları
// ayrıca <acilis> bırakır (o sayfada üst bilgi yok, sayfa numarası altta).
// Göndermeler için her bölüm/alt bölüm `label("bolum-" + no)` etiketli bir metadata da bırakır.

#let _baslik(tur, no, ad) = [#metadata((tur: tur, no: no, ad: ad)) <baslik>]
#let _hedef(no) = if no != none { [#metadata(no) #label("bolum-" + str(no))] }
// PDF yer imleri için görünmez başlık.
#let _yer-imi(duzey, metin) = place(hide(heading(level: duzey, outlined: false, bookmarked: true, metin)))

#let _sayfa-no(konum) = str(counter(page).at(konum).first())

// ---- Satır içi öğeler ----

// Görsellerdeki mavi dolu daireyle aynı işaret. Satır kutusunu büyütmez: daire, küçük harf
// yüksekliğinin ortasına ortalanarak yerleştirilir.
#let isaret-daire(n, r: 0.5em) = circle(
  radius: r, fill: renk.vurgu, stroke: none, inset: 0pt,
  align(center + horizon, text(font: sans, weight: "bold", size: 0.66em, fill: white,
    top-edge: "cap-height", bottom-edge: "baseline", str(n))),
)
#let isaret(n) = box(width: 1.05em, height: 0.5em,
  place(left + horizon, dy: -0.06em, isaret-daire(n)))

// Arayüz etiketi [[…]]: uygulamanın sans yazısına yakın, hafif düğme zemini. Kutunun yüksekliği
// büyük harf yüksekliğidir; zemin outset ile taşar, satır aralığını etkilemez.
#let etiket(s) = box(
  fill: renk.yuzey, stroke: 0.4pt + renk.cizgi-koyu, radius: 2.5pt,
  inset: (x: 2.4pt, y: 0pt), outset: (y: 2.4pt),
  text(font: sans, weight: "medium", size: 0.86em, fill: renk.murekkep,
    top-edge: "cap-height", bottom-edge: "baseline", s),
)

// Numaralı daireyle başlayan madde: madde noktası yerine daire.
#let isaretli-madde(n, govde) = block(above: 0.55em, below: 0.55em,
  grid(columns: (1.35em, 1fr), column-gutter: 0.35em,
    box(height: 0.75em, place(left + horizon, dy: 0.02em, isaret-daire(n))), govde))

// Kontrol listesi maddesi: madde noktası yerine boş bir kutucuk. Kutucuk çizilir (yazı tipine bağlı değil),
// içi beyaz ve kenarı koyu; basılı kâğıtta kalemle işaretlenebilir. Her kutucuk <kontrol-kutucugu> bırakır.
#let kontrol-maddesi(govde) = block(above: 0.55em, below: 0.55em,
  grid(columns: (1.35em, 1fr), column-gutter: 0.35em,
    box(height: 0.75em, place(left + horizon, dy: 0.02em, {
      [#metadata(none) <kontrol-kutucugu>]
      rect(width: 0.95em, height: 0.95em, radius: 1pt, stroke: 0.8pt + renk.murekkep, fill: white)
    })),
    govde))

// İki noktayla biten ve ardından liste ya da şekil gelen paragraf (ör. "… şöyle söyler:"): sayfanın
// sonunda tek kalmaz, sonraki bloğun en az ilk parçasıyla aynı sayfada durur. Aralık gövde
// paragraflarınınkiyle aynıdır.
#let paragraf-araligi = 0.95em
#let on-cumle(govde) = block(sticky: true, above: paragraf-araligi, below: paragraf-araligi, govde)

// İşaretli maddelerin (ve aynı listedeki düz maddelerin) listesi. Maddelerin kendi aralığı 0,55em; listeden
// sonra gelen paragrafın üstünde ise gövdedeki gibi paragraf aralığı olur (Typst'in #list'i gibi). Kural
// bütün kılavuzdadır: düz ve numaralı listeler bunu zaten yapar.
#let isaretli-liste(govde) = block(above: 0.55em, below: paragraf-araligi, govde)

// Bölümün son iki düz paragrafı (typst.ts): bölümün son sayfasında son paragraf tek kalmasın, önceki paragraf da
// ikiye bölünüp birkaç satırı bölüm sonu sayfasına düşmesin. İkisi birlikte metin alanının üçte birinden kısaysa
// bölünmez bir blok olur (sayfa sonuna en çok o kadar boşluk bırakabilir); uzunsa olağan dizilir. Bağlam ister.
#let bolum-sonu(govde) = context {
  let boy = measure(block(width: sayfa-duzeni.metin-genisligi, govde)).height
  if boy < sayfa-duzeni.metin-yuksekligi / 3 { block(breakable: false, govde) } else { govde }
}

// İşaretli maddelerle aynı listedeki düz madde: aynı hizada, dairenin yerinde madde noktası.
#let madde(govde) = block(above: 0.55em, below: 0.55em,
  grid(columns: (1.35em, 1fr), column-gutter: 0.35em,
    align(center, text(fill: renk.vurgu, "•")), govde))

// Ekran iletisi {{…}}: tırnak içinde eğik. İleti tırnakla başlıyor ya da bitiyorsa dış tırnak hiç
// eklenmez (kendi tırnakları ve eğik yazı onu ileti olarak gösterir; iç içe ya da eşsiz tırnak çıkmaz).
#let ileti(s) = {
  let tirnak = ("“", "”", "\"")
  let kendi-tirnakli = tirnak.any(t => s.starts-with(t) or s.ends-with(t))
  text(style: "italic", if kendi-tirnakli { s } else { "“" + s + "”" })
}

// Satır içi kod ve dosya adları: tek parça kutu; satır sonunda bölünmez, hecelenmez ve iki yana
// yaslı satırda içindeki boşluklar genişlemez.
#let kod(s) = box(raw(s))

// Çapraz gönderme: `metin` olduğu gibi yazılır ("bkz. 4.2"), ardına hedefin sayfası eklenir
// ("bkz. 4.2, s. 12"); tümü tıklanabilir. Hedef yoksa derleme durur.
#let bkz(hedef-etiket, metin) = context {
  let bulunan = query(hedef-etiket)
  assert(bulunan.len() == 1,
    message: "bkz: hedef bulunamadı ya da birden çok: " + str(hedef-etiket))
  // "s." ("p.") ile sayfa numarası satır sonunda ayrılmaz (~).
  link(hedef-etiket, text(fill: renk.vurgu)[#metin, #_e("sayfa")~#_sayfa-no(bulunan.first().location())])
}

// Başlığıyla ("bkz. 4.4, “…”") ya da Markdown'daki çapa yorumuyla gönderilen paragrafın, maddenin
// ya da kutunun başındaki görünmez hedef.
#let konu(ad) = [#metadata(ad) #label(ad)]

// Yöntem kılavuzu göndermesi: "Yöntem kılavuzu, §2.6", GitHub adresine tıklanır. Çapasız
// göndermede (`bolum: none`) yalnızca "Yöntem kılavuzu" yazar.
#let yontem(bolum, url) = link(url, text(fill: renk.vurgu,
  if bolum == none [#_e("yontem")] else [#_e("yontem"), §#bolum]))

// ---- Bloklar ----

#let simge(tur) = {
  let boyut = 9pt
  if tur == "not" {
    circle(radius: boyut / 2, stroke: 1pt + renk.bilgi, inset: 0pt,
      align(center + horizon, text(font: sans, weight: "bold", size: 6.5pt, fill: renk.bilgi, "i")))
  } else if tur == "ipucu" {
    // Dört köşeli yıldız
    polygon(fill: renk.basari, stroke: none,
      (4.5pt, 0pt), (5.8pt, 3.2pt), (9pt, 4.5pt), (5.8pt, 5.8pt),
      (4.5pt, 9pt), (3.2pt, 5.8pt), (0pt, 4.5pt), (3.2pt, 3.2pt))
  } else if tur == "onemli" {
    rect(width: boyut, height: boyut, radius: 1.5pt, fill: renk.mor, inset: 0pt,
      align(center + horizon, text(font: sans, weight: "bold", size: 6.5pt, fill: white, "!")))
  } else if tur == "kontrol" {
    // İçinde onay işareti olan kutucuk.
    box(width: boyut, height: boyut, {
      place(rect(width: boyut, height: boyut, radius: 1.5pt, stroke: 1pt + renk.murekkep, fill: white))
      place(curve(stroke: (paint: renk.murekkep, thickness: 1.2pt, cap: "round", join: "round"),
        curve.move((2.2pt, 4.6pt)), curve.line((3.9pt, 6.4pt)), curve.line((6.9pt, 2.6pt))))
    })
  } else {
    box(width: 10pt, height: 9pt, {
      place(polygon(fill: renk.uyari, stroke: none, (5pt, 0pt), (10pt, 9pt), (0pt, 9pt)))
      place(dy: 2.4pt, box(width: 10pt, align(center, text(font: sans, weight: "bold", size: 6pt, fill: white, "!"))))
    })
  }
}

// Uyarı kutusu (`tur`: "not" | "ipucu" | "onemli" | "dikkat" | "kontrol"): simgeli başlık bandı; siyah-beyazda
// çizgi biçimi de türü ayırır. `baslik` verilirse gövdenin üstünde kalın bir satır olur. Kutu bölünmez.
// "kontrol": kontrol listesi; maddeleri `kontrol-maddesi`dir (basılı kutucuklu).
#let kutu(tur, baslik: none, govde) = {
  let ayarlar = (
    "not": (ad: _e("not"), renk: renk.bilgi, zemin: renk.bilgi-zemin, cizgi: (thickness: 0.6pt, dash: "solid")),
    ipucu: (ad: _e("ipucu"), renk: renk.basari, zemin: renk.basari-zemin, cizgi: (thickness: 0.6pt, dash: "dashed")),
    onemli: (ad: _e("onemli"), renk: renk.mor, zemin: renk.mor-zemin, cizgi: (thickness: 1.2pt, dash: "solid")),
    dikkat: (ad: _e("dikkat"), renk: renk.uyari, zemin: renk.uyari-zemin, cizgi: (thickness: 1.6pt, dash: "solid")),
    kontrol: (ad: _e("kontrol"), renk: renk.murekkep, zemin: renk.yuzey, cizgi: (thickness: 0.9pt, dash: "densely-dotted")),
  )
  assert(tur in ayarlar, message: "kutu: bilinmeyen tür: " + str(tur))
  let ayar = ayarlar.at(tur)
  block(
    width: 100%, breakable: false, above: 1.1em, below: 1.1em,
    stroke: (paint: ayar.renk, thickness: ayar.cizgi.thickness, dash: ayar.cizgi.dash),
    radius: 3pt, clip: true, inset: 0pt,
    {
      block(width: 100%, fill: ayar.zemin, inset: (x: 8pt, y: 5pt), below: 0pt, {
        set text(hyphenate: false)
        stack(dir: ltr, spacing: 5pt, box(baseline: 1.5pt, simge(tur)),
          text(font: sans, weight: "semibold", size: 8.5pt, fill: ayar.renk, _buyuk(ayar.ad)))
      })
      block(width: 100%, inset: (x: 10pt, top: 7pt, bottom: 8pt), above: 0pt, {
        if baslik != none {
          block(below: 0.7em, text(font: sans, weight: "semibold", size: 9.8pt, fill: renk.murekkep,
            hyphenate: false, baslik))
        }
        govde
      })
    },
  )
}

// Şekil kartı; alt yazı "Şekil 4.1 — Adım 2: Bilgiler ekranı". `yol` depo köküne göre mutlak
// (/docs/kullanim-kilavuzu/gorseller/…). `genis: false` tek satırlık görüntüler içindir (%64);
// `genis` bir oransa (ör. 52%) kart metin genişliğinin o kadarıdır.
#let _sekil-orani(genis) = if type(genis) == ratio { genis } else if genis { 100% } else { 64% }
#let _sekil-payi = 7pt
// Görselin baskıdaki genişliği: kart eksi iki yandaki iç pay. Görsel üreticisi işaret dairelerinin
// boyunu bundan hesaplar (typst-derle.ts, sekilBaskiGenisligi).
#let sekil-gorsel-genisligi(genis) = sayfa-duzeni.metin-genisligi * _sekil-orani(genis) - 2 * _sekil-payi
// `alt-metni`: Markdown'daki görsel alt metni; PDF'te görselin alternatif metni olur.
#let _sekil-karti(yol, no, alt, genis, degistirilmis, alt-metni) = block(
  width: 100%, breakable: false, above: 1.2em, below: 1.2em,
  align(center, block(
    width: _sekil-orani(genis), stroke: 0.5pt + renk.cizgi-koyu, radius: 5pt, inset: _sekil-payi, fill: white,
    {
      block(radius: 2pt, clip: true, stroke: 0.4pt + renk.cizgi, below: 6pt, width: 100%,
        image(yol, width: 100%, alt: alt-metni))
      set par(justify: false)
      set text(font: sans, size: 7.8pt, fill: renk.murekkep-2, hyphenate: false)
      align(center)[
        #text(weight: "semibold", fill: renk.murekkep)[#_e("sekil") #no] — #alt
      ]
      // "Değiştirilmiş örnek dosya" rozeti her zaman alt yazının altında, kendi satırında.
      if degistirilmis {
        block(above: 4pt, width: 100%, align(center, box(fill: renk.uyari-zemin, radius: 2pt,
          inset: (x: 3pt, y: 1.5pt), outset: (y: 1pt),
          text(size: 6.8pt, weight: "medium", fill: renk.uyari, _e("degistirilmis")))))
      }
    },
  )),
)

// Şekil ve işaret açıklamaları (`aciklama`: şeklin hemen ardından gelen ①… paragrafları/maddeleri).
// Yerleşim kuralı: şekil kalan alana sığmıyorsa ve onu sonraki sayfaya itmek metin alanının üçte
// birinden büyük bir boşluk bırakacaksa, şekil açıklamalarıyla birlikte sonraki sayfanın üstüne
// kayan öğe olur; boşluğu sonraki metin doldurur. Önceki bir şekil henüz yerleşmemişse (sonraki
// sayfada bekliyorsa) bu şekil de kayar; böylece şekil numaralarının sırası bozulmaz. Açıklamalar
// her durumda kendi şeklinin ardında kalır.
// Konum şeklin önüne bırakılan işaretten (<sekil-oncesi>) okunur: bağlamın kendi konumu, sığmayan
// kart sonraki sayfaya geçince oranın başı olurdu.
// Karar `_sekil-kayar`dadır. Kararın dayandığı ölçüler <sekil-karar> olarak bırakılır: yerleşim durulmazsa
// typst-derle.ts kararı son yerleşimin konumlarıyla yeniden verir; değişen karar, kararsızlığın yeridir.
#let _sekil-kayar(konum, kart-boyu, birim-boyu, onceki-bekliyor) = {
  let kalan = sayfa-duzeni.metin-alti - konum.y
  let bosluk-buyuk = kart-boyu > kalan and kalan > sayfa-duzeni.metin-yuksekligi / 3
  (onceki-bekliyor or bosluk-buyuk) and birim-boyu < sayfa-duzeni.metin-yuksekligi * 0.9
}
#let _sekil-yerlesimi(yol, no, alt, genis, degistirilmis, alt-metni, aciklama) = context {
  let kart = _sekil-karti(yol, no, alt, genis, degistirilmis, alt-metni)
  let konum = query(selector(<sekil-oncesi>).before(here())).last().location().position()
  // İşaret kartın üst aralığının altındadır (sekil, `v(1.2em, weak: true)`): kartın gereksindiği yer yalnızca boyudur.
  let kart-boyu = measure(block(width: sayfa-duzeni.metin-genisligi, kart)).height
  let birim-boyu = measure(block(width: sayfa-duzeni.metin-genisligi, { kart; aciklama })).height
  let bekleyen = query(selector(<sekil-kayan>).before(here()))
  let onceki-bekliyor = bekleyen.len() > 0 and bekleyen.last().location().page() > konum.page
  // Tanı: `--input sekil-sabit=<no>:<true|false>` o şeklin kararını sabitler (typst-derle.ts, yer doğrulaması).
  // Olağan derlemede bu girdi yoktur.
  let sabit = sys.inputs.at("sekil-sabit", default: none)
  let kayar = if sabit == no + ":true" { true } else if sabit == no + ":false" { false } else {
    _sekil-kayar(konum, kart-boyu, birim-boyu, onceki-bekliyor)
  }
  place([#metadata((no: no, kart-boyu: kart-boyu, birim-boyu: birim-boyu, kayar: kayar)) <sekil-karar>])
  if kayar {
    place(top, float: true, clearance: 1.2em, block(width: 100%, {
      [#metadata(no) <sekil-kayan>]
      kart
      aciklama
    }))
  } else {
    kart
    aciklama
  }
}
// Paragraf `genislik`te, kendi yazı tipiyle dizildiğinde en çok iki satır mı? Ölçülen yükseklik üç
// satırınkiyle karşılaştırılır; yarım satırlık pay, satır yüksekliğindeki küçük farkları (kod, etiket) karşılar.
// Bağlam ister.
#let _en-cok-iki-satir(paragraf, genislik) = {
  let boy(icerik) = measure(block(width: genislik, icerik)).height
  boy(paragraf) < boy[X\ X\ X] - boy[X] / 2
}
// `giris`: görselden hemen önceki paragraf; `iki-nokta`: "…:" ile bitiyor (on-cumle). Giriş en çok iki
// satırsa görselle bölünmez bir blok olur; alt bölüm başlığı da bu bloğa yapışık olduğundan (sticky) üçü
// birlikte sonraki sayfaya geçer. Böyle bir görsel kayan öğe olmaz (başlığından koparırdı): önünde bekleyen
// kayan görsel varsa önce o yerleşir (flush). Daha uzun giriş sıradan paragraf gibi dizilir ve bölünebilir.
// Aralıklar iki durumda da aynıdır.
// Giriş, görselin dizildiği kabın genişliğinde ölçülür (liste maddesinde, kutuda daha dar): kabın genişliği
// akışta yer kaplamayan bir `layout` ile <sekil-genislik> olarak bırakılır. Giriş ve görsel birlikte bir
// sayfaya sığmıyorsa (metin alanının %90'ı; kayan şekildeki sınırla aynı) bağlanmaz: bağlansa blok hiçbir
// sayfaya sığmaz, başlık önceki sayfada yalnız kalırdı. O zaman giriş sıradan paragraf olur, başlık ona yapışır.
#let sekil(yol, no, alt, genis: true, degistirilmis: false, alt-metni: none, giris: none, iki-nokta: false, aciklama: none) = {
  let ayri = {
    // İşaret kartın üst aralığının (1,2em) altına konur: zayıf aralık kartınkiyle birleşir (şekil yerinde
    // kalınca kartın üstü işaretin yeridir), şekil kayınca da aynı yerde kalır. Böylece `kart-boyu` aralığı
    // iki kez saymaz ve karar şeklin kendi durumuna (yerinde ya da kayan) bağlı olmaz; eskiden aralık yerinde
    // kalan şekilde iki kez sayılıyor, sığma sınırındaki 13 puntoluk pencerede yerleşim gidip geliyordu.
    v(1.2em, weak: true)
    // place: işaret akışta yer kaplamaz ve sonraki karta bağlanmaz.
    place([#metadata(no) <sekil-oncesi>])
    _sekil-yerlesimi(yol, no, alt, genis, degistirilmis, alt-metni, aciklama)
  }
  if giris == none { return ayri }
  place(layout(boyut => [#metadata(boyut.width) <sekil-genislik>]))
  context {
    let olculen = query(selector(<sekil-genislik>).before(here()))
    let genislik = if olculen.len() == 0 { sayfa-duzeni.metin-genisligi } else { olculen.last().value }
    let bagli = {
      par(giris)
      _sekil-karti(yol, no, alt, genis, degistirilmis, alt-metni)
    }
    let sigar = measure(block(width: genislik, bagli)).height < sayfa-duzeni.metin-yuksekligi * 0.9
    if sigar and _en-cok-iki-satir(giris, genislik) {
      place.flush()
      block(width: 100%, breakable: false, above: if iki-nokta { paragraf-araligi } else { auto }, below: 1.2em, bagli)
      aciklama
    } else {
      if iki-nokta { on-cumle(giris) } else { par(giris) }
      ayri
    }
  }
}

// Vurgu çubuğu: içindekiler, kısım ve bölüm açılışlarında başlığın altında.
#let _cubuk() = rect(width: 28mm, height: 3pt, fill: renk.vurgu, radius: 1.5pt)

// Alt bölüm başlığı: numara sol kenar boşluğunda, başlık metin hizasında.
#let altbolum(no, ad) = {
  _baslik("alt", no, ad)
  _hedef(no)
  block(above: 1.6em, below: 0.8em, sticky: true, {
    set par(justify: false)
    set text(hyphenate: false)
    _yer-imi(3, no + " " + ad)
    place(dx: -16mm, text(font: sans, weight: "semibold", size: 12pt, fill: renk.vurgu, no))
    text(font: sans, weight: "semibold", size: 12pt, fill: renk.murekkep, ad)
  })
}

// Bölüm ya da ek açılışı (yeni sayfada): üstte etiket ("BÖLÜM 4 · ADIM 2", ekte "EK A"), iri başlık,
// altında kısa vurgu çubuğu ve sol kenar boşluğunda dikey numara şeridi. `no: none` numarasız
// bölüm içindir (ör. Hızlı başlangıç): yeni sayfa açmaz, girişin ardından aynı sayfada orta boy bir
// başlıkla başlar; şerit ve "Bölüm" etiketi çıkmaz. İçindekilere yine bölüm olarak girer.
#let _bolum-sayfada(ad) = {
  _baslik("bolum", none, ad)
  block(above: 9mm, below: 5mm, sticky: true, {
    set par(justify: false)
    set text(hyphenate: false)
    _yer-imi(2, ad)
    text(font: sans, weight: "bold", size: 17pt, fill: renk.murekkep, ad)
    v(1mm)
    _cubuk()
  })
}
// Bölüm açılışındaki iri başlık: metin genişliğine sığmazsa iki satıra dengeli kırılır. Kırılma yeri, uzun
// satırı en kısa yapan sözcük arasıdır; bir satır bağlaçla ("ve", "ile", "veya", "ya da"nın "ya"sı) bitmez
// ("Sık sorulan sorular / ve sorun giderme", "…ve sorun / giderme" değil; proje sahibinin kuralı). İki
// satıra dengeli sığmıyorsa olağan kırılma kalır; bağlaç orada da satır sonunda kalmaz.
// İçindekiler, kısım sayfası ve üst bilgi başlığı kendi yerlerinde olduğu gibi (tek satır) yazar. Bağlam ister.
#let _dengeli-baslik(ad, bicim) = {
  let genislik(s) = measure(bicim(s)).width
  let sinir = sayfa-duzeni.metin-genisligi
  if genislik(ad) <= sinir { return bicim(ad) }
  let sozler = ad.split(" ")
  let baglaclar = _e("baglaclar")
  let en-iyi = none
  for i in range(1, sozler.len()) {
    if sozler.at(i - 1) in baglaclar { continue }
    let (bir, iki) = (sozler.slice(0, i).join(" "), sozler.slice(i).join(" "))
    let uzun = calc.max(genislik(bir), genislik(iki))
    if uzun <= sinir and (en-iyi == none or uzun < en-iyi.uzun) { en-iyi = (uzun: uzun, bir: bir, iki: iki) }
  }
  // İki satıra dengeli sığmıyorsa olağan kırılma; bağlaç orada da satır sonunda kalmasın diye sonraki
  // sözcüğe bölünmez boşlukla bağlanır.
  let bagli = range(sozler.len()).map(i => sozler.at(i) + if i == sozler.len() - 1 { "" } else if sozler.at(i) in baglaclar { "\u{a0}" } else { " " }).join()
  if en-iyi == none { bicim(bagli) } else { bicim(en-iyi.bir + "\n" + en-iyi.iki) }
}

#let bolum(no, ad, ust: none) = {
  if no == none { return _bolum-sayfada(ad) }
  pagebreak(weak: true)
  set par(justify: false)
  set text(hyphenate: false)
  let no-metin = if no == none { none } else { str(no) }
  [#metadata("acilis") <acilis>]
  _baslik("bolum", no-metin, ad)
  _hedef(no-metin)
  _yer-imi(2, if no-metin == none { ad } else { no-metin + ". " + ad })
  v(6mm)
  let etiket-metni = if no-metin == none {
    ust
  } else {
    let ek = no-metin.match(regex("^[A-Z]$")) != none
    (if ek { _e("ek") } else { _e("bolum") }) + " " + no-metin + if ust != none { " · " + ust } else { "" }
  }
  if no-metin != none {
    place(dx: -18mm, dy: -2mm, rect(width: 10mm, height: 34mm, fill: renk.vurgu, radius: (right: 2pt),
      align(center + bottom, pad(bottom: 3mm, text(font: sans, weight: "bold", size: 20pt, fill: white, no-metin)))))
  }
  if etiket-metni != none {
    text(font: sans, weight: "semibold", size: 8.5pt, tracking: 1.6pt, fill: renk.vurgu, _buyuk(etiket-metni))
    v(2mm)
  }
  context _dengeli-baslik(ad, s => text(font: sans, weight: "bold", size: 26pt, fill: renk.murekkep,
    s.split("\n").join(linebreak())))
  v(1mm)
  _cubuk()
  v(5mm)
}

// ---- İçindekiler ----

#let _noktalar(boyut) = box(width: 1fr, repeat(text(fill: renk.cizgi-koyu, size: boyut, " . ")))

#let _toc-kisim(no, ad, sayfa) = block(above: 1.3em, below: 0.6em, breakable: false, sticky: true,
  grid(columns: (11mm, 1fr, auto), align: horizon,
    box(width: 9mm, height: 7mm, fill: renk.vurgu, radius: 2pt,
      align(center + horizon, text(font: sans, weight: "bold", size: 9pt, fill: white, no))),
    box(width: 100%, height: 7mm, fill: renk.vurgu-acik, inset: (x: 8pt),
      align(horizon, text(font: sans, weight: "semibold", size: 10pt, fill: renk.bilgi, ad))),
    box(height: 7mm, fill: renk.vurgu-acik, inset: (x: 8pt), radius: (right: 2pt),
      align(horizon, text(font: sans, weight: "semibold", size: 10pt, fill: renk.bilgi, sayfa))),
  ))
#let _toc-bolum(no, ad, sayfa) = block(above: 0.55em, below: 0.55em,
  grid(columns: (11mm, 1fr), text(font: sans, weight: "semibold", size: 10pt, fill: renk.vurgu, no),
    { set text(font: sans, weight: "medium", size: 10pt); ad; _noktalar(10pt); sayfa }))
// Alt bölümler: Inter, küçük ve gri.
#let _toc-alt(no, ad, sayfa) = block(above: 0.4em, below: 0.4em,
  grid(columns: (11mm, 9mm, 1fr), [], text(font: sans, size: 8.4pt, fill: renk.murekkep-2, no),
    { set text(font: sans, size: 8.6pt, fill: renk.murekkep-2); ad; _noktalar(8pt); sayfa }))

// Bir <baslik> girdisini tıklanabilir içindekiler satırı olarak yazar.
#let _toc-satir(m) = {
  let d = m.value
  let no = if d.no == none { "" } else { d.no }
  let sayfa = _sayfa-no(m.location())
  let satir = if d.tur == "kisim" { _toc-kisim(no, d.ad, sayfa) } else if d.tur == "bolum" {
    _toc-bolum(no, d.ad, sayfa)
  } else { _toc-alt(no, d.ad, sayfa) }
  link(m.location(), satir)
}

// İçindekiler sayfası (ön kısım, Roma rakamıyla numaralı). Gövde sayfaları bundan sonra 1'den sayılır.
#let icindekiler() = {
  page(header: none, numbering: "i",
    footer: context align(center, text(font: sans, size: 7.8pt, fill: renk.murekkep-2, counter(page).display("i"))),
    {
      set text(hyphenate: false)
      v(10mm)
      text(font: sans, weight: "bold", size: 26pt, fill: renk.murekkep, _e("icindekiler"))
      v(1mm)
      _cubuk()
      v(6mm)
      context for m in query(<baslik>) { _toc-satir(m) }
    })
  counter(page).update(1)
}

// ---- Kapak ve künye ----

#let kapak(surum, tarih) = page(margin: 0pt, header: none, footer: none, numbering: none, {
  set text(hyphenate: false)
  place(top + left, rect(width: 100%, height: 4pt, fill: renk.vurgu))
  // Terazi kolunda aynı düzende iki grup: biri dolu, biri halka noktalar.
  place(top + left, block(width: 210mm, height: 297mm, {
    let cx = 105mm
    let cy = 150mm
    place(dx: cx - 62mm, dy: cy, line(length: 124mm, stroke: 1.6pt + renk.murekkep))
    place(dx: cx - 7mm, dy: cy + 0.8pt, polygon(fill: renk.vurgu, (7mm, 0mm), (14mm, 12mm), (0mm, 12mm)))
    let nokta(x, y, dolu) = place(dx: x, dy: y, circle(radius: 3.6mm,
      fill: if dolu { renk.vurgu } else { white },
      stroke: if dolu { none } else { 1.4pt + renk.vurgu }))
    let duzen = ((0, 0), (8.5, 0), (17, 0), (4.25, -7.4), (12.75, -7.4), (8.5, -14.8))
    for (x, y) in duzen {
      nokta(cx - 56mm + x * 1mm, cy - 8mm + y * 1mm, true)
      nokta(cx + 31mm + x * 1mm, cy - 8mm + y * 1mm, false)
    }
  }))
  // Kapak metni iç sayfaların metin bloğuyla aynı sol kenardan başlar.
  let sol = sayfa-duzeni.kenar.left
  place(top + left, dx: sol, dy: 46mm, {
    text(font: sans, weight: "semibold", size: 10pt, tracking: 2pt, fill: renk.vurgu, _buyuk(_e("kapak")))
    v(4mm)
    text(font: sans, weight: "bold", size: 54pt, fill: renk.murekkep, "Equiset")
  })
  place(bottom + left, dx: sol, dy: -24mm, {
    line(length: sayfa-duzeni.metin-genisligi, stroke: 0.5pt + renk.cizgi-koyu)
    v(4mm)
    grid(columns: (sayfa-duzeni.metin-genisligi / 2, sayfa-duzeni.metin-genisligi / 2),
      text(font: sans, weight: "semibold", size: 9pt, fill: renk.murekkep, _e("surum") + " " + surum),
      align(right, text(font: sans, size: 9pt, fill: renk.murekkep-2, tarih)))
  })
})

// Künye: kapağın arkası; sayfanın altında kısa, olgusal bilgiler, en altta telif ve lisans cümlesi.
#let kunye(surum, tarih, baski, depo, yontem-url, lisans) = page(header: none, footer: none, numbering: none, {
  v(1fr)
  set par(justify: false, spacing: 0.6em)
  set text(font: sans, size: 8pt, fill: renk.murekkep-2, hyphenate: false)
  let satir(ad, deger) = grid(columns: (32mm, 1fr), column-gutter: 3mm,
    text(weight: "medium", fill: renk.murekkep, ad), deger)
  text(weight: "semibold", size: 9pt, fill: renk.murekkep, _e("belge"))
  v(2mm)
  satir(_e("surum"), surum)
  satir(_e("tarih"), tarih)
  satir(_e("baski"), baski)
  satir(_e("depo"), link(depo, text(fill: renk.vurgu, depo)))
  satir(_e("yontem"), link(yontem-url, text(fill: renk.vurgu, yontem-url)))
  satir(_e("yazitipleri"), _e("yazitipi-satiri"))
  v(2mm)
  lisans
})

// Giriş: Markdown'da ilk bölümden önceki metin (kılavuzun başlığı ve giriş paragrafları).
// İçindekilerden sonraki ilk gövde sayfasını açar (üst bilgisiz, sayfa numarası altta); numarasız
// bölüm (Hızlı başlangıç) aynı sayfada ardından gelir. Girişin kendisi içindekilere girmez.
#let giris(baslik, govde) = {
  pagebreak(weak: true)
  [#metadata("acilis") <acilis>]
  {
    set par(justify: false)
    set text(hyphenate: false)
    v(6mm)
    text(font: sans, weight: "bold", size: 26pt, fill: renk.murekkep, baslik)
    v(1mm)
    _cubuk()
    v(6mm)
  }
  govde
}

// ---- Tablo ----

// Gövde tablosu: yalnızca yatay çizgiler; başlık satırı Inter. `genislikler`: sütun genişlikleri.
#let tablo(genislikler, basliklar, ..hucreler) = block(width: 100%, above: 1.2em, below: 1.2em, {
  set par(justify: false)
  let satir-sayisi = calc.ceil(hucreler.pos().len() / genislikler.len()) + 1
  table(
    columns: genislikler, inset: (x: 5pt, y: 5pt), align: left + top,
    stroke: (_, y) => (
      top: if y == 0 { 0.8pt + renk.murekkep } else if y == 1 { 0.5pt + renk.murekkep } else { 0.4pt + renk.cizgi },
      bottom: if y == satir-sayisi - 1 { 0.8pt + renk.murekkep } else { none },
    ),
    table.header(..basliklar.map(b => text(font: sans, weight: "semibold", size: 8.6pt, hyphenate: false, b))),
    ..hucreler.pos().map(h => text(size: 9.8pt, h)),
  )
})

// ---- Kısım açılışı ----

// Kısım açılış sayfası: büyük Roma rakamı, ad, tanıtım cümlesi (`none` olabilir) ve bu kısmın
// bölümlerini gerçek sayfa numaralarıyla veren küçük içindekiler.
#let kisim(no, ad, tanitim) = page(header: none, footer: none, {
  set par(justify: false)
  set text(hyphenate: false)
  _baslik("kisim", no, ad)
  // Ekler bir kısım değildir: "KISIM" etiketi çıkmaz, yer imi yalnızca adıdır.
  let ekler = no == _e("ekler-no")
  _yer-imi(1, if ekler { ad } else { _e("kisim") + " " + no + ". " + ad })
  place(top + right, dx: 22mm, dy: -26mm, rect(width: 74mm, height: 297mm, fill: renk.yuzey))
  place(top + right, dx: 6mm, {
    for (x, y) in ((0, 0), (6, 0), (12, 0), (3, -5.2), (9, -5.2), (6, -10.4)) {
      place(dx: x * 1mm - 18mm, dy: 18mm + y * 1mm, circle(radius: 2.2mm, fill: renk.vurgu))
    }
  })
  v(20mm)
  text(font: serif, weight: "bold", size: 120pt, fill: renk.vurgu, no)
  v(-4mm)
  if not ekler {
    text(font: sans, weight: "semibold", size: 9pt, tracking: 2pt, fill: renk.murekkep-2, _buyuk(_e("kisim")))
    v(1mm)
  }
  // Ad sağdaki gri şeride taşmasın: beyaz alanda kalır, gerekirse satır kırılır (heceleme kapalı).
  block(width: 100mm, {
    set par(leading: 0.3em)
    text(font: sans, weight: "bold", size: 30pt, fill: renk.murekkep, ad)
  })
  v(1mm)
  _cubuk()
  if tanitim != none {
    v(5mm)
    // Dizgi olarak gelen cümlede düz kesme işareti dizgide tipografik kesmeye (’) döner.
    let cumle = if type(tanitim) == str { tanitim.replace("'", "’") } else { tanitim }
    block(width: 100mm, text(size: 11pt, fill: renk.murekkep-2, style: "italic", cumle))
  }
  v(1fr)
  block(width: 100mm, context {
    // Bu kısımdan sonraki ilk kısma kadar olan bölümler ve alt bölümler.
    let sonrakiler = query(selector(<baslik>).after(here()))
    let bolum-satiri(m) = block(above: 0.9em, below: 0.35em, grid(columns: (10mm, 1fr),
      text(font: sans, weight: "semibold", size: 10pt, fill: renk.vurgu, if m.value.no == none { "" } else { m.value.no }),
      { set text(font: sans, weight: "semibold", size: 10pt, fill: renk.murekkep); m.value.ad; _noktalar(9pt); _sayfa-no(m.location()) }))
    let alt-satiri(m) = block(above: 0.3em, below: 0.3em, grid(columns: (10mm, 1fr),
      text(font: sans, size: 8.2pt, fill: renk.murekkep-2, m.value.no),
      { set text(font: sans, size: 8.4pt, fill: renk.murekkep-2); m.value.ad; _noktalar(8pt); _sayfa-no(m.location()) }))
    for m in sonrakiler {
      if m.value.tur == "kisim" { break }
      link(m.location(), if m.value.tur == "bolum" { bolum-satiri(m) } else { alt-satiri(m) })
    }
  })
  v(14mm)
})

// ---- SSS ve sözlük ----

#let sss-grup(ad) = block(above: 1.4em, below: 0.6em, sticky: true,
  stack(dir: ltr, spacing: 6pt, box(width: 3pt, height: 10pt, fill: renk.vurgu, radius: 1pt),
    text(font: sans, weight: "semibold", size: 8.5pt, tracking: 1.2pt, fill: renk.murekkep-2,
      hyphenate: false, _buyuk(ad))))

#let soru(s, cevap) = block(above: 0.9em, below: 0.9em, breakable: false, {
  grid(columns: (7mm, 1fr),
    text(font: sans, weight: "bold", size: 10pt, fill: renk.vurgu, _e("soru")),
    text(font: sans, weight: "semibold", size: 9.8pt, fill: renk.murekkep, hyphenate: false, s))
  v(0.3em)
  grid(columns: (7mm, 1fr), [], cevap)
})

// Sözlük: `terimler` (terim, tanım) çiftleri; iki sütun, ilk yarı solda. Tanım metinse ilk harfi
// dizgide büyütülür (Markdown'daki metin değişmez). Dar sütunlarda tanımlar sola yaslı ve
// hecelemesiz dizilir (iki yana yaslama ve heceleme dar sütunda çirkin kırılmalar verir).
#let sozluk(terimler) = {
  let terim((t, d)) = block(above: 0.7em, below: 0.7em, breakable: false, {
    set par(justify: false)
    set text(hyphenate: false)
    text(font: sans, weight: "semibold", size: 9.4pt, fill: renk.murekkep, t)
    linebreak()
    text(size: 10pt, if type(d) == str { ilk-buyuk(d, dil: derleme-dili) } else { d })
  })
  let yari = calc.ceil(terimler.len() / 2)
  set par(justify: false)
  grid(columns: (1fr, 1fr), column-gutter: 9mm,
    terimler.slice(0, yari).map(terim).join(),
    terimler.slice(yari).map(terim).join(),
  )
}

// ---- Belge ayarı ----

// `tarih`: PDF'in belge tarihi; typst.ts'teki BASKI_TARIHI'den gelir. Verilmezse tarih yazılmaz (saat okunmaz).
// `dil`: gövdenin dili (typst.ts yazar); derlemenin diliyle (`--input dil=…`) aynı olmalı.
#let kilavuz(tarih: none, dil: "tr", govde) = {
  assert(dil == derleme-dili,
    message: "kılavuz: gövdenin dili (" + dil + ") derlemenin diliyle (" + derleme-dili + ") aynı değil; typst'e --input dil=" + dil + " verin")
  set document(title: _e("belge"), author: "Equiset", date: tarih)
  // Heceleme kuralı öğe türüne göre: gövde paragrafı ve madde metninde açık (buradaki varsayılan);
  // başlık, kısım tanıtımı, şekil alt yazısı, kutu başlığı, içindekiler, üst/alt bilgi, kapak, künye,
  // SSS soru ve grup adları ile sözlük terim ve tanımlarında ilgili işlev kapatır (sablon.test.ts denetler).
  set text(font: serif, size: 10.8pt, lang: dil, fill: renk.murekkep, hyphenate: true)
  set par(justify: true, leading: 0.62em, spacing: paragraf-araligi)
  set list(marker: text(fill: renk.vurgu, "•"), indent: 2pt, body-indent: 6pt)
  show strong: set text(font: sans, weight: "semibold", size: 0.92em)
  set page(
    paper: "a4",
    margin: sayfa-duzeni.kenar,
    header: context {
      let p = here().page()
      let acilis = query(<acilis>).any(m => m.location().page() == p)
      // Bölüm ve alt bölümler: sayfada başlayan varsa onun adı, yoksa öncekilerin sonuncusu.
      let basliklar = query(<baslik>).filter(m => m.value.tur != "kisim")
      let bu-sayfada = basliklar.filter(m => m.location().page() == p)
      let onceki = basliklar.filter(m => m.location().page() < p)
      let secilen = if bu-sayfada.len() > 0 { bu-sayfada.first() } else if onceki.len() > 0 { onceki.last() } else { none }
      if secilen != none and not acilis {
        let d = secilen.value
        let ad = if d.no == none { d.ad } else { d.no + "  " + d.ad }
        set text(font: sans, size: 7.8pt, fill: renk.murekkep-2, hyphenate: false)
        grid(columns: (1fr, auto), ad, text(weight: "semibold", fill: renk.murekkep, str(counter(page).get().first())))
        v(-6pt)
        line(length: 100%, stroke: 0.4pt + renk.cizgi-koyu)
      }
    },
    footer: context {
      let p = here().page()
      if query(<acilis>).any(m => m.location().page() == p) {
        align(center, text(font: sans, size: 7.8pt, fill: renk.murekkep-2, str(counter(page).get().first())))
      }
    },
  )
  govde
}
