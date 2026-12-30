# บันทึกส่งต่องาน Alovira (30 ธ.ค. 2026)

ไฟล์นี้ใช้ส่งต่องานเท่านั้น ให้ลบออกก่อนรวมเข้า `main`

## สถานะ
- 0.12.0 ปล่อยแล้ว งานรุ่นถัดไปอยู่บน branch `next` แตกจาก `main` ที่ a3525be
- CI ของ `main` ที่ค้างดูไว้ (run 52684314224) ผ่านแล้ว ส่วน CI ยังไม่เคยรันกับ `next`
- เจ้าของสั่งหยุดระหว่างงานข้อ 1 ด้านล่าง ยังไม่มีข้อใดใน 5 ข้อที่เสร็จสมบูรณ์

## ทำเสร็จแล้วบน `next`
ชุดแชต AI, tree table, toolbar และ status bar, mentions, emoji, ตัวเลือกสัปดาห์และไตรมาส, tree select,
แบบสอบถาม, ตัวดู JSON, terminal, sunburst, watermark, GIF, spreadsheet, ribbon, `Rewind`,
showcase กลุ่ม Pieces, วิดีโอและรูปใน README กับ `docs/guide/showcase.md`

## เหลือ 5 งาน ตามลำดับที่เจ้าของอนุมัติ
### 1. ตัวตรวจหน้าจออัตโนมัติ `ScreenCheck` (ทำค้างอยู่ เป็นจุดขายของรุ่น)
วาดโปรแกรมโดยไม่เปิดหน้าต่าง ไล่หลายขนาด สว่างและมืด ข้อความปกติและยาวขึ้น 35% แล้วคืนรายการ `Finding`
ชนิด `Flaw`: `Shortened`, `CutOff`, `Overlapping`, `Faint`, `Small`, `Nameless`

มีแล้ว:
- `crates/alovira-shell/src/check.rs` ตัวหลัก และ `tests/check.rs`
- `crates/alovira-shell/src/headless.rs`: `picture_without_text` วาดซ้ำโดยไม่มีข้อความเพื่อวัดความต่างของสี
- `crates/alovira-core/src/text.rs`: `set_longer`, `without_added` และ `TextLayout::is_shortened`
- `crates/alovira-core/src/context/reading.rs`: `describe_scrolling`, `scrolling_areas` ซึ่ง `Scroll` เรียกใช้
- `examples/showcase/src/check.rs`: `cargo run --release -p showcase -- --check [PAGE]` ใช้ราว 26 วินาทีทั้ง 14 หน้า

ผลรอบแรก 332 จุด ยังไม่ได้แก้และยังไม่ได้แยกว่าข้อไหนเตือนผิด หลายข้อซ้ำกันทุกหน้าและทั้งสองธีม:
- ถูกย่อด้วยจุด 242: ส่วนใหญ่คือชื่อแอปในแถบล่างที่ความกว้าง 760 โดย "Waterworks" ถูกย่อแม้ข้อความปกติ
  อีก 8 ชื่อถูกย่อเมื่อข้อความยาวขึ้น ที่เหลือคือข้อความตัวอย่างใน Messages, ชื่อเพลงใน Music,
  "Bird's eye chili" (Nursery), "Empty the back room" (Bakery), "Lens" (Glass)
- อ่านยาก 58 ส่วนใหญ่ในธีมสว่าง: ชื่อแอปที่เลือกในแถบล่าง 2.2 ถึง 2.9, แท็บด้านบน 2.8,
  ข้อความจางในช่องกรอก 2.1, อักษรแถวที่นั่ง Cinema 2.1, ตัวอักษรในรูปประจำตัว Messages 2.0 ถึง 2.3
- กดยาก 32: จุดต่อสายใน Waterworks 11 x 11, แท่งงานใน Bakery สูง 22, "Empty the trash" ใน Files สูง 18
- เลยหน้าต่าง 0, ซ้อนกัน 0, ไม่มีชื่อ 0
- น่าสงสัยว่าเตือนผิด ต้องเปิดรูปดูก่อน: Weather "°F" 1.1 และ "11" 1.3

ยังขาด: คัดผลและแก้ showcase หรือ theme, รวมรายการที่ซ้ำกัน, CHANGELOG (Unreleased),
prelude กับ `crates/alovira/tests/names.rs` ถ้าต้องใส่, เอกสารใน `docs/guide`

