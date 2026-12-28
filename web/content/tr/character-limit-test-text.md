---
title: 1000 karakterlik metin ya da tam istediğiniz uzunluk
url: /tr/kilavuzlar/1000-karakterlik-metin/
linkTitle: Tam uzunlukta metin
seoTitle: 1000 karakterlik metin - alan sınırını test etmek için
description: Tam 10, 50, 100, 255, 500 ya da 1000 karakterlik bir metin kopyalayın veya 100.000 karaktere kadar metin oluşturun, bir alanın nerede kestiğini görün.
lead: "Karakter sınırını test etmek için tam uzunlukta metinler gerekir: biri sınırın hemen altında, biri tam sınırda, biri de sınırı bir karakter aşan. Burada istediğiniz uzunlukta bir metin oluşturun ya da en yaygın sınırlar için hazır olanı kopyalayın."
webTool: text-of-length
source: "e03aa62b7bad"
---

{{< web-tool >}}

## Karakter sınırını nasıl test ederim?

Üç uzunlukla: sınırın bir eksiği, tam sınır ve bir fazlası. Bu, uzunluğa uygulanan sınır değer analizidir ve kusur kenarda saklanır: 49 ve 50 karakteri saklayıp 51'i sessizce kesen bir alan, daha kısa her metinle doğru görünür. Alan ilk ikisini eksiksiz saklamalıdır. Üçüncüsünü bir mesajla reddedebilir ya da sınırda metin almayı görünür biçimde bırakabilir, ama kesilmiş bir değeri söylemeden asla saklamamalıdır.

## Counterstring nedir?

`*3*5*7*10*` gibi, sayılardan ve yıldızlardan oluşan bir metindir. Her sayı, ardından gelen yıldızın konumudur. Bir alan metni kestiğinde son sayı nerede kestiğini söyler: `*48*` ile biten kayıtlı bir değer, alanın 48 karakter sakladığı anlamına gelir. Aşağıdaki her metin, tam belirtilen uzunlukta bir counterstring'dir.

## 10 karakter

{{< limit-text 10 >}}

## 50 karakter

{{< limit-text 50 >}}

## 100 karakter

{{< limit-text 100 >}}

## 255 karakter

{{< limit-text 255 >}}

## 500 karakter

{{< limit-text 500 >}}

## 1000 karakter

{{< limit-text 1000 >}}

## 50 karakter her zaman 50 midir?

Hayır. “50 karakter” bir uygulamanın her parçası için başka bir sayıdır. Tarayıcının `maxlength` özelliği UTF-16 birimlerini sayar, yani bir emoji iki sayılır. Bir veritabanı sütunu karakter ya da bayt sayabilir ve ASCII dışındaki bir harf, örneğin ğ, iki bayt ya da daha fazladır. İnsan ise gördüğünü sayar. Farklı harflerden oluşan aynı 50 karakter:

{{< limit-fills >}}

Elli tane `a` harfini saklayıp diğer metinlerden birini kesen bir alan, size gerçekte neyi saydığını söylemiştir. [nkb boundary](/docs/cli/boundary/) uygulamanın hangi parçasının neyi saydığını açıklar.

## Başka bir sınır için metni nasıl elde ederim?

Paletteki değerler penceresinde bulunan **Length limit**, karakter, kod noktası, UTF-16 birimi ya da bayt olarak sayılan her sınırı kabul eder. Ardından kısayollar değerleri tek tek yazar: harfler, çok baytlı karakterler, emoji ve counterstring'ler. Komut satırından:

```console
$ nkb boundary --max-length 72 --format lines
```

Bu sayfadaki metinler aynı işlevden gelir, yani paletin yazdıklarıyla birebir aynıdır. Bir metin alanında denemeye değer diğer değerler için [metin alanı için test case örnekleri](/test-cases-for-a-text-field/) sayfasına bakın.
