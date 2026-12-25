// Dile göre sayı okunuşu ve Türkçe soru eki (ünlü uyumu). Türkçe sözcükler Türkçe dilbilgisinin
// verisidir; yalnız Türkçe kalıplara ek üretir (İngilizce kalıplar eki kullanmaz).
import type { Dil, Metinler } from "../metin/tipler.ts";
import { tr } from "../metin/tr.ts";

const ONLUK_SOZCUK: Record<string, string> = {
  "1": "bir",
  "2": "iki",
  "3": "üç",
  "4": "dört",
  "5": "beş",
  "6": "altı",
  "7": "yedi",
  "8": "sekiz",
  "9": "dokuz",
};
const ONLAR_SOZCUK = [
  "",
  "on",
  "yirmi",
  "otuz",
  "kırk",
  "elli",
  "altmış",
  "yetmiş",
  "seksen",
  "doksan",
];
const OLCEKLER = ["", "bin", "milyon", "milyar"];

/** Soru eki: son sözcüğün son ünlüsüne göre ünlü uyumu; ünlü yoksa "mi". */
export function soruEki(metin: string): string {
  const sozcukler = metin.trim().split(/\s+/);
  const son = sozcukler[sozcukler.length - 1].toLocaleLowerCase("tr");
  const unluler = son.match(/[aıoueiöü]/g);
  if (!unluler) return "mi";
  switch (unluler[unluler.length - 1]) {
    case "a":
    case "ı":
      return "mı";
    case "o":
    case "u":
      return "mu";
    case "ö":
    case "ü":
      return "mü";
    default:
      return "mi";
  }
}

/** Üçlü grubun (0–999) son söylenen sözcüğü; grup sıfır olmamalı. */
function grupSonSozcuk(g: number): string {
  if (g % 10 !== 0) return ONLUK_SOZCUK[String(g % 10)];
  if (g % 100 !== 0) return ONLAR_SOZCUK[(g % 100) / 10];
  return "yüz";
}

const EN_BIRLER = [
  "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
  "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
];
const EN_ONLAR = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
const EN_OLCEKLER = ["", "thousand", "million", "billion", "trillion"];

/** 1–999 arası grubun İngilizce okunuşu. */
function enGrup(g: number): string {
  const yuz = Math.floor(g / 100);
  const kalan = g % 100;
  const parcalar = yuz > 0 ? [`${EN_BIRLER[yuz]} hundred`] : [];
  if (kalan >= 20) parcalar.push(EN_ONLAR[Math.floor(kalan / 10)] + (kalan % 10 ? `-${EN_BIRLER[kalan % 10]}` : ""));
  else if (kalan > 0) parcalar.push(EN_BIRLER[kalan]);
  return parcalar.join(" ");
}

/** Rakam dizisinin İngilizce okunuşu; trilyonlardan büyükse gruplu rakamlar. */
function enTam(rakamlar: string): string {
  if (rakamlar.length > EN_OLCEKLER.length * 3) return rakamlar.replace(/\B(?=(\d{3})+$)/g, ",");
  const parcalar: string[] = [];
  for (let i = rakamlar.length, olcek = 0; i > 0; i -= 3, olcek++) {
    const g = Number(rakamlar.slice(Math.max(0, i - 3), i));
    if (g > 0) parcalar.unshift(olcek ? `${enGrup(g)} ${EN_OLCEKLER[olcek]}` : enGrup(g));
  }
  return parcalar.length ? parcalar.join(" ") : EN_BIRLER[0];
}

/** Sayının okunuşu: Türkçede bugünkü biçim ("12 bin 500", "12,5"), İngilizcede sözcüklerle. */
function sayidanOkunus(dil: Dil, x: number): string {
  if (!Number.isFinite(x)) return "—";
  // Üstel yazımsız, gruplamasız rakamlar.
  const [tam, kesir] = Math.abs(x)
    .toLocaleString("en-US", { useGrouping: false, maximumFractionDigits: 20 })
    .split(".");
  if (dil === "tr") {
    const okunus = metinOkunusu(kesir ? `${tam},${kesir}` : tam, "virgul")!.okunus;
    return x < 0 ? `eksi ${okunus}` : okunus;
  }
  const nokta = kesir ? ` point ${[...kesir].map((r) => EN_BIRLER[Number(r)]).join(" ")}` : "";
  return `${x < 0 ? "minus " : ""}${enTam(tam)}${nokta}`;
}

/**
 * İki biçim: `(metin, ayirici)` dosyadaki yazımı okur (Türkçe okunuş ve soru eki); `(dil, x)`
 * sayının `dil` dilindeki okunuşudur.
 */
export function sayiOkunusu(metin: string, ayirici: "nokta" | "virgul"): { okunus: string; ek: string } | null;
export function sayiOkunusu(dil: Dil, x: number): string;
export function sayiOkunusu(
  a: string,
  b: "nokta" | "virgul" | number,
): { okunus: string; ek: string } | string | null {
  return typeof b === "number" ? sayidanOkunus(a as Dil, b) : metinOkunusu(a, b);
}

/**
 * `ayirici` ondalık ayırıcıdır; öbür karakter binlik ayırıcı sayılır (yalnızca 3 haneli
 * gruplarda geçerli). Geçerli sayı değilse null.
 */
