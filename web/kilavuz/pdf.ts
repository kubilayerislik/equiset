// Kılavuzu (docs/kullanim-kilavuzu.md) Typst ile belirlenimci, ağsız bir PDF'e dizer.
// Kullanım: node kilavuz/pdf.ts [kilavuz.md yolu]   (yol verilmezse docs/kullanim-kilavuzu.md)
// Sıra: Typst sürümü denetlenir → gövde web/dist-kilavuz/kilavuz-govde.typ'ye yazılır → iki kez derlenir;
// iki PDF'in SHA-256'sı aynı değilse çıkış 1. Yazı tipleri yalnız docs/kullanim-kilavuzu/yazitipleri'den.
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { kilavuzBasligiOku } from './denetim.ts';
import { DEPO_KOKU } from './html.ts';
import { typstDerle, typstSurumunuDenetle } from './typst-derle.ts';

const DEPO_URL = 'https://github.com/kubilayerislik/equiset';

/**
 * GEÇİCİ deneme gövdesi: şablonun parçalarını (kapak, künye, içindekiler, kısım, bölüm, şekil,
 * kutu, gönderme, SSS, sözlük) kılavuzdan alınmış birkaç parçayla dizer.
 * Görev 2'de typst.ts çeviricisinin Markdown'dan ürettiği gövdeyle değiştirilecek.
 */
function denemeGovdesi(surum: string): string {
  const yontemUrl = `${DEPO_URL}/blob/v${surum}/docs/kilavuz.md`;
  const g = '/docs/kullanim-kilavuzu/gorseller/';
  return `#import "/web/kilavuz/sablon/kilavuz.typ": *
#show: kilavuz

#kapak("${surum}", "Aralık 2026")
#kunye("${surum}", "Aralık 2026", "${DEPO_URL}", "${yontemUrl}")
#icindekiler()

#kisim("I", "Başlarken", "Equiset'in ne yaptığı ve katılımcı listenizin nasıl hazırlanacağı.")

#bolum(1, "Equiset ne yapar?")

Equiset, bir katılımcı listesini iki gruba (örneğin deney ve kontrol) rastgele ayırır. Bunu yaparken sizin seçtiğiniz bilgilerde (yaş, cinsiyet, öğrenim gibi) iki grubun birbirine benzemesini sağlar. Sonunda grupları ve grupların ne kadar benzediğini gösteren bir Excel dosyası verir.

#bolum(2, "Başlamadan önce: Excel dosyanız")

Katılımcı listeniz bir Excel dosyasında olmalı.

#kisim("II", "Adım adım", "Dosyayı seçmekten sonucu okumaya kadar programın beş ekranı.")

#bolum(4, "Bilgiler", ust: "Adım 2")

Bu adımın başlığı #etiket[Hangi bilgiler dengelensin?] sorusudur. Burada iki grupta hangi bilgilerin benzer olacağını seçersiniz. Başlığın altındaki cümle bunu özetler: #ileti[Açık olan bilgiler iki grupta benzer olacak şekilde dağıtılır.]

#sekil("${g}bilgiler-liste.png", "4.1", "Adım 2: Bilgiler ekranı")

Ekranda neler var:

#isaretli-madde(1)[#etiket[Kişileri tanıtan sütun: Kimlik · değiştir]: program kişileri tanıtan sütunu kendisi bulur. Bu sütun dengelenmez; listede ayrı bir satır olarak görünmez.]
#isaretli-madde(2)[Satırın sağındaki anahtar: bu bilginin dengelenip dengelenmeyeceğini seçer.]
#isaretli-madde(3)[#etiket[türü değiştir]: programın bu sütunu nasıl okuduğunu değiştirir.]

#kutu("onemli")[Bu adımda en çok karıştırılan üç şey anahtar, #etiket[türü değiştir] ve eşit dağıtma kutusudur. Aşağıda her birini örnek dosyanın sütunlarıyla anlatıyoruz.]

#altbolum("4.1", "Anahtar: bu bilgi dengelenecek mi?")

Her bilginin satırının sağında bir anahtar var. Anahtarın yanında yazı yoktur; anlamını başlıktaki soru verir: #etiket[Hangi bilgiler dengelensin?]

#altbolum("4.2", "türü değiştir: Sayı mı, seçenek mi?")

Program her sütunun türünü kendisi tahmin eder. Tahmin yanlışsa #etiket[türü değiştir] bağlantısına basın.

#sekil("${g}varyant-tur-once.png", "4.2", "Adım 2: Ön test satırı, tür olarak “9 seçenek”", genis: false, degistirilmis: true)

#altbolum("4.3", "Her seçeneği gruplara birebir eşit dağıt")

#yontem("2.6", "${yontemUrl}")

#kisim("Ek", "Ekler", none)

#bolum("A", "Sık sorulan sorular ve sorun giderme")

#sss-grup("Gruplar ve sonuç")
#soru("Birebir eşit dağıtım yapılamadı diyor.")[Bilgi yine de diğerleriyle birlikte dengelendi. Birebir eşitlik gerekiyorsa az kişili seçenekleri dosyada birleştirin ya da kutuyu daha az bilgide işaretleyin (#bkz(<bolum-4.3>, "bkz. 4.3")).]
#sss-grup("Kayıt ve gizlilik")
#soru("Dosyam internete gidiyor mu?")[Hayır. Equiset hiçbir ağ isteği yapmaz. Dosyanız bilgisayarınızda okunur, sonuç bilgisayarınızda üretilir.]

#bolum("B", "Kısa sözlük")

#sozluk((
  ("Bilgi", "Excel dosyanızdaki bir sütun (Yaş, Cinsiyet gibi)."),
  ("Dengelemek", "iki grubu bir bilgide birbirine benzetmek. Sayılarda ortalamaları, seçeneklerde oranları yakınlaştırmak."),
  ("Sayı", "büyüklüğü anlamlı bir bilgi (yaş, puan, gelir)."),
  ("Seçenek", "ad ya da sınıf olan bir bilginin değerleri (Kadın/Erkek, il adları, okul kodları)."),
))
`;
}

