---
title: İki metni karşılaştırma
url: /tr/araclar/metin-karsilastirma/
seoTitle: Metin karşılaştırma - iki metin arasındaki gizli fark
description: "İki metin aynı görünüyor ama değil mi? İkisini de yapıştırın ve farklı olan her karakteri Unicode adıyla görün: benzer harfler, gizli boşluklar, işaretler."
lead: Aynı görünen ama farklı sayılan iki metin için. İkisini de yapıştırın, aynı olup olmadıklarını ve farklı olan her karakteri adıyla görün.
webTool: two-texts
source: "dd972eb98cfa"
---

{{< web-tool >}}

## Ne zaman işe yarar?

Gözleriniz “aynı” derken bir program “hayır” dediğinde: doğru yazılmış bir adla oturum açılamaz, arama orada duran kelimeyi bulamaz, bir tablonun iki satırı eşleşmek istemez, bir denetim aynı adı iki kez geçirir. Sıradan bir karşılaştırma satırı işaretler. Bu araç, görünmese bile hangi karakter olduğunu söyler.

## Aynı görünen iki metin neden aynı değildir?

Beş yaygın neden vardır ve araç hangisi olduğunu söyler:

- **İki biçimde yazılmış işaretli harf.** `é` tek bir karakter olabilir ya da `e` ve ardından gelen ayrı bir işaret olabilir. macOS dosya adlarını ikinci biçimde saklar, çoğu klavye ise birincisini yazar.
- **Gizli bir karakter**, örneğin kopyalanan metinle gelen sıfır genişlikli boşluk ya da bölünmez boşluk. [Görünmez karakter bulucu](/tools/hidden-characters/) bunları tek bir metinde bulur ve siler.
- **Başta ya da sonda bir boşluk veya satır sonu**, çoğu zaman kopyalanan bir hücre ya da satırla gelir.
- **Başka bir alfabeden, aynı görünen bir harf.** Kiril harfi `U+0430`, Latin `a` gibi görünür. Bir bankanın sahte adresi böyle yapılır.
- **Aynı karakterin başka bir biçimi**: Japonca klavyeyle yazılmış geniş `Ａ` ya da bir PDF'den kopyalanmış, tek işaret olan `ﬁ`.

## Büyük ve küçük harf fark eder mi?

Evet. Her karakter sayılır, yani `Anna` ile `anna` farklıdır ve araç iki harfi gösterir.

## Metinler ne kadar uzun olabilir?

Her biri en fazla 200.000 karakter. İkisinin ortak yanı azsa işe yarar bir fark listesi yoktur ve araç bir liste çizmek yerine bunu söyler.

## Bunu komut satırından yapabilir miyim?

Evet. `nkb tool compare` iki dosya için aynı yanıtı verir ve çıkış kodu fark olup olmadığını söyler, yani bir betik bunu sorabilir. Bkz. [nkb tool compare](/docs/cli/tool/compare/). Kendi sisteminizin böyle çiftlere nasıl davrandığını test etmek için [look-alike-pairs](/packs/look-alike-pairs/) paketini kullanın.
