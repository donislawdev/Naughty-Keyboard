---
title: Metin alanı için test case örnekleri
url: /tr/kilavuzlar/metin-alani-test-case-ornekleri/
seoTitle: Metin alanı için test case örnekleri - gerçek değerler
description: "Bir metin alanı için test case örnekleri, değer değer: boş ve görünmez girişler, uzunluk sınırları, Unicode, sayılar, tarihler ve dışa aktarma."
lead: Bir metin alanı yalnızca formun tasarlandığı değerle değil, gerçekten alacağı değerlerle test edilir. İşte durumlar, her biri gerçek bir değerle ve o değerin genellikle bozduğu şeyle.
source: "aa22de773741"
---

## Bir metin alanı neyle test edilmeli?

Formun düşünüldüğü adın yanında, kullanıcıların ve verilerin gerçekten koyduklarıyla: hiçbir şey, kimsenin görmediği boşluklar, tam uzunluk sınırında bir değer ve onu biraz aşan bir değer, ASCII dışındaki harfler, başka biçimde yazılmış sayılar ve tarihler, bir ayrıştırıcının başka bir şey olarak okuduğu kelimeler ve yalnızca dışa aktarmada sorun çıkaran karakterler. Aşağıdaki bölümler bunları tek tek ele alır. Her değer, genellikle neyi bozduğuyla birlikte [katalogdan](/packs/) gelir ve doğru çalışan bir uygulamanın ne yaptığına götürür.

## Her değerden sonra neyi denetlerim?

Her seferinde aynı beş şeyi:

1. **Yazıldığı gibi kaydedildi mi?** Kaydı yeniden açın ve karşılaştırın.
2. **Tarayıcı ile sunucu aynı fikirde mi?** Formun kabul edip sunucunun reddettiği bir değer, ya da tersi, en sık rastlanan bulgulardandır.
3. **Mesaj sorunu söylüyor mu?** Bir karakter fazla olan bir değer için “Geçersiz giriş” demek başlı başına bir kusurdur.
4. **Bütün yolculuğa dayanıyor mu?** Arayın, düzenleyin, bir listede görüntüleyin.
5. **Dışa aktarmaya dayanıyor mu?** Uygulamanın ürettiği CSV'yi ya da tabloyu açın.

## Boş, boşluklar ve görünmez karakterler

Boş ile dolu arasındaki sınırı test edin. Boşlukları bir tarafta silip öbür tarafta silmeyen bir alan, bir katman için boş, sonraki için dolu bir değerle kalır.

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

Elinizdeki bir metnin böyle bir karakter saklayıp saklamadığını [görünmez karakter bulucu](/tools/hidden-characters/) gösterir.

## Uzunluk ve sınırlar

Sınırın bir karakter altını, tam sınırı ve bir üstünü, sonra da sınırı çok aşan bir değeri test edin. Sınırın karakter mi bayt mı saydığına bakın: UTF-8'de ASCII dışındaki bir harf bir karakter ve iki bayt ya da daha fazladır. [Tam uzunlukta metin](/character-limit-test-text/) sayfasında kopyalamaya hazır metinler var.

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## ASCII dışındaki harfler ve Unicode

Kullanıcılarınızın adlarındaki harfleri ve metnin sayılma, karşılaştırılma ya da çizilme biçimini değiştiren karakterleri test edin.

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## Ayrıştırıcının başka bir şey olarak okuduğu kelimeler

Alan ile veritabanı arasındaki bir program için “değer yok”, “yanlış” ya da “sayı değil” anlamına gelen kelimeleri test edin.

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## Sayılar

Alanın kabul ettiği en küçük ve en büyük değeri ve hemen dışındaki sayıları, sayı türünün uçlarını, kimsenin beklemediği yerde negatif bir değeri ve başka bir ülkedeki gibi yazılmış sayıları test edin. Kendi alanınızın sınırları için değerleri [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers) oluşturur.

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## Tarihler

Alanın kabul ettiği ilk ve son günü ve hemen dışındaki günleri, var olmayan tarihleri, iki biçimde okunabilen tarihleri ve alışılmış aralığın dışındaki yılları test edin. Kendi alanınızın aralığı için değerleri [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates) oluşturur.

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## Yalnızca dışa aktarmada bozulan değerler

Formdan sonra ne olduğunu test edin. Doğrulamadan geçen bir değer, uygulamanın dışa aktardığı dosyayı ve onu açan kişinin tablosunu yine de bozabilir.

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## Dosya adları

Değeri dosya adına dönüşen bir alanı, dosya sisteminin reddettiği ya da başka biçimde okuduğu adlarla test edin.

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## Hepsini hızlıca nasıl denerim?

Paletle, her değer için bir kısayol: alana tıklayın, {{< kbd "Alt+Shift+N" >}} tuşlarına basın, sonuca bakın ve sonraki için yeniden basın. Bir değer bir şeyi bozduğunda {{< kbd "Alt+Shift+B" >}} hata kaydı için bir rapor bloğu kopyalar. [İlk adımlar](/docs/getting-started/) yaklaşık iki dakika sürer.

Otomatik bir test için `nkb emit`, istediğiniz paketi JSON, CSV ya da her satırda bir değer olarak yazdırır:

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

Katalogda {{< count "pack" >}} pakette {{< count "value" >}} değer var ve [paket sayfaları](/packs/) hepsini gösterir.
