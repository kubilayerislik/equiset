//! Karar 2: tabaka kontenjanları (tasarım §5.5). Paylaştırma yalnızca tamsayı aritmetiğidir.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::encode::{Duzey, EncodedMatrix};
use crate::error::CoreError;
use crate::metin::{Dil, Metinler};
use crate::rng::{Akis, aralikli, uretec};
use crate::uyari::Uyari;

/// Çok sütunlu tabaka etiketinde düzeylerin ayırıcısı (iki dilde aynı).
pub const ETIKET_AYIRICI: &str = " × ";

/// Bir tabakanın etiketi (spec §4.3): yapı taşır, metni yazan ya da gösteren dil kurar.
///
/// JSON: `"tum"`, `"kucuk"`, `{"kucuk_arti": [düzeyler]}`, `{"degerler": [düzeyler]}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum TabakaEtiketi {
    /// Tek tabaka: bütün katılımcılar.
    Tum,
    /// Az kişili seçeneklerin kendi aralarında birleştiği tabaka.
    Kucuk,
    /// Az kişili seçeneklerin katıldığı tabaka; katılınan tabakanın düzeyleri (tabaka
    /// sütunlarının sırasıyla).
    KucukArti(Vec<Duzey>),
    /// Özgün tabaka: tabaka sütunlarının sırasıyla düzeyleri.
    Degerler(Vec<Duzey>),
}

impl TabakaEtiketi {
    /// Etiketin verilen dildeki metni.
    pub fn goster(&self, dil: Dil) -> String {
        self.metinle(dil.metinler())
    }

    /// Etiketin verilen metin kümesindeki metni.
    pub fn metinle(&self, m: &Metinler) -> String {
        let birlestir = |v: &[Duzey]| {
            v.iter()
                .map(|d| d.metinle(m))
                .collect::<Vec<_>>()
                .join(ETIKET_AYIRICI)
        };
        match self {
            TabakaEtiketi::Tum => m.deger.tum_katilimcilar.to_string(),
            TabakaEtiketi::Kucuk => m.deger.az_kisili.to_string(),
            TabakaEtiketi::KucukArti(v) => (m.deger.az_kisili_arti)(&birlestir(v)),
            TabakaEtiketi::Degerler(v) => birlestir(v),
        }
    }

    /// Sürüm 1–2 dosyalarındaki etiket metni (Türkçe). Bölme `ETIKET_AYIRICI` ile yapılır;
    /// düzeyin kendisinde ayırıcı geçiyorsa parçalara ayrılır (görünen metin aynı kalır).
    pub(crate) fn eski_metinden(s: &str) -> TabakaEtiketi {
        let tr = &crate::metin::TR.deger;
        let duzeyler = |s: &str| {
            s.split(ETIKET_AYIRICI)
                .map(Duzey::eski_metinden)
                .collect::<Vec<_>>()
        };
        let arti = (tr.az_kisili_arti)("");
        if s == tr.tum_katilimcilar {
            TabakaEtiketi::Tum
        } else if s == tr.az_kisili {
            TabakaEtiketi::Kucuk
        } else if let Some(kalan) = s.strip_prefix(arti.as_str()) {
            TabakaEtiketi::KucukArti(duzeyler(kalan))
        } else {
            TabakaEtiketi::Degerler(duzeyler(s))
        }
    }
}

/// Tabaka kontenjan planı.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrataPlan {
    /// İç sıra = vektör sırası.
    pub tabakalar: Vec<Tabaka>,
    pub birlesmeler: Vec<Birlesme>,
    /// false: tabaka sütunu yok ya da tek tabaka kaldı.
    pub etkin: bool,
    /// Kullanıcı en az bir tabaka sütunu seçti mi? (`istendi && !etkin`: tabakalama devre dışı kaldı.)
    pub istendi: bool,
}

/// Bir tabaka ve kontenjanları.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tabaka {
    pub etiket: TabakaEtiketi,
    /// İçerdiği özgün düzey bileşimleri (`strata_keys` biçiminde), özgün sırayla.
    pub ozgun: Vec<Vec<u32>>,
    /// `EncodedMatrix::persons` içindeki konumlar, dosya sırasıyla.
    pub uyeler: Vec<u32>,
    pub n_s: u32,
    pub m_s: u32,
    pub n_t: u32,
    pub n_c: u32,
}

