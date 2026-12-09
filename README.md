<p align="center">
  <img src="https://github.com/linux-krd/pere/blob/main/ui/klogo.png" alt="کورد لینوکس (قەزوان)" width="320">
</p>





# شیعرە کوردییەکان — Kurdish Poets

ئەپێکی دێسکتۆپی ئۆفلاین بۆ خوێندنەوەی شیعری شاعیرە کوردەکان، بۆ **دێبیان و ئوبونتو**.
بەرهەمی [linux.krd](https://www.linux.krd) و بەپشتبەستن بە بنکەدراوەی [allekok.ir](https://allekok.ir).

> An offline desktop app (Tauri 2 + Rust + SQLite) for reading Kurdish poetry on Debian/Ubuntu.
> About 140 poets, 259 books and 12,000 poems, bundled inside the app.

---

## تایبەتمەندییەکان

- هەموو شاعیرەکان لە لاپەڕەی سەرەکی، بە وێنەی بازنەیی و ناو
- هەر شاعیرێک: کتێبەکان و شیعرەکانی، خوێندنەوە، پێشوو / دواتر
- گەڕان بە **دوو فلتەر**: ناوی شاعیران، یان نووسراوەی شیعرەکان
- نیشانەکردنی شیعر (ئایکۆنی نیشانەکراوەکان لە سەرەوە)
- سێ پێست: **خۆڵەمێشی، شین، کاهی** — هەرکامیان بە دۆخی **ڕۆژ / شەو / خۆکار**
- سێ فۆنت: **ساحل، وەزیر (Vazirmatn)، IBM Plex Sans Arabic**، و قەبارەی نووسین
- وێنەی شاعیرەکان لە `allekok.ir` دادەبەزێت (یەکجار، دواتر ئۆفلاین)
- شیعرەکان لەناو خودی ئەپەکەن؛ ئینتەرنێت پێویست نییە (تەنها بۆ وێنەکان)

  
![](https://github.com/linux-krd/pere/blob/main/ui/001126.png)
![](https://github.com/linux-krd/pere/blob/main/ui/001136.png.png)

## دامەزراندن (نصب)

١. فایلی `.deb` لە بەشی **[Releases](../../releases)** دابەزێنە.

٢. لە تێرمیناڵ:

```bash
sudo apt install ./kurdish-poets_1.0.0_amd64.deb
```


ئەپەکە لە مێنیوی سیستەم بە ناوی **Kurdish Poets** دەبینیت.

### لابردن

```bash
sudo apt remove kurdish-poets
```

### داواکارییەکان

- دێبیان 12 / ئوبونتو 22.04 یان نوێتر (`libwebkit2gtk-4.1` پێویستە؛ `apt` خۆی دایدەمەزرێنێت)
- ٦٤ بیت (amd64)

## وێنەی شاعیرەکان

ئەپەکە بە شێوەی بنەڕەتی تەنها یەکەم پیتی ناو نیشان دەدات. بۆ وێنەکان:

١. دوگمەی **کتێب** (سەرەوە، لای ڕاست) بکەوە بۆ ڕێکخستنەکان
٢. **دابەزاندنی وێنەکان لە allekok.ir** دابگرە

وێنەکان لێرە هەڵدەگیرێن: `~/.local/share/ir.kurdish.poets/portraits/`

ئەگەر وێنەکان نەهاتن:

- لۆگ: `~/.local/share/ir.kurdish.poets/portraits.log`
- ڕێکخستنی ناونیشانەکان: `~/.local/share/ir.kurdish.poets/images.json`
  (نموونەی ناونیشان: `https://allekok.ir/style/img/poets/profile/profile_{id}.jpg`)

## بونیادنان لە سەرچاوە (Build)

پێویستەکان: Rust (`1.92`+)، Node.js، و ئەم پاکێجانە:

```bash
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev \
  libsoup-3.0-dev libjavascriptcoregtk-4.1-dev librsvg2-dev libssl-dev
```

```bash
git clone https://github.com/<USER>/<REPO>.git
cd <REPO>/src-tauri
npm i -g @tauri-apps/cli@2        # یان: cargo install tauri-cli --version "^2"
tauri build --bundles deb
# ئەنجام: src-tauri/target/release/bundle/deb/*.deb
```

بۆ تاقیکردنەوە: `tauri dev`

## بنکەدراوەی شیعرەکان

شیعرەکان لە `src-tauri/resources/poems.db` هەن (SQLite). ئەگەر زیپی شیعرەکانت گۆڕی:

```bash
python3 tools/build_db.py شیعرەکان.zip src-tauri/resources/poems.db
```

پێکهاتەی زیپ: `شاعیر / کتێب / ژمارە. ناونیشان` — هەر فایلێک سەرەتایەکی هەیە (`شاعیر:`، `کتێب:`، `سەرناو:`، ...) پاشان دێڕی بەتاڵ و دەقی شیعرەکە.

## پێکهاتەی پڕۆژە

```
ui/                 ڕووکار (HTML / CSS / JS، بێ framework)
  fonts/            ساحل، وەزیر، IBM Plex Sans Arabic
src-tauri/          بەشی Rust (گەڕان، بنکەدراوە، دابەزاندنی وێنە)
  resources/        poems.db
  icons/            ئایکۆنی دێسکتۆپ (peře)
tools/build_db.py   دروستکردنی poems.db لە زیپەکە
```

## دیزاین و سوپاس

- **ئەپ و لۆگۆ:** [linux.krd](https://www.linux.krd)
- **دەقی شیعرەکان و وێنەی شاعیرەکان:** [allekok.ir](https://allekok.ir) — مافی شیعرەکان بۆ خاوەنەکانیانە
- **فۆنتەکان:** [Sahel](https://github.com/rastikerdar/sahel-font)، [Vazirmatn](https://github.com/rastikerdar/vazirmatn)، [IBM Plex Sans Arabic](https://github.com/IBM/plex) — هەرسێکیان لەژێر مۆڵەتی SIL OFL
- **ئایکۆنەکان:** نیشانەکراوەکان (bookmark) لە SVG Repo
- **بە یارمەتی کڵاود، دیپ سیک، فیگ‌کرافت و فتۆکرافت**