/** Ağ isteğine ya da yerel dosya bağlantısına yol açabilecek kaynakları reddeder. */
function kaynakDenetle(kaynak: string): string | undefined {
  if (/#import\s+"@/.test(kaynak)) return 'gövdede Typst paketi (#import "@…") var; ağ isteği gerektirir.';
  if (/"file:/i.test(kaynak)) return 'gövdede file: ile başlayan bağlantı var.';
  return undefined;
}

const sha256 = (yol: string): string => createHash('sha256').update(readFileSync(yol)).digest('hex');

function main(): number {
  const arg = process.argv[2];
  const mdYolu = arg
    ? path.resolve(process.cwd(), arg)
    : path.join(DEPO_KOKU, 'docs', 'kullanim-kilavuzu.md');
  if (!existsSync(mdYolu)) {
    console.error(`kılavuz bulunamadı: ${mdYolu}`);
    return 1;
  }
  const { surum } = kilavuzBasligiOku(readFileSync(mdYolu, 'utf8'));
  typstSurumunuDenetle();

  const govde = denemeGovdesi(surum);
  const sorun = kaynakDenetle(govde);
  if (sorun) {
    console.error(`${sorun} PDF üretilmedi.`);
    return 1;
  }

  const cikti = path.join(DEPO_KOKU, 'web', 'dist-kilavuz');
  mkdirSync(cikti, { recursive: true });
  const govdeYolu = path.join(cikti, 'kilavuz-govde.typ');
  const pdfYolu = path.join(cikti, `equiset-kullanim-kilavuzu-v${surum}.pdf`);
  const ikinciYol = path.join(cikti, `equiset-kullanim-kilavuzu-v${surum}.ikinci.pdf`);
  writeFileSync(govdeYolu, govde);

  typstDerle(govdeYolu, pdfYolu);
  typstDerle(govdeYolu, ikinciYol);
  const birinci = sha256(pdfYolu);
  const ikinci = sha256(ikinciYol);
  rmSync(ikinciYol);
  if (birinci !== ikinci) {
    // Belirlenimci olmayan bir PDF yayın yolunda kalmasın.
    rmSync(pdfYolu);
    console.error(`iki derleme farklı PDF verdi (belirlenimci değil): ${birinci} / ${ikinci}`);
    return 1;
  }
  console.log(`${pdfYolu}\nSHA-256: ${birinci}`);
  return 0;
}

try {
  process.exit(main());
} catch (hata: unknown) {
  console.error(hata instanceof Error ? hata.message : String(hata));
  process.exit(1);
}