/// Özgün tabakalardan hedef tabakaya bir birleştirme. Kimlik etiketten bağımsızdır.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Birlesme {
    /// Birleşen özgün tabakaların düzey dizini demetleri (`strata_keys` biçiminde), özgün sırayla.
    pub kaynak: Vec<Vec<u32>>,
    /// Hedef tabakanın `StrataPlan::tabakalar` içindeki sıra numarası (son plan).
    pub hedef: u32,
    /// Yalnızca görüntü için.
    pub kaynak_etiketler: Vec<TabakaEtiketi>,
    /// Yalnızca görüntü için (son plandaki etiket).
    pub hedef_etiket: TabakaEtiketi,
}

/// Çalışma sırasında bir (özgün ya da birleşik) tabaka.
struct Grup {
    ozgun: Vec<usize>,
    etiket: TabakaEtiketi,
    n_s: u64,
    oncelik: usize,
}

/// En büyük kalan yöntemi: `toplam · w[i] / payda`, artanlar kalanı büyüğe, eşitlikte önceliği küçüğe.
fn en_buyuk_kalan(toplam: u64, w: &[u64], payda: u64, oncelik: &[usize]) -> Vec<u64> {
    let t = u128::from(toplam);
    let d = u128::from(payda);
    let mut taban: Vec<u64> = Vec::with_capacity(w.len());
    let mut kalan: Vec<u128> = Vec::with_capacity(w.len());
    for &x in w {
        let c = t * u128::from(x);
        taban.push((c / d) as u64);
        kalan.push(c % d);
    }
    let kullanilan: u64 = taban.iter().sum();
    let artan = toplam.saturating_sub(kullanilan) as usize;
    let mut sira: Vec<usize> = (0..w.len()).collect();
    sira.sort_by(|&a, &b| {
        kalan[b]
            .cmp(&kalan[a])
            .then(oncelik[a].cmp(&oncelik[b]))
            .then(a.cmp(&b))
    });
    for &i in sira.iter().take(artan) {
        taban[i] += 1;
    }
    taban
}

