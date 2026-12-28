---
title: Text s 1000 znaky nebo jakoukoli přesnou délkou
url: /cs/navody/text-1000-znaku/
linkTitle: Text přesné délky
seoTitle: Text 1000 znaků - generátor textu přesné délky
description: Zkopírujte si text s přesně 10, 50, 100, 255, 500 nebo 1000 znaky, nebo vytvořte text až do 100 000 znaků a otestujte limit pole i místo, kde řeže.
lead: "K otestování limitu znaků potřebujete texty přesné délky: jeden těsně pod limitem, jeden přesně na něm a jeden o znak delší. Vytvořte si tu text jakékoli délky, nebo zkopírujte hotový pro nejběžnější limity."
webTool: text-of-length
source: "e03aa62b7bad"
---

{{< web-tool >}}

## Jak otestuji limit znaků?

Třemi délkami: o jeden méně než limit, přesně limit a o jeden více. Je to analýza hraničních hodnot použitá na délku a vada se skrývá na okraji: pole, které uloží 49 a 50 znaků a 51 tiše ořízne, vypadá v pořádku s každým kratším textem. První dva musí pole uložit celé. Třetí může odmítnout se zprávou nebo může na limitu viditelně přestat text přijímat, ale nikdy nesmí uložit oříznutou hodnotu a neříct to.

## Co je counterstring?

Text z čísel a hvězdiček, například `*3*5*7*10*`, kde každé číslo udává pozici hvězdičky, která za ním následuje. Když pole text ořízne, poslední číslo řekne kde: uložená hodnota končící na `*48*` znamená, že si pole nechalo 48 znaků. Každý text níže je counterstring přesně uvedené délky.

## 10 znaků

{{< limit-text 10 >}}

## 50 znaků

{{< limit-text 50 >}}

## 100 znaků

{{< limit-text 100 >}}

## 255 znaků

{{< limit-text 255 >}}

## 500 znaků

{{< limit-text 500 >}}

## 1000 znaků

{{< limit-text 1000 >}}

## Je 50 znaků vždycky 50?

Ne. „50 znaků“ je pro každou část aplikace jiné číslo. `maxlength` prohlížeče počítá jednotky UTF-16, takže emoji jsou dvě. Sloupec databáze může počítat znaky nebo bajty a písmeno mimo ASCII, třeba ř, má dva bajty nebo víc. Člověk počítá, co vidí. Stejných 50 znaků z různých písmen:

{{< limit-fills >}}

Pole, které uloží padesát písmen `a` a některý z ostatních textů ořízne, vám prozradilo, co doopravdy počítá. [nkb boundary](/docs/cli/boundary/) vysvětluje, která část aplikace počítá co.

## Jak získám text pro jiný limit?

V paletě přijme **Length limit** v okně s hodnotami jakýkoli limit, počítaný ve znacích, kódových bodech, jednotkách UTF-16 nebo bajtech. Zkratky pak jeho hodnoty píšou jednu po druhé: písmena, vícebajtové znaky, emoji a counterstringy. Na příkazovém řádku:

```console
$ nkb boundary --max-length 72 --format lines
```

Texty na této stránce pocházejí ze stejné funkce, takže jsou přesně ty, které píše paleta. Další hodnoty, které stojí za to v textovém poli vyzkoušet, uvádějí [testovací případy pro textové pole](/test-cases-for-a-text-field/).
