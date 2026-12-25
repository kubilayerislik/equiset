//! Sonlu değer kuralı: serileştirilebilir bir değerdeki bütün `f64`/`f32` alanlarının sonlu
//! olduğunu denetler. Çıktı üretmeyen bir `serde::Serializer` ile bütün bileşikleri dolaşır;
//! `serde_json` NaN ve ±∞'yi sessizce `null` yazdığı için bu denetim yazımdan önce yapılır.

use std::fmt::Display;

use serde::Serialize;
use serde::ser::{
    self, SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple,
    SerializeTupleStruct, SerializeTupleVariant,
};

use crate::error::Ayrinti;
use crate::metin::{Metinler, TR};

/// `t` içindeki ilk sonlu olmayan `f64`/`f32` için yolu (`"satirlar[3].smd"`) içeren hata döner
/// (Türkçe metin; iki dilde ayrıntı için `sonlu_denetle_yapili`).
pub fn sonlu_denetle<T: Serialize + ?Sized>(t: &T) -> Result<(), String> {
    sonlu_denetle_yapili(t).map_err(|e| e.ileti(&TR))
}

/// `sonlu_denetle`'nin yapılı hatası.
pub fn sonlu_denetle_yapili<T: Serialize + ?Sized>(t: &T) -> Result<(), Hata> {
    t.serialize(Denetci { yol: String::new() })
}

/// Sonlu değer denetiminin hatası.
#[derive(Debug, Clone, PartialEq)]
pub enum Hata {
    /// İlk sonlu olmayan sayı ve değerdeki yolu (kökse boş).
    SonluDegil { x: f64, yol: String },
    /// Serileştirmenin kendi iletisi (`ser::Error::custom`).
    Serilestirme(String),
}

impl Hata {
    /// Verilen dildeki ileti; serileştirme iletisi her dilde aynıdır.
    pub fn ileti(&self, m: &Metinler) -> String {
        match self {
            Hata::SonluDegil { x, yol } => (m.ayrinti.sonlu_degil)(*x, yol),
            Hata::Serilestirme(s) => s.clone(),
        }
    }

    /// İki dilde ayrıntı: `f` her dilin iletisini o dilin kalıbıyla sarar.
    pub fn ayrinti(&self, anahtar: &'static str, f: impl Fn(&Metinler, &str) -> String) -> Ayrinti {
        Ayrinti::metinden(anahtar, |m| f(m, &self.ileti(m)))
    }
}

impl Display for Hata {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.ileti(&TR))
    }
}

impl std::error::Error for Hata {}

impl ser::Error for Hata {
    fn custom<T: Display>(msg: T) -> Self {
        Hata::Serilestirme(msg.to_string())
    }
}

fn alan_yolu(yol: &str, alan: &str) -> String {
    if yol.is_empty() {
        alan.to_string()
    } else {
        format!("{yol}.{alan}")
    }
}

fn sayi_yolu(yol: &str, i: usize) -> String {
    format!("{yol}[{i}]")
}

fn sonlu_mu(x: f64, yol: &str) -> Result<(), Hata> {
    if x.is_finite() {
        Ok(())
    } else {
        Err(Hata::SonluDegil {
            x,
            yol: yol.to_string(),
        })
    }
}

struct Denetci {
    yol: String,
}

/// Bileşik değerlerin ortak dolaşıcısı.
struct Dolasici {
    yol: String,
    sira: usize,
}

macro_rules! yok {
    ($($ad:ident($t:ty)),* $(,)?) => {
        $(fn $ad(self, _: $t) -> Result<(), Hata> { Ok(()) })*
    };
}

impl ser::Serializer for Denetci {
    type Ok = ();
    type Error = Hata;
    type SerializeSeq = Dolasici;
    type SerializeTuple = Dolasici;
    type SerializeTupleStruct = Dolasici;
    type SerializeTupleVariant = Dolasici;
    type SerializeMap = Dolasici;
    type SerializeStruct = Dolasici;
    type SerializeStructVariant = Dolasici;

    yok!(
        serialize_bool(bool),
        serialize_i8(i8),
        serialize_i16(i16),
        serialize_i32(i32),
        serialize_i64(i64),
        serialize_i128(i128),
        serialize_u8(u8),
        serialize_u16(u16),
        serialize_u32(u32),
        serialize_u64(u64),
        serialize_u128(u128),
        serialize_char(char),
        serialize_str(&str),
        serialize_bytes(&[u8]),
    );

