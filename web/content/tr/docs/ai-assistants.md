---
title: Yapay zekâ asistanları için test verili MCP sunucusu
url: /tr/mcp-server/
linkTitle: Yapay zekâ asistanları (MCP)
seoTitle: "MCP server: Claude Code ve Codex için test verileri"
description: Claude Code, VS Code, Codex ya da başka bir yapay zekâ asistanı testlerinizi yazarken formları bozan değerleri Naughty Keyboard'dan alsın.
lead: Testlerinizi yazan yapay zekâ asistanı değerlerini Naughty Keyboard'dan alsın, her birini neyi bozduğu ve doğru çalışan bir uygulamanın ne yaptığıyla birlikte.
source: "91a3ee53c583"
---

## Asistan ne alır?

Ondan bir form alanı için test isteyin, o da değerleri uydurmak yerine paketlerden alabilir. Her değer, genellikle neyi bozduğu ve doğru çalışan bir uygulamanın onunla ne yaptığı bilgisiyle gelir, böylece test yalnızca bir şeyin çökmediğinden fazlasını denetleyebilir. Kimsenin görmediği bir karakter kaçış dizisi olarak gelir, örneğin `\u200b`, ve kodunuza giderken kaybolmaz.

Bağlantı, asistan uygulamalarının çoğunun konuştuğu Model Context Protocol, yani MCP'dir. Uygulama ihtiyaç duyduğunda bilgisayarınızda `nkb mcp` programını başlatır ve işi bitince durdurur.

## Nasıl eklerim?

Naughty Keyboard'un 0.7.0'dan daha yeni bir sürümü gerekir.

1. Komut satırı programı `nkb`'yi [indirin](/download/) ve kalabileceği bir yere koyun, çünkü uygulama yerini aklında tutar.
2. `nkb mcp allow` komutunu çalıştırın. O zamana kadar asistanlar hiçbir şey almaz ve bir kez çalıştırmak tüm uygulamalar için yeterlidir. Paletin ayarlarındaki yapay zekâ asistanları anahtarı da aynı işi görür.
3. Tanıdığı uygulamaları görmek için `nkb mcp config` komutunu, ardından sizinkinin adıyla bir kez daha çalıştırın:

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. İlk satırın dediğini yapın. Çoğu uygulama için yanıt, bir metin parçası ve onun gireceği ayar dosyasının adıdır. `nkb` hiçbir ayarı kendiliğinden değiştirmez.

Claude Desktop, Claude Code, VS Code, Codex, Gemini CLI, Grok Build, Kimi Code ve Qwen Code'u tanır. Bilgisayarınızda MCP sunucusu başlatan başka bir uygulama için `nkb mcp config other` komutu ve argümanını verir.

## Ne isteyebilirim?

Bir insana yazar gibi yazın. Birkaç örnek:

- “Kayıt formundaki e-posta alanı için test yaz. Değerleri Naughty Keyboard'dan al.”
- “Yorum en fazla 255 karakter olabilir. İçine ne yazmalıyım?”
- “Bu iki ad aynı görünüyor ama karşılaştırma başarısız oluyor. Neden?”
- “Bu metinde gizli bir şey var mı?”

Asistan bunun üzerine yedi araçtan birini seçer. Uygulama birini kullanıp kullanamayacağını sorduğunda adlarını görürsünüz:

| Araç | Neyi yanıtlar |
|---|---|
| `list_packs` | Hangi paketler var, her biri ne işe yarar ve hangi alan türlerine uyar |
| `get_values` | `email` ya da `date` gibi bir alan türü için değerler veya tek bir paketin değerleri |
| `find_values` | “leap year” gibi İngilizce kelimelerle bulunan değerler |
| `boundary_values` | Bir sınırın hemen içindeki, tam üstündeki ve hemen dışındaki değerler: uzunluk, sayı aralığı ya da tarih aralığı |
| `inspect_text` | Kimsenin görmediği karakterler dahil, bir metnin içinde ne olduğu |
| `compare_texts` | Aynı görünen iki metnin neden aynı olmadığı |
| `check_pack` | Yazdığınız bir paketin kurallara uyup uymadığı, [`nkb lint`](/docs/cli/lint/) komutunun söylediği gibi |

Bunları gösteren uygulamalarda üç hazır konuşma da vardır: `test_a_field`, `write_field_tests` ve `why_not_equal`. Her biri, alan ve sınırı gibi bilmesi gerekenleri size sorar.

Asistanın yazdığını saklamadan önce okuyun. Bir model yolda bir değeri yine de değiştirebilir. [Görünmez karakter bulucu](/tools/hidden-characters/), kodunun bir satırında gerçekte ne olduğunu gösterir.

Aynısı sizin verdiğiniz bir metnin de başına gelebilir. Model yapıştırdığınızı kopyalarken alışılmadık bir boşluğu kolayca normal boşluğa çevirir ve sizin metinleriniz aynı olmadığı halde aynı olduklarını söyler. Emin olmak için [onları bu sitede karşılaştırın](/tools/compare-two-texts/): o sayfa iki metni de olduğu gibi alır.

## Ne görür ve bunlar nereye gider?

- **Siz izin verene kadar kapalıdır.** `nkb mcp deny` onu yeniden kapatır, zaten çalışan bir uygulama için de.
- **Bilgisayarınızda çalışır** ve hiçbir ağ bağlantısı açmaz. Dosya yazmaz ve asistanın adını verdiği hiçbir dosyayı açmaz.
- **Hiçbir pencereye yazmaz ve panoya dokunmaz.** Yazan komut olan [`nkb send`](/docs/cli/send/) araçlar arasında değildir, yani asistanın bir yerde okuduğu hiçbir metin onu sizin yerinize yazmaya yöneltemez.
- **Asistan yalnızca yerleşik paketleri alır.** Sizin ve ekibinizin paketleri sizde kalır.
- **Bir asistana söyledikleriniz sağlayıcısına gider**, burada incelemesini ya da karşılaştırmasını istediğiniz metin de buna dahildir. Naughty Keyboard bunu değiştirmez.

Uygulama genellikle sunucularının günlüğünü tutar. Asistan bir aracı her kullandığında `nkb` oraya tek satır yazar: hangi araç ve yanıt verip vermediği. Baktırdığınız metin orada asla yer almaz.

## Peki ya saldırıya benzeyen değerler?

Birkaç paket, palette `offensive` olarak işaretlenmiş klasik kaçış karakteri denetimlerini içerir. Asistan onları aynı işaretle ve yalnızca size ait olan ya da test etme izniniz olan sistemlerde kullanma uyarısıyla alır. Bu sizin için de geçerlidir.
