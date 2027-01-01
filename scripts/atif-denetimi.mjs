// Atıf dosyalarının tutarlılığı (Görev 19, Zenodo maddesi 3 ve 4): `.zenodo.json` ↔ `CITATION.cff` ↔
// `crates/core/Cargo.toml`. Yerelde de CI'da da koşar (`node --test scripts/*.test.mjs`).
// CITATION.cff'in şemaya göre doğrulaması ayrıca `cffconvert --validate` ile yapılır (CI'da zorunlu).
//
// Depoda YAML ayrıştırıcısı yok; `cffOku` yalnızca CITATION.cff'in kullandığı alt kümeyi okur (üst düzey
// `anahtar: değer`, `>-`/`>` katlanmış blok, düz ya da eşlem öğeli listeler) ve tanımadığı her satırda durur.
// Kullanım: node scripts/atif-denetimi.mjs [depo kökü]
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

function skaler(ham, satirNo) {
  const s = ham.trim();
  if (s.startsWith('"')) {
    if (!s.endsWith('"') || s.length < 2) throw new Error(`CITATION.cff ${satirNo}. satır: kapanmamış tırnak`);
    return JSON.parse(s);
  }
  if (s.startsWith("'")) {
    if (!s.endsWith("'") || s.length < 2) throw new Error(`CITATION.cff ${satirNo}. satır: kapanmamış tırnak`);
    return s.slice(1, -1).replaceAll("''", "'");
  }
  if (s === '' || /^[[\]{}&*!|>%@`#]/.test(s) || s.includes(': ') || s.includes(' #')) {
    throw new Error(`CITATION.cff ${satirNo}. satır: desteklenmeyen YAML değeri: ${s}`);
  }
  return s;
}

function anahtarDeger(metin, satirNo) {
  const m = /^([A-Za-z][A-Za-z0-9_-]*):(?: (.*))?$/.exec(metin);
  if (!m) throw new Error(`CITATION.cff ${satirNo}. satır: desteklenmeyen YAML: ${metin}`);
  return [m[1], m[2] ?? ''];
}

function katla(satirlar, strip) {
  // YAML katlanmış blok: ardışık satırlar boşlukla birleşir, boş satır satır sonu olur.
  let sonuc = '';
  let oncekiBos = true;
  for (const s of satirlar) {
    if (s === '') {
      sonuc += '\n';
      oncekiBos = true;
    } else {
      sonuc += (oncekiBos ? '' : ' ') + s;
      oncekiBos = false;
    }
  }
  sonuc = sonuc.replace(/\n+$/, '');
  return strip ? sonuc : `${sonuc}\n`;
}

/** CITATION.cff'in kullandığı YAML alt kümesini okur; tanımadığı yapıda hata verir. */
export function cffOku(metin) {
  const satirlar = metin.replace(/\r\n/g, '\n').split('\n');
  const sonuc = {};
  let i = 0;
  const girinti = (s) => s.length - s.trimStart().length;
  while (i < satirlar.length) {
    const satir = satirlar[i];
    const no = i + 1;
    if (satir.trim() === '' || satir.startsWith('#')) {
      i += 1;
      continue;
    }
    if (girinti(satir) !== 0) throw new Error(`CITATION.cff ${no}. satır: beklenmeyen girinti`);
    if (satir.includes('\t')) throw new Error(`CITATION.cff ${no}. satır: sekme karakteri`);
    const [anahtar, deger] = anahtarDeger(satir, no);
    if (Object.hasOwn(sonuc, anahtar)) throw new Error(`CITATION.cff ${no}. satır: yinelenen anahtar ${anahtar}`);
    i += 1;
    if (deger === '>-' || deger === '>') {
      const blok = [];
      let blokGirinti = null;
      while (i < satirlar.length && (satirlar[i].trim() === '' || girinti(satirlar[i]) > 0)) {
        const s = satirlar[i];
        if (s.trim() !== '') {
          blokGirinti ??= girinti(s);
          if (girinti(s) !== blokGirinti) throw new Error(`CITATION.cff ${i + 1}. satır: katlanmış blokta girinti değişti`);
        }
        blok.push(s.trim());
        i += 1;
      }
      while (blok.length && blok.at(-1) === '') blok.pop();
      if (!blok.length) throw new Error(`CITATION.cff ${no}. satır: boş katlanmış blok`);
      sonuc[anahtar] = katla(blok, deger === '>-');
    } else if (deger === '') {
      const liste = [];
      while (i < satirlar.length && (satirlar[i].trim() === '' || girinti(satirlar[i]) > 0)) {
        const s = satirlar[i];
        if (s.trim() === '') {
          i += 1;
          continue;
        }
        const m = /^( *)- (.*)$/.exec(s);
        if (!m) throw new Error(`CITATION.cff ${i + 1}. satır: liste öğesi bekleniyordu`);
        const ogeGirinti = m[1].length + 2;
        const govde = m[2];
        i += 1;
        if (/^[A-Za-z][A-Za-z0-9_-]*:( |$)/.test(govde)) {
          const oge = {};
          const [k, v] = anahtarDeger(govde, i);
          oge[k] = skaler(v, i);
          while (i < satirlar.length && satirlar[i].trim() !== '' && girinti(satirlar[i]) === ogeGirinti) {
            const [k2, v2] = anahtarDeger(satirlar[i].trim(), i + 1);
            if (Object.hasOwn(oge, k2)) throw new Error(`CITATION.cff ${i + 1}. satır: yinelenen anahtar ${k2}`);
            oge[k2] = skaler(v2, i + 1);
            i += 1;
          }
          liste.push(oge);
        } else {
          liste.push(skaler(govde, i));
        }
      }
      if (!liste.length) throw new Error(`CITATION.cff ${no}. satır: ${anahtar} için değer yok`);
      sonuc[anahtar] = liste;
    } else {
      sonuc[anahtar] = skaler(deger, no);
    }
  }
  return sonuc;
}

/** Cargo.toml'un [package] bölümündeki `version` değeri. */
export function cargoSurumu(metin) {
  let bolum = null;
  for (const satir of metin.replace(/\r\n/g, '\n').split('\n')) {
    const b = /^\s*\[([^\]]+)\]\s*$/.exec(satir);
    if (b) {
      bolum = b[1].trim();
      continue;
    }
    if (bolum !== 'package') continue;
    const m = /^\s*version\s*=\s*"([^"]+)"\s*$/.exec(satir);
    if (m) return m[1];
  }
  throw new Error('Cargo.toml: [package] bölümünde version = "…" yok');
}

const bosluk = (s) => (typeof s === 'string' ? s.replace(/\s+/g, ' ').trim() : s);

/**
 * İki atıf dosyasını ve çekirdek sürümünü karşılaştırır; bulunan her uyuşmazlık için bir ileti döndürür
 * (boş dizi: tutarlı). Ayrıştırma hataları istisna olarak yükselir.
 */
export function atifDenetle({ zenodoMetni, cffMetni, cargoMetni }) {
  let z;
  try {
    z = JSON.parse(zenodoMetni);
  } catch (e) {
    throw new Error(`.zenodo.json geçerli JSON değil: ${e.message}`);
  }
  const c = cffOku(cffMetni);
  const surum = cargoSurumu(cargoMetni);
  const hatalar = [];

  if (Object.hasOwn(z, 'version')) hatalar.push('.zenodo.json: "version" alanı olmamalı (Zenodo sürümü etiketten alır)');
  if (z.title !== c.title) hatalar.push(`başlık farklı: .zenodo.json "${z.title}", CITATION.cff "${c.title}"`);
  if (z.license !== c.license) hatalar.push(`lisans farklı: .zenodo.json "${z.license}", CITATION.cff "${c.license}"`);
  if (c.version !== surum) {
    hatalar.push(`CITATION.cff version "${c.version}", crates/core/Cargo.toml [package] version "${surum}"`);
  }
  if (typeof z.description !== 'string' || typeof c.abstract !== 'string') {
    hatalar.push('.zenodo.json description ya da CITATION.cff abstract yok');
  } else if (bosluk(z.description) !== bosluk(c.abstract)) {
    hatalar.push('.zenodo.json description ile CITATION.cff abstract farklı');
  }

  const yaratanlar = Array.isArray(z.creators) ? z.creators : [];
  const yazarlar = Array.isArray(c.authors) ? c.authors : [];
  if (!yaratanlar.length || yaratanlar.length !== yazarlar.length) {
    hatalar.push(`yazar sayısı farklı ya da sıfır: .zenodo.json ${yaratanlar.length}, CITATION.cff ${yazarlar.length}`);
  }
  for (let k = 0; k < Math.min(yaratanlar.length, yazarlar.length); k += 1) {
    const zy = yaratanlar[k];
    const cy = yazarlar[k];
    const ad = `${cy['family-names']}, ${cy['given-names']}`;
    if (zy.name !== ad) hatalar.push(`${k + 1}. yazar adı farklı: .zenodo.json "${zy.name}", CITATION.cff "${ad}"`);
    if (zy.affiliation !== cy.affiliation) {
      hatalar.push(`${k + 1}. yazarın kurumu farklı: .zenodo.json "${zy.affiliation}", CITATION.cff "${cy.affiliation}"`);
    }
    if (!/^\d{4}-\d{4}-\d{4}-\d{3}[\dX]$/.test(zy.orcid ?? '')) {
      hatalar.push(`${k + 1}. yazarın .zenodo.json ORCID'i yalın kimlik değil: "${zy.orcid}"`);
    }
    if (cy.orcid !== `https://orcid.org/${zy.orcid}`) {
      hatalar.push(`${k + 1}. yazarın ORCID'i farklı: .zenodo.json "${zy.orcid}", CITATION.cff "${cy.orcid}"`);
    }
  }
  return hatalar;
}

/** Depo kökündeki üç dosyayı okuyup denetler. */
export function depoyuDenetle(kok) {
  const oku = (p) => readFileSync(path.join(kok, p), 'utf8');
  return atifDenetle({
    zenodoMetni: oku('.zenodo.json'),
    cffMetni: oku('CITATION.cff'),
    cargoMetni: oku('crates/core/Cargo.toml'),
  });
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const kok = process.argv[2] ?? path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
  const hatalar = depoyuDenetle(kok);
  if (hatalar.length) {
    for (const h of hatalar) console.error(`HATA: ${h}`);
    process.exit(1);
  }
  console.log('Atıf dosyaları tutarlı (.zenodo.json, CITATION.cff, crates/core/Cargo.toml).');
}
