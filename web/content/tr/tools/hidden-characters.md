---
title: Görünmez karakter bulucu
url: /tr/araclar/gorunmez-karakter/
seoTitle: Görünmez karakter bulucu - metinde bulun ve silin
description: "Metni yapıştırın ve her görünmez karakteri bulun: sıfır genişlikli boşluk, bölünmez boşluk ve diğerleri. Yerlerini görün, temiz metni kopyalayın."
lead: "Bir metin yapıştırın ve normalde görünmeyen her karakteri görün: nerede olduğunu, adını ve metnin onsuz halini."
webTool: hidden-characters
source: "adbe95080659"
---

{{< web-tool >}}

## Görünmez karakter nedir?

Metinde bir yer kaplayan ama ekranda hiçbir şey göstermeyen, ya da yalnızca bir boşluk gösteren karakterdir. Çoğunun var olma nedeni vardır: biri uzun bir kelimenin nerede bölünebileceğini söyler, biri birkaç emojiyi tek emojide birleştirir, bir başkası sayıyı ve birimini aynı satırda tutar. Kopyalanan bir metinle birlikte onları beklemeyen bir yere gittiklerinde sorun olurlar. Sonunda sıfır genişlikli boşluk olan bir parola başka bir paroladır. İçinde bölünmez boşluk olan bir ad, normal boşlukla yapılan aramada bulunmaz.

En sık karşılaşılanlar:

| Karakter | Adı | Genellikle nereden gelir |
|---|---|---|
| `U+00A0` | bölünmez boşluk | web sayfaları, kelime işlemciler, Fransızca noktalama |
| `U+200B` | sıfır genişlikli boşluk | uzun bir kelimenin ya da adresin bölünmesine izin veren web sayfaları |
| `U+FEFF` | bayt sırası işareti (BOM) | bir Windows programının kaydettiği dosyanın başı |
| `U+00AD` | isteğe bağlı kısa çizgi | kelimeleri bölen e-kitaplar ve web sayfaları |
| `U+202F` | dar bölünmez boşluk | boşluklu sayılar, Fransızca noktalama, bazı sohbet botları |
| `U+200E`, `U+200F` | yön işaretleri | Arapça ya da İbranice içeren metin, Windows'tan kopyalanan tarihler |
| `U+2800` | boş Braille karakteri | bir oyunda ya da mesajlaşma uygulamasında “boş” ad |

## Temiz metinde ne değişir?

- Yalnızca saklanan bir karakter **silinir**: sıfır genişlikli boşluk, isteğe bağlı kısa çizgi, yön işareti, denetim karakteri.
- Başka türden bir boşluk **normal boşluğa**, başka türden bir satır sonu normal satır sonuna dönüşür, böylece kelimeler birbirine yapışmaz.
- Metnin ihtiyaç duyduğu karakter **kalır**. Aile emojisi, iki görünmez karakterin bir arada tuttuğu üç emojiden oluşur ve onlar olmadan üç ayrı insana bölünür. Farsça ve Hintçe bazı kelimeleri aynı karakterlerle yazar.

Normal boşluklar, sekmeler ve satır sonları, başta ve sonda da olduğu gibi kalır. Metin boşlukla başlıyor ya da bitiyorsa araç bunu söyler.

## ChatGPT metinlere gizli karakter koyar mı?

Bazen içlerinde alışılmadık boşluklar bulunur. 2025'te bazı ChatGPT modellerinin uzun yanıtlarında dar bölünmez boşluk, `U+202F`, bulundu. Metni yukarıya yapıştırın ve sizinkinde olup olmadığını görün.

Bunlar metni kimin yazdığı konusunda hiçbir şey kanıtlamaz. Aynı boşluklar kelime işlemcilerden ve web sayfalarından da gelir, sohbet botu metinlerinde ise çoğu zaman hiç yoktur. Onları silmek tek bir kelimeyi değiştirmez ve metnin, yazı tarzını değerlendiren bir programdan geçmesine yardım etmez.

## Gizli karakterler mesaj taşıyabilir mi?

Evet. Unicode'da her harf için bir tane olmak üzere, hiçbir şey göstermeyen etiket karakterleri vardır ve tek bir emojinin ardındaki varyasyon seçici dizisi koca bir metni taşıyabilir. İnsan hiçbir şey görmez. Metni okuyan bir program, sohbet botları dahil, hepsini okuyabilir, ve bu yüzden bir sohbet botuna gizlice talimat vermek ya da kelimeleri e-posta filtresinden geçirmek için kullanılırlar. Araç böyle bir mesaj bulduğunda ne dediğini gösterir.

## Neleri bulmaz?

- **Başkalarına benzeyen harfler**, örneğin Latin `a` yerine Kiril harfi `U+0430`. Bunlar görünür, yani gizli bir şey yoktur. [İki metni karşılaştırma](/tools/compare-two-texts/) sayfası onları bulur.
- **Görünümüyle gizlenmiş metin**: beyaz zemin üzerinde beyaz harfler ya da sıfır yazı boyutu. Buraya düz metin olarak yapıştırıldığında zaten görünür.
- **Satır sonları, Windows ve macOS'taki Firefox'ta.** Bu tarayıcı, sayfa yapıştırılan metni görmeden önce Windows satır sonlarını normal satır sonlarına çevirir.

Bir metin en fazla 200.000 karakter olabilir.

## Kendi formumu bunlarla nasıl test ederim?

Forma yazın ve neyi sakladığına bakın. [whitespace](/packs/whitespace/) paketi bu karakterleri, her birinin neyi bozduğuyla birlikte hazır değerler olarak sunar, [Unicode test dizeleri](/unicode-test-strings/) ise zor metinlerin geri kalanını kapsar. Terminalde `nkb tool inspect` bir dosya için aynı şeyi söyler: [nkb tool inspect](/docs/cli/tool/inspect/).
