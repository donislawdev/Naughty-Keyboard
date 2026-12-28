---
title: ดาวน์โหลด
seoTitle: ดาวน์โหลดสำหรับ Windows, macOS และ Linux ไม่ต้องติดตั้ง
description: ดาวน์โหลด Naughty Keyboard สำหรับ Windows, macOS หรือ Linux มีสองโปรแกรมคือพาเลตต์และบรรทัดคำสั่ง ลงลายเซ็นบน Windows และ macOS ไม่ต้องติดตั้ง
lead: สองโปรแกรมสำหรับสามระบบ แตกไฟล์แล้วเปิดใช้ได้เลย ไม่ต้องติดตั้งและไม่ต้องมีอะไรเพิ่ม
source: "4b6358b9610b"
---

## มีรุ่นที่เผยแพร่แล้วหรือยัง

มีแล้ว ทุกรุ่นพร้อมไฟล์อยู่ใน[หน้ารุ่นที่เผยแพร่](https://github.com/donislawdev/Naughty-Keyboard/releases) และรุ่นใหม่ที่สุดอยู่ที่[รุ่นล่าสุด](https://github.com/donislawdev/Naughty-Keyboard/releases/latest)เสมอ โครงการยังใหม่และรูปแบบของแพ็กยังไม่นิ่ง รุ่นถัดไปอาจเปลี่ยนได้ และบันทึกประจำรุ่นจะบอกว่าเปลี่ยนอย่างไร

## ต้องใช้ไฟล์ไหน

`nkb-gui` คือพาเลตต์ หน้าต่างที่พิมพ์ค่าลงในช่องที่คุณอยู่ ส่วน `nkb` คือบรรทัดคำสั่ง แต่ละรุ่นมีไฟล์บีบอัดหนึ่งไฟล์ต่อหนึ่งโปรแกรมและหนึ่งระบบ และ `VERSION` ด้านล่างแทนหมายเลขรุ่น เช่น `0.7.0`

{{< downloads >}}

การพิมพ์ลงในหน้าต่างอื่นใช้ได้บน Windows, macOS และ Linux และแต่ละระบบมีเงื่อนไขของตัวเอง macOS ต้องได้รับสิทธิ์การช่วยการเข้าถึง ส่วน Linux ต้องใช้เซสชัน X11 หรือเซสชัน Wayland ที่มี IBus ทำงานอยู่ รายละเอียดที่เหลืออยู่ในหน้า[ข้อจำกัดของโปรแกรม](/docs/limits/)

## มีตัวติดตั้งสำหรับ Windows ไหม

มี คือ {{< installer >}} ซึ่งมีทั้งสองโปรแกรม ตัวติดตั้งขอสิทธิ์ผู้ดูแลเพราะติดตั้งให้ทุกบัญชีในเครื่อง พาเลตต์จะอยู่ในเมนู Start ในชื่อ Naughty Keyboard และ `nkb` จะถูกเพิ่มใน `PATH` ของระบบ จึงใช้ได้ในเทอร์มินัลใหม่ทุกหน้าต่าง รุ่นใหม่ติดตั้งทับรุ่นเก่าได้ และเมื่อถอนการติดตั้งผ่านการตั้งค่า แอป ค่าที่คุณตั้งไว้จะยังอยู่

## มีส่วนขยายสำหรับเบราว์เซอร์ไหม

มี สำหรับ Chrome {{< oldest-browser "chrome" >}} ขึ้นไป, Microsoft Edge และ Firefox {{< oldest-browser "firefox" >}} ขึ้นไป ส่วนขยายพิมพ์ค่าจากแพ็กเดียวกันลงในช่องบนหน้าเว็บ และไม่ต้องใช้อะไรนอกเบราว์เซอร์ ติดตั้งได้จาก [Chrome เว็บสโตร์](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), [Microsoft Edge Add-ons](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb) หรือ [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/naughty-keyboard/) ทุกรุ่นยังมีส่วนขยายเป็นไฟล์สามไฟล์ด้วย คือ `nkb-extension_VERSION_chrome.zip` สำหรับ Chrome และ Edge, `nkb-extension_VERSION_firefox.zip` สำหรับ Firefox และ `nkb-extension_VERSION_source.tar.gz` ซึ่งเป็นซอร์สโค้ดที่ใช้สร้างทั้งสองไฟล์ [หน้าของส่วนขยาย](/docs/browser-extension/)อธิบายวิธีติดตั้งจากไฟล์เหล่านี้และบอกว่าส่วนขยายอ่านอะไรบ้าง

## ในไฟล์บีบอัดมีอะไร

มีโปรแกรม, `LICENSE`, `README.md` และ `THIRD-PARTY-NOTICES.txt` ซึ่งรวมสัญญาอนุญาตของทุกอย่างในโปรแกรม ไฟล์ไม่ได้อยู่ในโฟลเดอร์ จึงควรแตกแต่ละไฟล์ลงในโฟลเดอร์ของตัวเอง

- **Windows.** โปรแกรมลงลายเซ็นพร้อมประทับเวลา Windows จึงแสดงชื่อผู้เผยแพร่ เปิด `nkb.exe` จากเทอร์มินัลหรือเปิด `nkb-gui.exe`
- **macOS.** แต่ละโปรแกรมเป็นชุดแอป `nkb.app` หรือ `nkb-gui.app` ที่ลงลายเซ็นและผ่านการรับรองจาก Apple โดยมีใบรับรองอยู่ข้างใน ข้างกันมีลิงก์เพื่อให้ใช้ `./nkb` ได้ด้วย เก็บชุดแอปและลิงก์ไว้ด้วยกัน ระบบจะปฏิเสธโปรแกรมที่คัดลอกออกมาจากชุดแอป เพราะลายเซ็นครอบคลุมทั้งชุด
- **Linux.** โปรแกรมไม่ได้ลงลายเซ็น เอกสารรับรองที่มากับทุกรุ่นบอกว่าโปรแกรมมาจากไหน พาเลตต์ต้องใช้เซสชันเดสก์ท็อป X11 หรือ Wayland

## ตรวจสอบไฟล์ที่ดาวน์โหลดอย่างไร

ทุกรุ่นมีค่า SHA-256 ของแต่ละไฟล์และเอกสารรับรองที่ลงลายเซ็นสองฉบับ ฉบับหนึ่งบอกว่าสร้างมาอย่างไร อีกฉบับบอกว่าข้างในมีอะไร หน้า[ตรวจสอบไฟล์ที่ดาวน์โหลด](/docs/verify-a-download/)มีคำสั่งและบอกว่าแต่ละคำสั่งพิสูจน์อะไร

## สร้างจากซอร์สโค้ดอย่างไร

ต้องใช้ [Rust](https://rustup.rs/) {{< rust-version >}} ขึ้นไป

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

จากนั้นบรรทัดคำสั่งจะอยู่ที่ `target/release/nkb` และพาเลตต์อยู่ที่ `target/release/nkb-gui` ส่วน `cargo test --workspace` รันการทดสอบทั้งหมด