/// Tabaka kontenjanlarını kurar.
pub fn tabakalari_kur(
    m: &EncodedMatrix,
    n_t: u32,
    n_c: u32,
    tohum: u64,
) -> Result<(StrataPlan, Vec<Uyari>), CoreError> {
    let n = m.persons.len();
    let n32 =
        u32::try_from(n).map_err(|_| CoreError::IcHata("tabakalama: kişi sayısı taştı".into()))?;
    if n_t < 2 || n_c < 2 || u64::from(n_t) + u64::from(n_c) > n as u64 {
        return Err(CoreError::IcHata(
            "tabakalama: grup büyüklükleri geçersiz".into(),
        ));
    }
    if m.strata_keys.len() != n {
        return Err(CoreError::IcHata(
            "tabakalama: tabaka anahtarı sayısı kişi sayısıyla uyuşmuyor".into(),
        ));
    }
    let mm = u64::from(n_t) + u64::from(n_c);

    if m.strata_columns.is_empty() {
        let plan = StrataPlan {
            tabakalar: vec![Tabaka {
                etiket: TabakaEtiketi::Tum,
                ozgun: vec![vec![]],
                uyeler: (0..n32).collect(),
                n_s: n32,
                m_s: mm as u32,
                n_t,
                n_c,
            }],
            birlesmeler: vec![],
            etkin: false,
            istendi: false,
        };
        return Ok((plan, vec![]));
    }

    // Özgün tabakalar: demetlerin sözlük sırası.
    let mut harita: BTreeMap<Vec<u32>, Vec<u32>> = BTreeMap::new();
    for (i, k) in m.strata_keys.iter().enumerate() {
        harita.entry(k.clone()).or_default().push(
            u32::try_from(i)
                .map_err(|_| CoreError::IcHata("tabakalama: kişi sayısı taştı".into()))?,
        );
    }
    let anahtarlar: Vec<Vec<u32>> = harita.keys().cloned().collect();
    let uyeler_o: Vec<Vec<u32>> = harita.into_values().collect();
    let l = anahtarlar.len();

    // Etiketler.
    let mut etiketler: Vec<TabakaEtiketi> = Vec::with_capacity(l);
    for a in &anahtarlar {
        let mut parcalar: Vec<Duzey> = Vec::with_capacity(a.len());
        for (j, &d) in a.iter().enumerate() {
            let kaynak = *m
                .strata_columns
                .get(j)
                .ok_or_else(|| CoreError::IcHata("tabakalama: tabaka sütunu eksik".into()))?;
            let v = m
                .variables
                .iter()
                .find(|v| v.source == kaynak)
                .ok_or_else(|| CoreError::IcHata("tabakalama: tabaka değişkeni yok".into()))?;
            let metin = v
                .levels
                .get(d as usize)
                .ok_or_else(|| CoreError::IcHata("tabakalama: düzey dizini aralık dışı".into()))?;
            parcalar.push(metin.clone());
        }
        etiketler.push(TabakaEtiketi::Degerler(parcalar));
    }

    // Eşitlik önceliği: akış 1, bir kez Fisher–Yates.
    let mut rng = uretec(tohum, Akis::EsitlikBozma);
    let mut perm: Vec<usize> = (0..l).collect();
    for i in (1..l).rev() {
        let j = aralikli(&mut rng, (i + 1) as u64) as usize;
        perm.swap(i, j);
    }
    let mut oncelik_o = vec![0usize; l];
    for (konum, &s) in perm.iter().enumerate() {
        oncelik_o[s] = konum;
    }

    let n_o: Vec<u64> = uyeler_o.iter().map(|u| u.len() as u64).collect();
    let en_az = u128::from(n_t.min(n_c));
    let n_toplam = n as u128;

    let mut isaretli = vec![false; l];
    let mut zorla = false;

    loop {
        let kucuk: Vec<bool> = (0..l)
            .map(|o| isaretli[o] || u128::from(n_o[o]) * en_az < n_toplam)
            .collect();

        let mut gruplar: Vec<Grup> = (0..l)
            .filter(|&o| !kucuk[o])
            .map(|o| Grup {
                ozgun: vec![o],
                etiket: etiketler[o].clone(),
                n_s: n_o[o],
                oncelik: oncelik_o[o],
            })
            .collect();
        let havuz: Vec<usize> = (0..l).filter(|&o| kucuk[o]).collect();
        let mut birlesmeler: Vec<Birlesme> = Vec::new();

        if !havuz.is_empty() {
            let h_n: u64 = havuz.iter().map(|&o| n_o[o]).sum();
            let h_oncelik = havuz.iter().map(|&o| oncelik_o[o]).min().unwrap_or(0);
            let mut h_kaynak: Vec<TabakaEtiketi> =
                havuz.iter().map(|&o| etiketler[o].clone()).collect();
            let mut h_demet: Vec<Vec<u32>> = havuz.iter().map(|&o| anahtarlar[o].clone()).collect();
            let havuz_kucuk = zorla || u128::from(h_n) * en_az < n_toplam;
            if havuz_kucuk && !gruplar.is_empty() {
                let mut en_kucuk = 0;
                for (i, g) in gruplar.iter().enumerate() {
                    let e = &gruplar[en_kucuk];
                    if (g.n_s, g.oncelik) < (e.n_s, e.oncelik) {
                        en_kucuk = i;
                    }
                }
                let g = &mut gruplar[en_kucuk];
                // Havuz dışındaki gruplar bu turda özgün tabakalardır (etiketleri düzeylerdir).
                let TabakaEtiketi::Degerler(katilinan) = &g.etiket else {
                    return Err(CoreError::IcHata(
                        "tabakalama: katılınan tabaka özgün değil".into(),
                    ));
                };
                let hedef = TabakaEtiketi::KucukArti(katilinan.clone());
                h_kaynak.push(g.etiket.clone());
                for &o in &g.ozgun {
                    h_demet.push(anahtarlar[o].clone());
                }
                birlesmeler.push(Birlesme {
                    kaynak: h_demet,
                    hedef: u32::try_from(en_kucuk)
                        .map_err(|_| CoreError::IcHata("tabakalama: tabaka sayısı taştı".into()))?,
                    kaynak_etiketler: h_kaynak,
                    hedef_etiket: hedef.clone(),
                });
                g.ozgun.extend(havuz.iter().copied());
                g.ozgun.sort_unstable();
                g.etiket = hedef;
                g.n_s += h_n;
                g.oncelik = g.oncelik.min(h_oncelik);
            } else {
                birlesmeler.push(Birlesme {
                    kaynak: h_demet,
                    hedef: u32::try_from(gruplar.len())
                        .map_err(|_| CoreError::IcHata("tabakalama: tabaka sayısı taştı".into()))?,
                    kaynak_etiketler: h_kaynak,
                    hedef_etiket: TabakaEtiketi::Kucuk,
                });
                gruplar.push(Grup {
                    ozgun: havuz.clone(),
                    etiket: TabakaEtiketi::Kucuk,
                    n_s: h_n,
                    oncelik: h_oncelik,
                });
            }
        }

        let uyarilar = |b: &[Birlesme]| -> Vec<Uyari> {
            b.iter()
                .map(|x| Uyari::TabakaBirlestirildi {
                    ozgun: x.kaynak_etiketler.clone(),
                    hedef: x.hedef_etiket.clone(),
                })
                .collect()
        };

        let tabaka_kur = |g: &Grup, m_s: u64, t_s: u64, c_s: u64| -> Tabaka {
            let mut uyeler: Vec<u32> = g
                .ozgun
                .iter()
                .flat_map(|&o| uyeler_o[o].iter().copied())
                .collect();
            uyeler.sort_unstable();
            Tabaka {
                etiket: g.etiket.clone(),
                ozgun: g.ozgun.iter().map(|&o| anahtarlar[o].clone()).collect(),
                uyeler,
                n_s: g.n_s as u32,
                m_s: m_s as u32,
                n_t: t_s as u32,
                n_c: c_s as u32,
            }
        };

        if gruplar.len() <= 1 {
            // Çökme: tek tabaka her durumda "Tüm katılımcılar"; birleştirme kayıtları son plana göre.
            for b in &mut birlesmeler {
                b.hedef = 0;
                b.hedef_etiket = TabakaEtiketi::Tum;
            }
            for g in &mut gruplar {
                g.etiket = TabakaEtiketi::Tum;
            }
            let mut u = uyarilar(&birlesmeler);
            u.push(Uyari::TabakalamaKapali);
            let tabakalar = gruplar
                .iter()
                .map(|g| tabaka_kur(g, mm, u64::from(n_t), u64::from(n_c)))
                .collect();
            return Ok((
                StrataPlan {
                    tabakalar,
                    birlesmeler,
                    etkin: false,
                    istendi: true,
                },
                u,
            ));
        }

        let oncelik: Vec<usize> = gruplar.iter().map(|g| g.oncelik).collect();
        let n_s: Vec<u64> = gruplar.iter().map(|g| g.n_s).collect();
        let m_s = en_buyuk_kalan(mm, &n_s, n as u64, &oncelik);
        let t_s = en_buyuk_kalan(u64::from(n_t), &m_s, mm, &oncelik);

        let mut yeni = false;
        let mut ihlal = false;
        for (i, g) in gruplar.iter().enumerate() {
            if t_s[i] == 0 || m_s[i] - t_s[i] == 0 {
                ihlal = true;
                for &o in &g.ozgun {
                    if !isaretli[o] {
                        isaretli[o] = true;
                        yeni = true;
                    }
                }
            }
        }
        if ihlal {
            if !yeni {
                if zorla {
                    return Err(CoreError::IcHata("tabakalama: döngü ilerlemiyor".into()));
                }
                zorla = true;
            }
            continue;
        }

        let tabakalar: Vec<Tabaka> = gruplar
            .iter()
            .enumerate()
            .map(|(i, g)| tabaka_kur(g, m_s[i], t_s[i], m_s[i] - t_s[i]))
            .collect();
        let u = uyarilar(&birlesmeler);
        return Ok((
            StrataPlan {
                tabakalar,
                birlesmeler,
                etkin: true,
                istendi: true,
            },
            u,
        ));
    }
}
