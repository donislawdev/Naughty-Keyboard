---
title: डाउनलोड
seoTitle: Windows, macOS और Linux के लिए डाउनलोड करें
description: Windows, macOS या Linux के लिए Naughty Keyboard डाउनलोड करें। दो प्रोग्राम, पैलेट और कमांड लाइन, Windows और macOS पर साइन किए हुए, बिना इंस्टॉल के।
lead: "तीन सिस्टम के लिए दो प्रोग्राम। आर्काइव खोलें और चलाएँ: कुछ इंस्टॉल नहीं होता और किसी और चीज़ की ज़रूरत नहीं।"
source: "4b6358b9610b"
---

## क्या कोई रिलीज़ आ चुकी है?

हाँ। हर रिलीज़ और उसकी फ़ाइलें [रिलीज़ के पेज](https://github.com/donislawdev/Naughty-Keyboard/releases) पर हैं, और सबसे नई हमेशा [ताज़ा रिलीज़](https://github.com/donislawdev/Naughty-Keyboard/releases/latest) है। प्रोजेक्ट अभी नया है और पैक का फ़ॉर्मेट अंतिम नहीं है: आगे की कोई रिलीज़ उसे बदल सकती है, और उसके नोट बताएँगे कि कैसे।

## मुझे कौन सी फ़ाइल चाहिए?

`nkb-gui` पैलेट है, वह विंडो जो उस फ़ील्ड में वैल्यू टाइप करती है जिसमें आप हैं। `nkb` कमांड लाइन है। हर रिलीज़ में हर प्रोग्राम और हर सिस्टम के लिए एक आर्काइव होता है, और नीचे `VERSION` की जगह रिलीज़ का नंबर आता है, जैसे `0.7.0`:

{{< downloads >}}

दूसरी विंडो में टाइप करना Windows, macOS और Linux पर चलता है, और हर सिस्टम की अपनी शर्तें हैं: macOS को Accessibility की अनुमति चाहिए, और Linux को X11 सेशन या ऐसा Wayland सेशन चाहिए जिसमें IBus चल रहा हो। बाकी बातें [प्रोग्राम की सीमाएँ](/docs/limits/) पेज पर हैं।

## क्या Windows के लिए इंस्टॉलर है?

हाँ, {{< installer >}}, जिसमें दोनों प्रोग्राम हैं। वह एडमिन अधिकार माँगता है क्योंकि वह कंप्यूटर के सभी खातों के लिए इंस्टॉल करता है: पैलेट Start मेन्यू में Naughty Keyboard नाम से दिखता है और `nkb` सिस्टम के `PATH` में जुड़ जाता है, इसलिए हर नए टर्मिनल में चलता है। नई रिलीज़ पुरानी के ऊपर इंस्टॉल होती है, और Settings, Apps से हटाने पर आपकी सेटिंग बनी रहती हैं।

## क्या ब्राउज़र के लिए एक्सटेंशन है?

हाँ, Chrome {{< oldest-browser "chrome" >}} या नए, Microsoft Edge और Firefox {{< oldest-browser "firefox" >}} या नए के लिए। वह इन्हीं पैक की वैल्यू वेब पेज के फ़ील्ड में टाइप करता है और उसे ब्राउज़र के बाहर कुछ नहीं चाहिए। उसे [Chrome Web Store](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), [Microsoft Edge Add-ons](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb) या [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/naughty-keyboard/) से इंस्टॉल करें। हर रिलीज़ में वह तीन फ़ाइलों के रूप में भी है: Chrome और Edge के लिए `nkb-extension_VERSION_chrome.zip`, Firefox के लिए `nkb-extension_VERSION_firefox.zip`, और `nkb-extension_VERSION_source.tar.gz`, वह सोर्स कोड जिससे दोनों बने हैं। [एक्सटेंशन का पेज](/docs/browser-extension/) बताता है कि उसे इन फ़ाइलों से कैसे इंस्टॉल करें और वह क्या पढ़ता है।

## आर्काइव में क्या है?

प्रोग्राम, `LICENSE`, `README.md` और `THIRD-PARTY-NOTICES.txt`, जिसमें प्रोग्राम के हर हिस्से का लाइसेंस है। फ़ाइलें किसी फ़ोल्डर में नहीं हैं, इसलिए हर आर्काइव को उसके अपने फ़ोल्डर में खोलें।

- **Windows.** प्रोग्राम समय की मुहर के साथ साइन किए हुए हैं, इसलिए Windows प्रकाशक का नाम दिखाता है। टर्मिनल से `nkb.exe` चलाएँ या `nkb-gui.exe` खोलें।
- **macOS.** हर प्रोग्राम एक ऐप बंडल है, `nkb.app` या `nkb-gui.app`, जिसे साइन किया गया है और Apple ने notarize किया है, और उसका टिकट अंदर ही है। पास में एक लिंक है ताकि `./nkb` भी चले। बंडल और लिंक को साथ रखें। बंडल से बाहर निकाली गई प्रोग्राम की कॉपी को सिस्टम ठुकरा देता है, क्योंकि साइन पूरे बंडल पर है।
- **Linux.** प्रोग्राम साइन किए हुए नहीं हैं, और वे कहाँ से आए यह हर रिलीज़ के साथ दिए attestation बताते हैं। पैलेट को डेस्कटॉप सेशन चाहिए, X11 या Wayland।

## डाउनलोड की गई फ़ाइल को कैसे जाँचूँ?

हर रिलीज़ में हर आर्काइव का SHA-256 और दो साइन किए हुए attestation होते हैं: एक बताता है कि वह कैसे बना, दूसरा कि हर आर्काइव के अंदर क्या है। [डाउनलोड की जाँच](/docs/verify-a-download/) पेज पर कमांड हैं और यह भी कि हर कमांड क्या साबित करती है।

## सोर्स कोड से कैसे बनाऊँ?

[Rust](https://rustup.rs/) {{< rust-version >}} या नया चाहिए।

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

इसके बाद कमांड लाइन `target/release/nkb` में है और पैलेट `target/release/nkb-gui` में। `cargo test --workspace` सारे टेस्ट चलाता है।
