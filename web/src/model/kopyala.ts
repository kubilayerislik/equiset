// APA tablosunun panoya yazılan iki biçimi (tasarım v0.3.0 §5.5): satır içi stilli HTML ve
// sekmeyle ayrılmış düz metin. Saf işlevler; DOM ve pano işi `ui/ApaTablosu.tsx`'te.
// Hücreler çekirdeğin parçalarından olduğu gibi kurulur; sayılar yeniden biçimlenmez.
import type { ApaTablosu } from "../tipler/cekirdek/ApaTablosu";
import type { Parca } from "../tipler/cekirdek/Parca";

const YAZI = "font-family:'Times New Roman',serif;font-size:12pt";
const CIZGI = "1px solid #000000";
const HUCRE = "padding:2pt 6pt;vertical-align:top;text-align:left";

const kacis = (s: string) =>
  s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;").replace(/'/g, "&#39;");

/** Parçaları HTML'e: italik `<i>`, üst simge `<sup>`. */
function parcaHtml(p: Parca[]): string {
  return p
    .map((x) => {
      let h = kacis(x.metin);
      if (x.italik) h = `<i>${h}</i>`;
      if (x.ust_simge) h = `<sup>${h}</sup>`;
      return h;
    })
    .join("");
}

/**
 * Düz metinde üst simge: okunur kalsın diye dipnot harfleri Unicode üst simge karakteriyle
 * yazılır ("İlᵃ", "ᵃ Bu değişkenin…"). Eşlemesi olmayan simge düz yazılır.
 */
const UST_SIMGE: Record<string, string> = { a: "ᵃ", b: "ᵇ", c: "ᶜ", d: "ᵈ", e: "ᵉ" };

function parcaMetni(p: Parca[]): string {
  return p
    .map((x) => (x.ust_simge ? [...x.metin].map((c) => UST_SIMGE[c] ?? c).join("") : x.metin))
    .join("")
    // Etiket ve düzeyler Excel hücresinden gelebilir; sekme ve satır sonu satır/sütun düzenini bozar.
    .replace(/[\t\r\n]+/g, " ");
}

/** Girintili satırın düz metindeki öneki. */
const GIRINTI = "  ";

/**
 * Panoya yazılan HTML: numara kalın, başlık italik, tablo yalnız yatay çizgili (üst başlığın
 * üstü, sütun başlıklarının altı, son satırın altı), Not ve dipnotlar altta. Bütün stiller satır
 * içi; Times New Roman 12pt.
 */
export function tabloHtml(t: ApaTablosu): string {
  const td = (icerik: string, stil: string, girinti = false) =>
    `<td style="${HUCRE}${girinti ? ";padding-left:24pt" : ""}${stil}">${icerik}</td>`;
  const ust = t.ust_baslik.map((h, i) => td(parcaHtml(h), `;border-top:${CIZGI}${i > 0 ? ";text-align:center" : ""}`));
  const alt = t.alt_baslik.map((h, i) => td(parcaHtml(h), `;border-bottom:${CIZGI}${i > 0 ? ";text-align:center" : ""}`));
  const son = t.satirlar.length - 1;
  const govde = t.satirlar.map(
    (s, k) =>
      `<tr>${s.hucreler.map((h, i) => td(parcaHtml(h), k === son ? `;border-bottom:${CIZGI}` : "", i === 0 && s.girinti)).join("")}</tr>`,
  );
  const p = (icerik: string) => `<p style="${YAZI};margin:0 0 6pt 0">${icerik}</p>`;
  return [
    `<div style="${YAZI}">`,
    p(`<b>${parcaHtml(t.numara)}</b>`),
    p(parcaHtml(t.baslik)),
    `<table style="${YAZI};border-collapse:collapse">`,
    `<thead><tr>${ust.join("")}</tr><tr>${alt.join("")}</tr></thead>`,
    `<tbody>${govde.join("")}</tbody>`,
    `</table>`,
    p(parcaHtml(t.not)),
    ...t.dipnotlar.map((d) => p(parcaHtml(d))),
    `</div>`,
  ].join("");
}

/**
 * Panoya yazılan düz metin: satırlar `\n`, hücreler sekmeyle; boş hücre boş. Sıra: numara,
 * başlık, iki başlık satırı, gövde (girintili satırlar iki boşlukla), Not, dipnotlar.
 */
export function tabloMetni(t: ApaTablosu): string {
  const satir = (h: Parca[][], girinti = false) =>
    h.map((x, i) => (i === 0 && girinti ? GIRINTI : "") + parcaMetni(x)).join("\t");
  return [
    parcaMetni(t.numara),
    parcaMetni(t.baslik),
    satir(t.ust_baslik),
    satir(t.alt_baslik),
    ...t.satirlar.map((s) => satir(s.hucreler, s.girinti)),
    parcaMetni(t.not),
    ...t.dipnotlar.map(parcaMetni),
  ].join("\n");
}

/** Elle kopyalama kısayolu: Mac, iPhone ve iPad'de ⌘C, diğerlerinde Ctrl+C. */
export function kopyalaKisayolu(platform: string): "⌘C" | "Ctrl+C" {
  return /Mac|iPhone|iPad/.test(platform) ? "⌘C" : "Ctrl+C";
}
