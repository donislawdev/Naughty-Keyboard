+++
source = "e20a421c1dc0"
title = "Naughty Keyboard: formları bozan test verileri"
description = "Zor test değerlerini tek bir kısayolla istediğiniz alana yazın: görünmez boşluklar, imkânsız tarihler, formüller, uzun metinler. Ücretsiz ve çevrimdışı."

[hero]
eyebrow = "GUI + CLI"
title = "Formunuz çalışıyor."
turn = "Ta ki biri bunu yazana kadar."
lead = "**Naughty Keyboard**, sıradaki zor değeri tek bir kısayolla önünüzdeki alana yazar. {packs} pakette {values} değer var ve her biri genellikle neyi bozduğunu, doğru çalışan bir uygulamanın ise ne yaptığını söyler."
facts = [
  "Ücretsiz ve açık kaynak, GPL-3.0",
  "Telemetri yok, ağ bağlantısı yok",
  "Windows, macOS ve Linux'ta yazar",
]
chord_says = "sıradaki değeri yazar"
rows_label = "Dört değer ve bir forma yaptıkları"
rows = [
  { ref = "magic-values/word-null", says = "boş olarak geri gelir" },
  { ref = "export-breakers/formula-equals", says = "formül olarak dışa aktarılır" },
  { ref = "dates-impossible/feb-30", says = "2 Mart'a kayar" },
  { ref = "whitespace/trailing-space", says = "hesap bulunamadı" },
]

[tools]
eyebrow = "Çevrimiçi araçlar"
title = "Metninizi hemen burada denetleyin, kurulum yok"
text = "Gizli karakterleri bulun, görünenleri sayın, aynı görünen iki metni karşılaştırın ya da tam istediğiniz uzunlukta bir metin oluşturun. Araçlar tarayıcınızda çalışır ve metin sayfadan çıkmaz."

[catalogue]
eyebrow = "Katalog"
title = "Formunuzun hiç görmediği değerler"
text = "Zekice değiller, gizli de değiller. Çoğu gerçek kullanıcılardan ve gerçek verilerden geliyor, birkaçı klasik kaçış karakteri denetimi, ve sıkıcı olduğu için kimse bunları elle yazmıyor."
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "Metin alanı için test case örnekleri, değer değer" }

[steps]
eyebrow = "Nasıl çalışır"
title = "Üç adım, ve imleç alandan çıkmaz"
items = [
  { title = "Bir alana tıklayın", text = "Herhangi bir uygulamada: tarayıcı, masaüstü programı, terminal." },
  { title = "Basın", chord = "Alt+Shift+N", text = "Palet satırı temizler ve paketin sıradaki değerini yazar. Klavye odağını hiçbir zaman almaz, bu yüzden imleç bıraktığınız yerde kalır." },
  { title = "Sonuca bakın", text = "Bir değer bir şeyi bozduğunda [[Alt+Shift+B]] hata kaydı için bir rapor bloğu kopyalar: hangi değer, nasıl yazıldı, ne kadar büyük ve tamamı ulaştı mı." },
]

[packs]
eyebrow = "{packs} paket, {values} değer"
title = "Test ettiğiniz şeye göre bir paket seçin"
text = "Her değer genellikle neyi bozduğunu ve doğru çalışan bir uygulamanın ne yaptığını söyler. Paketler CC BY 4.0 lisansıyla ücretsiz kullanılabilir."
link = "Tüm paketler ve değerler"

[cli]
eyebrow = "Komut satırı"
title = "Betikler için de tasarlandı"
text = "`nkb`, istediğiniz paketi JSON, CSV ya da her satırda bir değer olarak, kaçışlı veya ham biçimde yazdırır. Değerler standart çıktıya, rapor ise hata çıktısına gider, yani yönlendirilen dosyada yalnızca değerler olur. Her komutun, bir pipeline'ın karar verebileceği çıkış kodları vardır."
link = "Tüm komutlar ve seçenekler"
terminal_title = "nkb emit"
terminal = """
$ nkb emit magic-values --format lines > magic-values.txt
nkb emit: 12 values, 47 code points, 47 bytes
$ head -4 magic-values.txt
no
null
true
NaN"""

[promises]
eyebrow = "Asla yapmadıkları"
title = "Başka pencerelere yazan bir araç güveni hak etmeli"
text = "Her madde bir sözdür ve çoğunu depodaki bir test korur: söz tutulmazsa derleme başarısız olur."
link = "Ne okur, ne yazar ve nasıl denetlenir"
items = [
  { title = "Ağ bağlantısı yok", text = "Telemetri yok, güncelleme denetimi yok, çalışırken hiçbir şey indirilmez." },
  { title = "Pencere içeriğini okumaz", text = "Yalnızca odaktaki denetimin türünü ve ait olduğu programın dosya adını okur. Bir başlığı, metni ya da değeri asla okumaz." },
  { title = "Pano yalnızca siz isteyince", text = "Rapor bloğu, pano modu ve Copy düğmeleri panoya yazar, Tools penceresindeki bir kutu da siz bir şey yapıştırınca panoyu okur, her zaman bir tuştan ya da tıklamadan sonra. Sizin yerinize başka bir programa asla bir şey yapıştırmaz." },
  { title = "Klavyeyi dinlemez", text = "Kısayolları sisteme kayıtlıdır ve sistem yalnızca bu birleşimleri bildirir, başka hiçbir tuşu değil." },
  { title = "Yönetici hakkı yok", text = "Bunu istemez ve kendi yetkisini yükseltmez." },
  { title = "Bir paket ya bütünüyle geçerlidir ya da hiç", text = "Paket dosyası okunmadan önce denetlenir ve herhangi bir hatada reddedilir." },
]

[cta]
title = "Kullanıcılarınızdan önce siz bulun"
text = "Ücretsiz, hesapsız, telemetrisiz. Palet ve komut satırı, Windows, macOS ve Linux için."
+++
