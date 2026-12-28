---
title: تنزيل
seoTitle: تنزيل البرنامج لأنظمة Windows وmacOS وLinux دون تثبيت
description: نزّل Naughty Keyboard لأنظمة Windows أو macOS أو Linux. برنامجان هما اللوحة وسطر الأوامر، موقّعان على Windows وmacOS، ولا يحتاجان إلى تثبيت.
lead: "برنامجان لثلاثة أنظمة. فك ضغط الأرشيف وشغّل البرنامج: لا يُثبَّت شيء ولا يلزم شيء آخر."
source: "4b6358b9610b"
---

## هل صدر أي إصدار بعد؟

نعم. كل الإصدارات وملفاتها في [صفحة الإصدارات](https://github.com/donislawdev/Naughty-Keyboard/releases)، والأحدث دائمًا هو [آخر إصدار](https://github.com/donislawdev/Naughty-Keyboard/releases/latest). ما زال المشروع في بدايته وصيغة الحزم ليست نهائية: قد يغيّرها إصدار لاحق، وستشرح ملاحظاته كيف.

## أي ملف أحتاج؟

`nkb-gui` هو اللوحة، أي النافذة التي تكتب قيمة في الحقل الذي أنت فيه. و`nkb` هو سطر الأوامر. لكل إصدار أرشيف واحد لكل برنامج ولكل نظام، وكلمة `VERSION` أدناه تحل محل رقم الإصدار، مثل `0.7.0`:

{{< downloads >}}

تعمل الكتابة في النوافذ الأخرى على Windows وmacOS وLinux، ولكل نظام شروطه: يحتاج macOS إلى إذن «تسهيلات الاستخدام»، ويحتاج Linux إلى جلسة X11 أو جلسة Wayland يعمل فيها IBus. وتشرح صفحة [حدود البرنامج](/docs/limits/) بقية التفاصيل.

## هل يوجد مثبّت لنظام Windows؟

نعم، {{< installer >}}، ويضم البرنامجين. يطلب صلاحيات المسؤول لأنه يثبّت لكل الحسابات على الحاسوب: تظهر اللوحة في قائمة «ابدأ» باسم Naughty Keyboard، ويُضاف `nkb` إلى `PATH` الخاص بالنظام، فيعمل في كل نافذة أوامر جديدة. يُثبَّت الإصدار الأحدث فوق القديم، وعند إلغاء التثبيت من الإعدادات ثم التطبيقات تبقى إعداداتك محفوظة.

## هل توجد إضافة للمتصفح؟

نعم، لمتصفح Chrome بالإصدار {{< oldest-browser "chrome" >}} أو أحدث، وMicrosoft Edge، وFirefox بالإصدار {{< oldest-browser "firefox" >}} أو أحدث. تكتب الإضافة قيم الحزم نفسها في حقل على صفحة ويب ولا تحتاج إلى شيء خارج المتصفح. ثبّتها من [سوق Chrome الإلكتروني](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc) أو من [إضافات Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb) أو من [إضافات Firefox](https://addons.mozilla.org/firefox/addon/naughty-keyboard/). ويحملها كل إصدار أيضًا في ثلاثة ملفات: `nkb-extension_VERSION_chrome.zip` لمتصفحي Chrome وEdge، و`nkb-extension_VERSION_firefox.zip` لمتصفح Firefox، و`nkb-extension_VERSION_source.tar.gz` وهو الشيفرة المصدرية التي بُني منها الاثنان. وتشرح [صفحة الإضافة](/docs/browser-extension/) كيف تثبّتها من هذه الملفات وماذا تقرأ.

## ماذا يوجد في الأرشيف؟

البرنامج و`LICENSE` و`README.md` و`THIRD-PARTY-NOTICES.txt` الذي يحمل رخصة كل ما في البرنامج. الملفات ليست داخل مجلد، لذلك فك ضغط كل أرشيف في مجلد خاص به.

- **Windows.** البرنامجان موقّعان بختم زمني، فيعرض Windows اسم الناشر. شغّل `nkb.exe` من نافذة أوامر أو افتح `nkb-gui.exe`.
- **macOS.** كل برنامج حزمة تطبيق، `nkb.app` أو `nkb-gui.app`، موقّعة وموثّقة من Apple، وتذكرة التوثيق بداخلها. وبجانبها رابط ليعمل `./nkb` أيضًا. أبقِ الحزمة والرابط معًا. يرفض النظام نسخة من البرنامج أُخرجت من حزمتها، لأن التوقيع يشمل الحزمة كلها.
- **Linux.** البرنامجان غير موقّعين، والشهادات المرفقة بكل إصدار تقول من أين أتيا. تحتاج اللوحة إلى جلسة سطح مكتب، X11 أو Wayland.

## كيف أتحقق من ملف نزّلته؟

يذكر كل إصدار قيمة SHA-256 لكل أرشيف، وشهادتين موقّعتين: إحداهما عن كيفية بنائه والأخرى عن محتوى كل أرشيف. تجد الأوامر وما يثبته كل منها في صفحة [التحقق من ملف منزّل](/docs/verify-a-download/).

## كيف أبنيه من الشيفرة المصدرية؟

تحتاج إلى [Rust](https://rustup.rs/) بالإصدار {{< rust-version >}} أو أحدث.

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

بعد ذلك تجد سطر الأوامر في `target/release/nkb` واللوحة في `target/release/nkb-gui`. ويشغّل `cargo test --workspace` كل الاختبارات.
