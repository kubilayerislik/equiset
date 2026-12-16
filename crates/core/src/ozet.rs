//! Girdi ve veri özetleri (SHA-256). Kurallı metin biçimi bağlayıcıdır; Faz 4 aynı kuralı uygular.
//!
//! Kullanılan sütun: kimlik + APA tablosuna giren her sütun (dengelenen ya da kapalı; kapalı sayı
//! sütununun ondalık ayırıcısı belirsiz/çelişkili ve seçilmemişse sütun APA'ya girmez, özete de
//! girmez). Ayırıcı, APA sayılarının okunduğu ayırıcıdır (kapalı sayıda dengelenen sayıyla aynı kural).
//!
//! Sütun özeti: kullanılan her sütun için her kişi satırı bir satır üretir
//! (`M`, `N:<bits>:<0|1>`, `T:<utf8 bayt uzunluğu>:<metin>`, `B:<0|1>`, `D:<bits>`); satırlar `\n` ile birleşir ve
//! SHA-256'sı alınır. Metin satırı uzunluk önekli olduğundan (satır sonu içeren metin dahil)
//! kodlama birebirdir (injective). Toplam: sütun özetlerinin hex metinlerinin `\n` birleşiminin SHA-256'sı.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::config::AllocationConfig;
use crate::encode::matrix::kullanilan_sutun;
use crate::error::CoreError;
use crate::io::ParsedSheet;
use crate::schema::{Value, interpret_with};

/// Bir sütunun veri özeti.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SutunOzeti {
    pub index: u32,
    pub baslik: String,
    /// Hex, küçük harf.
    pub sha256: String,
}

/// Kullanılan sütunların özetleri ve toplam özet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VeriOzetleri {
    pub sutunlar: Vec<SutunOzeti>,
    pub toplam: String,
}

fn hex(bayt: &[u8]) -> String {
    bayt.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_hex(bayt: &[u8]) -> String {
    hex(&Sha256::digest(bayt))
}

/// Girdi dosyası baytlarının SHA-256'sı (hex, küçük harf).
pub fn girdi_ozeti(bytes: &[u8]) -> String {
    sha256_hex(bytes)
}

fn satir(v: &Value) -> String {
    match v {
        Value::Missing => "M".to_string(),
        Value::Number {
            value,
            leading_zero,
        } => format!("N:{:016x}:{}", value.to_bits(), u8::from(*leading_zero)),
        Value::Text(t) => format!("T:{}:{t}", t.len()),
        Value::Bool(b) => format!("B:{}", u8::from(*b)),
        Value::Date(s) => format!("D:{:016x}", s.to_bits()),
    }
}

/// Kullanılan sütunların kurallı özetlerini ve toplamı hesaplar.
/// Ayırıcı, kodlamanın kullandığı çözümle aynıdır (dengelenen sayıda belirsizlik hatadır; kapalı
/// sayıda sütun atlanır).
pub fn veri_ozetleri(
    sayfa: &ParsedSheet,
    config: &AllocationConfig,
) -> Result<VeriOzetleri, CoreError> {
    let mut sutunlar = Vec::new();
    // Kimlik, dengelenen ve APA tablosuna giren kapalı sütunlar.
    for spec in config.columns.iter() {
        let ci = spec.index as usize;
        let Some(ayirici) = kullanilan_sutun(sayfa, config, spec, ci)? else {
            continue;
        };
        let metin = sayfa
            .rows
            .iter()
            .map(|r| {
                satir(
                    &r.cells
                        .get(ci)
                        .map_or(Value::Missing, |c| interpret_with(c, ayirici)),
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        sutunlar.push(SutunOzeti {
            index: spec.index,
            baslik: spec.header.clone(),
            sha256: sha256_hex(metin.as_bytes()),
        });
    }
    let birlesik = sutunlar
        .iter()
        .map(|s| s.sha256.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    Ok(VeriOzetleri {
        toplam: sha256_hex(birlesik.as_bytes()),
        sutunlar,
    })
}