### 2. MCP
ให้ AI มองเห็นและกดโปรแกรมที่กำลังพัฒนา อยู่หลัง feature ปิดเป็นค่าเริ่มต้น รับเฉพาะการเชื่อมต่อในเครื่อง
และตรวจข้อมูลที่รับเข้า ยังไม่ได้เริ่ม

### 3. WebP
รวมภาพเคลื่อนไหว อยู่หลัง feature เจ้าของยอมให้เพิ่ม crate ภายนอก 1 ตัว (ที่มองไว้: `image-webp`)
ตัวอ่าน GIF ที่ใช้เป็นแบบได้อยู่ที่ `crates/alovira-widgets/src/moving/gif.rs` ยังไม่ได้เริ่ม

### 4. เว็บ (wasm32)
อ่านโค้ดไว้บ้างแล้ว ยังไม่ได้แก้ จุดที่ต้องเปลี่ยน:
- `crates/alovira-shell/src/host/app.rs` `run_program` ใช้ `std::thread::spawn` โหลดฟอนต์และ instance
- `host/shown/opening.rs`, `host/pace.rs`, `host/spare.rs`, `dialogs.rs` ใช้ `Instant::now`, เธรด หรือ `pollster`
- `crates/alovira-wgpu/src/renderer/setup.rs` มีทางของ wasm แล้ว, wgpu ยังไม่ได้เปิด feature ของเว็บ
- ฟอนต์ต้องมากับโปรแกรม เพราะเบราว์เซอร์ไม่มีฟอนต์ของระบบให้อ่าน

### 5. มือถือ Android และ iOS
ยังไม่ได้เริ่ม เครื่องเดิมไม่มี Android SDK/NDK และไม่มี Mac ข้อไหนทดสอบไม่ได้ต้องบอกตรงๆ

จากนั้น: เอกสาร, CHANGELOG, ตรวจทั้งโปรเจกต์แบบ CI, อ่าน diff ทั้งหมด

## ผลตรวจล่าสุด
- ก่อนเริ่มตัวตรวจหน้าจอ: เทสต์ทั้งโปรเจกต์ผ่าน 1220 ล้มเหลว 0 ข้าม 13, clippy และเอกสารสะอาด
- หลังเพิ่มตัวตรวจ: เทสต์ `check` ผ่าน 5, เทสต์ข้อความใน core ผ่าน 54, clippy ของ core, shell และ showcase สะอาด, fmt ผ่าน
- ยังไม่ได้รันหลังเพิ่มตัวตรวจ: เทสต์ทั้งโปรเจกต์, clippy แบบ `--all-features`, เอกสาร, ความเร็ว
- รันได้เฉพาะ CI: Rust 1.92, semver, เทสต์ที่เปิดหน้าต่าง

## คำสั่งตรวจแบบ CI
```
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked
python crates/alovira-icons/convert.py --check
cargo test --workspace --all-features --locked --no-fail-fast
cargo test -p alovira --test names --locked
```

## สิ่งที่เจ้าของตัดสินใจไว้
- เลขรุ่นถัดไปเจ้าของเป็นคนเลือก ปล่อยรุ่นและติด tag เมื่อสั่งเท่านั้น และปล่อยผ่าน CI เท่านั้น
- commit เล็กและถี่ แต่ละอันต้องเป็นขั้นจริงที่ build ผ่าน
- งานใหม่ไม่ผูกกับประเทศไทย ยกเว้นแผนที่ใน showcase และวิดีโอ ซึ่งต้องเป็นแผนที่จริงของไทยและกรุงเทพฯ
- ไม่ทำผิวไม้ โลหะ หรือลายเม็ด และ showcase ต้องมีหน้าตาของตัวเอง
- README สั้น มีหัวข้อ "Versions" วิดีโอ และรูปเด่น 10 รูป ที่เหลืออยู่ใน `docs/guide/showcase.md`
- ห้ามดึงแผนที่จาก `tile.openstreetmap.org` แบบอัตโนมัติ วิดีโอใช้ OpenFreeMap
- เจ้าของยังต้องลองสแกน PromptPay ด้วยแอปธนาคารจริงเอง
