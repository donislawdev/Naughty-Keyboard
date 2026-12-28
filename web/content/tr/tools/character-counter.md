---
title: Karakter sayacı
url: /tr/araclar/karakter-sayaci/
seoTitle: Karakter sayacı online - boşluklu, boşluksuz, kelime, bayt
description: Bir metnin karakterlerini boşluklu ve boşluksuz, kelimelerini, satırlarını ve baytlarını sayın, bir sınıra sığıp sığmadığını görün. Hiçbir şey gönderilmez.
lead: Bir metin yazın ya da yapıştırın, kaç karakteri, kelimesi ve satırı olduğunu görün. Bir sınır girerseniz tarayıcının, veritabanının ya da bir insanın sayımına göre metnin sığıp sığmadığını da görürsünüz.
webTool: character-counter
source: "b44465917fdb"
---

{{< web-tool >}}

## Hangi sayı neyi sayar?

- **Karakterler** tek olarak gördüğünüz şeylerdir: bir harf, bir rakam, bir boşluk, bir satır sonu. Birkaç parçadan oluşan bir emoji de aksanlı bir harf de tek karakterdir.
- **Boşluksuz** sayıda boşluklar, sekmeler ve satır sonları yoktur.
- **Kelimeler** boşlukların arasında kalan parçalardır. Yani “e-posta” tek kelimedir, tek başına duran bir çizgi de öyle.
- **Satırlar** Enter tuşuyla yaptıklarınızdır. Kutuya sığmak için bölünen uzun bir satır yine tek satırdır.

Sayılar siz yazdıkça değişir. Metin yaklaşık bir milyon karaktere kadar olabilir.

## Başka bir sayaç neden farklı bir sayı verir?

Çünkü programlar sizin gördüğünüzü değil, kendi sakladıklarını sayar. Ekrandaki tek bir karakter içeride birkaç parça olabilir:

| Tek karakter gibi görünen | Kod noktası | UTF-16 birimi | Bayt |
|---|---|---|---|
| a | 1 | 1 | 1 |
| &#xE9; | 1 | 1 | 2 |
| e&#x301;, bir harf ve ayrı bir aksan | 2 | 2 | 3 |
| &#x1F600; | 1 | 2 | 4 |
| &#x1F468;&#x200D;&#x1F469;&#x200D;&#x1F467; | 5 | 8 | 18 |

Ve her program bu yollardan birini seçer:

| Sayma birimi | Kim böyle sayar |
|---|---|
| bir insanın gördüğü karakter | şartnameye “en fazla 50 karakter” yazan kişi |
| kod noktası | PostgreSQL'de `varchar(n)`, Python'da `len()` |
| UTF-16 birimi | tarayıcıda `maxlength`, JavaScript ve Java'da `length`, SQL Server'da `nvarchar(n)` |
| bayt | SQL Server'da `varchar(n)`, PHP'de `strlen()`, Go'da `len()` |

Bu yüzden bir form, arkasındaki veritabanının sonradan kestiği bir metni kabul edebilir. Satır sonu ayrı bir tuzaktır: `maxlength` için tek karakterdir, form gönderilirken ise iki.

## Excel ve Word'de karakter nasıl sayılır?

- **Excel'de** boş bir hücreye **=UZUNLUK(A1)** yazarsanız A1 hücresindeki metnin uzunluğunu boşluklarıyla birlikte görürsünüz. Birçok emoji iki sayılır, [uyumluluk sürümü 2](https://support.microsoft.com/excel/compatibility-versions) olan bir çalışma kitabında ise bir.
- **Word'de** pencerenin altındaki çubukta kelime sayısına tıklayın. Boşluklu ve boşluksuz karakter sayısını ve satır sayısını gösteren küçük bir pencere açılır.

## Formdaki bir sınırı nasıl test ederim?

Bu sayfa bir metnin ne kadar uzun olduğunu söyler. Bir alanın metni nerede kestiğini görmek için tersi gerekir, tam uzunlukta bir metin: biri sınırın hemen altında, biri tam sınırda, biri de üstünde. [Burada oluşturun](/character-limit-test-text/), aynı dört sayma yolu orada da var. Metniniz bir web sayfasından ya da sohbet botundan geldiyse ve sayı fazla yüksek görünüyorsa içinde [görünmez karakterler](/tools/hidden-characters/) arayın.