    fn serialize_f32(self, v: f32) -> Result<(), Hata> {
        sonlu_mu(f64::from(v), &self.yol)
    }

    fn serialize_f64(self, v: f64) -> Result<(), Hata> {
        sonlu_mu(v, &self.yol)
    }

    fn serialize_none(self) -> Result<(), Hata> {
        Ok(())
    }

    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<(), Hata> {
        v.serialize(self)
    }

    fn serialize_unit(self) -> Result<(), Hata> {
        Ok(())
    }

    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Hata> {
        Ok(())
    }

    fn serialize_unit_variant(self, _: &'static str, _: u32, _: &'static str) -> Result<(), Hata> {
        Ok(())
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        v: &T,
    ) -> Result<(), Hata> {
        v.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        v: &T,
    ) -> Result<(), Hata> {
        v.serialize(self)
    }

    fn serialize_seq(self, _: Option<usize>) -> Result<Dolasici, Hata> {
        Ok(Dolasici {
            yol: self.yol,
            sira: 0,
        })
    }

    fn serialize_tuple(self, _: usize) -> Result<Dolasici, Hata> {
        Ok(Dolasici {
            yol: self.yol,
            sira: 0,
        })
    }

    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Dolasici, Hata> {
        Ok(Dolasici {
            yol: self.yol,
            sira: 0,
        })
    }

    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Dolasici, Hata> {
        Ok(Dolasici {
            yol: self.yol,
            sira: 0,
        })
    }

    fn serialize_map(self, _: Option<usize>) -> Result<Dolasici, Hata> {
        Ok(Dolasici {
            yol: self.yol,
            sira: 0,
        })
    }

    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Dolasici, Hata> {
        Ok(Dolasici {
            yol: self.yol,
            sira: 0,
        })
    }

    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Dolasici, Hata> {
        Ok(Dolasici {
            yol: self.yol,
            sira: 0,
        })
    }
}

impl Dolasici {
    fn eleman<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Hata> {
        let yol = sayi_yolu(&self.yol, self.sira);
        self.sira += 1;
        v.serialize(Denetci { yol })
    }
}

impl SerializeSeq for Dolasici {
    type Ok = ();
    type Error = Hata;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Hata> {
        self.eleman(v)
    }
    fn end(self) -> Result<(), Hata> {
        Ok(())
    }
}

impl SerializeTuple for Dolasici {
    type Ok = ();
    type Error = Hata;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Hata> {
        self.eleman(v)
    }
    fn end(self) -> Result<(), Hata> {
        Ok(())
    }
}

impl SerializeTupleStruct for Dolasici {
    type Ok = ();
    type Error = Hata;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Hata> {
        self.eleman(v)
    }
    fn end(self) -> Result<(), Hata> {
        Ok(())
    }
}

impl SerializeTupleVariant for Dolasici {
    type Ok = ();
    type Error = Hata;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Hata> {
        self.eleman(v)
    }
    fn end(self) -> Result<(), Hata> {
        Ok(())
    }
}

impl SerializeMap for Dolasici {
    type Ok = ();
    type Error = Hata;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, k: &T) -> Result<(), Hata> {
        k.serialize(Denetci {
            yol: format!("{}{{anahtar {}}}", self.yol, self.sira),
        })
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Hata> {
        self.eleman(v)
    }
    fn end(self) -> Result<(), Hata> {
        Ok(())
    }
}

impl SerializeStruct for Dolasici {
    type Ok = ();
    type Error = Hata;
    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        ad: &'static str,
        v: &T,
    ) -> Result<(), Hata> {
        v.serialize(Denetci {
            yol: alan_yolu(&self.yol, ad),
        })
    }
    fn end(self) -> Result<(), Hata> {
        Ok(())
    }
}

impl SerializeStructVariant for Dolasici {
    type Ok = ();
    type Error = Hata;
    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        ad: &'static str,
        v: &T,
    ) -> Result<(), Hata> {
        v.serialize(Denetci {
            yol: alan_yolu(&self.yol, ad),
        })
    }
    fn end(self) -> Result<(), Hata> {
        Ok(())
    }
}