function metinOkunusu(
  metin: string,
  ayirici: "nokta" | "virgul",
): { okunus: string; ek: string } | null {
  const ond = ayirici === "nokta" ? "." : ",";
  const bin = ayirici === "nokta" ? "," : ".";
  const ondIdx = metin.indexOf(ond);
  const tam = ondIdx < 0 ? metin : metin.slice(0, ondIdx);
  const kesir = ondIdx < 0 ? "" : metin.slice(ondIdx + 1);
  if (ondIdx >= 0 && !/^\d+$/.test(kesir)) return null;
  let rakamlar: string;
  if (tam.includes(bin)) {
    const parcalar = tam.split(bin);
    if (
      !/^[1-9]\d{0,2}$/.test(parcalar[0]) ||
      !parcalar.slice(1).every((p) => /^\d{3}$/.test(p))
    )
      return null;
    rakamlar = parcalar.join("");
  } else {
    if (!/^(0|[1-9]\d*)$/.test(tam)) return null;
    rakamlar = tam;
  }

  const kesirKirpik = kesir.replace(/0+$/, "");
  const kesirYazi = kesirKirpik === "" ? "" : `,${kesirKirpik}`;

  let tamYazi: string;
  let tamSonSozcuk: string;
  if (rakamlar.length > 12) {
    tamYazi = rakamlar.replace(/\B(?=(\d{3})+$)/g, ".");
    // Son sıfır olmayan grup birler ise onun sözcüğü; değilse ölçek (trilyon ve üstü: "o" ünlüsü).
    const son3 = Number(rakamlar.slice(-3));
    tamSonSozcuk = son3 !== 0 ? grupSonSozcuk(son3) : sondakiOlcek(rakamlar);
  } else {
    const gruplar: number[] = [];
    for (let i = rakamlar.length; i > 0; i -= 3)
      gruplar.unshift(Number(rakamlar.slice(Math.max(0, i - 3), i)));
    const sayisalSira = gruplar.length;
    const parcalar: string[] = [];
    let sonSozcuk = "sıfır";
    gruplar.forEach((g, i) => {
      if (g === 0) return;
      const olcek = OLCEKLER[sayisalSira - 1 - i];
      parcalar.push(
        olcek === "bin" && g === 1
          ? "bin"
          : olcek
            ? `${g} ${olcek}`
            : String(g),
      );
      sonSozcuk = olcek && !(i === sayisalSira - 1) ? olcek : grupSonSozcuk(g);
    });
    tamYazi = parcalar.length ? parcalar.join(" ") : "0";
    tamSonSozcuk = sonSozcuk;
  }

  const sonSozcuk =
    kesirKirpik !== ""
      ? ONLUK_SOZCUK[kesirKirpik[kesirKirpik.length - 1]]
      : tamSonSozcuk;
  return { okunus: tamYazi + kesirYazi, ek: soruEki(sonSozcuk) };
}

function sondakiOlcek(rakamlar: string): string {
  // Son üç hane sıfır; son sıfır olmayan grubun ölçeği (trilyon ve üstünün hepsi "o" ünlüsü).
  const grup = Math.floor(
    (rakamlar.length - rakamlar.replace(/0+$/, "").length) / 3,
  );
  return grup >= OLCEKLER.length ? "trilyon" : OLCEKLER[grup];
}

/**
 * Belirsiz örneğin iki okunuşu (binlik ve ondalık), `dil` dilinde; belirsiz sayı değilse `null`.
 * Soru eki yalnız Türkçededir.
 */
export function ondalikOkunuslari(
  ornek: string,
  dil: Dil = "tr",
): { binlik: { okunus: string; ek: string }; ondalik: { okunus: string; ek: string } } | null {
  const noktali = ornek.includes(".");
  const binlik = sayiOkunusu(ornek, noktali ? "virgul" : "nokta");
  const ondalik = sayiOkunusu(ornek, noktali ? "nokta" : "virgul");
  if (!binlik || !ondalik) return null;
  if (dil === "tr") return { binlik, ondalik };
  return {
    binlik: { okunus: sayiOkunusu(dil, Number(ornek.replace(/[.,]/g, ""))), ek: "" },
    ondalik: { okunus: sayiOkunusu(dil, Number(ornek.replace(",", "."))), ek: "" },
  };
}

/** Belirsiz ayırıcı sorusu (metin kümesinin `bilgiler.ondalikSorusu` kalıbıyla; verilmezse Türkçe). */
export function ondalikSorusu(sutun: string, ornek: string, m: Metinler = tr, dil: Dil = "tr"): string {
  const o = ondalikOkunuslari(ornek, dil);
  if (!o) throw new RangeError(`belirsiz sayı değil: ${ornek}`);
  return m.bilgiler.ondalikSorusu(sutun, ornek, o.binlik.okunus, o.binlik.ek, o.ondalik.okunus, o.ondalik.ek);
}

/**
 * Bir başlıktan sonra gelecek soru eki (ör. “Kimlik” mi, “Öğrenci No” mu). Başlık NFC'ye
 * çevrilir, sondaki ayraç ve noktalama atlanır; son parça bir sayıysa ek, sayının okunuşunun
 * son sözcüğüne göre seçilir ("Sınav 6" → altı → "mı").
 */
export function baslikSoruEki(baslik: string): string {
  const temiz = baslik.normalize("NFC").replace(/[^\p{L}\p{N}]+$/u, "");
  const son = temiz.split(/[^\p{L}\p{N}]+/u).pop() ?? "";
  if (/^\d+$/.test(son)) {
    const okunus = sayiOkunusu(son.replace(/^0+(?=\d)/, ""), "virgul");
    if (okunus) return okunus.ek;
  }
  return soruEki(son === "" ? temiz : son);
}
