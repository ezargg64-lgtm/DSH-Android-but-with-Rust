<div align="center">

<img src="docs/screenshots/hero.webp" width="100%" alt="DSH Android but with Rust — agent DeepSeek Harness yang berjalan langsung di HP Android">

# DSH Android but with Rust

Tanpa root, tanpa Termux, tanpa komputer: [DeepSeek Harness](https://github.com/deepseek-ai/deepseek-harness) (dsh) berjalan langsung di HP Android, dengan hot path pemrosesan layar yang dipindah ke Rust.

![Android](https://img.shields.io/badge/Android-10%2B-34A853?style=flat-square&logo=android&logoColor=white)
![ABI](https://img.shields.io/badge/ABI-arm64--v8a-555?style=flat-square)
![Engine](https://img.shields.io/badge/engine-dsh%200.2.2%20%C2%B7%20Node%2024-4D6BFE?style=flat-square)
![Rust](https://img.shields.io/badge/rust-dsh--core%20%2B%20JNI-DEA584?style=flat-square&logo=rust&logoColor=white)
[![Rust CI](https://img.shields.io/github/actions/workflow/status/ezargg64-lgtm/DSH-Android-but-with-Rust/rust.yml?style=flat-square&label=rust%20ci)](../../actions/workflows/rust.yml)
![License](https://img.shields.io/badge/license-Apache--2.0-blue?style=flat-square)

**[Bedanya dari upstream](#bedanya-dari-upstream)** • **[Status](#status-verifikasi)** • **[Keamanan](#keamanan--izin)** • **[Build dari source](#build-dari-source)** • **[Roadmap](#roadmap)**

</div>

---

## Apa ini?

Fork dari [jackwener/DSH-Android](https://github.com/jackwener/DSH-Android) (Apache-2.0) yang menjalankan DeepSeek Harness langsung di HP Android: Node 24 ditanam sebagai library native di dalam APK, dsh berjalan di proses engine, dan agent bisa mengoperasikan aplikasi lain, mengelola file, mengubah pengaturan sistem, serta menjalankan otomasi terjadwal/bersyarat — semua tanpa root dan tanpa Termux. Shizuku atau ADB nirkabel bersifat opsional untuk membuka lebih banyak kemampuan sistem.

Nama aplikasi diganti menjadi **DSH Android but with Rust**; `applicationId`/package sengaja tidak diubah. Semua fitur dan izin upstream dipertahankan. Kredit aplikasi aslinya untuk jackwener dan para kontributor upstream.

> Proyek komunitas, tidak berafiliasi dengan DeepSeek dan tidak didukung olehnya. "DeepSeek" dan merek terkait adalah milik pemiliknya masing-masing.

## Bedanya dari upstream

Fork ini memindahkan hot path murni dari Kotlin ke Rust secara bertahap, tanpa menghapus fitur atau izin apa pun. Implementasi Kotlin selalu dipertahankan sebagai fallback sampai jalur Rust terverifikasi di perangkat asli. Detail lengkapnya di [`docs/rust.md`](docs/rust.md).

Yang sudah dipindah ke crate [`rust/dsh-core`](rust/dsh-core) (port semantik persis dari `ScreenModel.kt`, termasuk pengecekan panjang UTF-16 dan lower-case Unicode):

- **Screen diff** — membandingkan layar sebelum/sesudah aksi agent: elemen yang muncul, hilang, berubah, atau ganti halaman.
- **Limit-notice matching** — mendeteksi pesan "terlalu sering / kuota habis / coba lagi nanti" dari teks layar.
- **Outward-action matching** — mendeteksi tombol yang berdampak ke orang lain (kirim, posting, follow, submit) supaya aksinya di-pacing.
- **Format line elemen UI** — serialisasi elemen layar ke teks yang dikirim ke model.

Kotlin memanggilnya lewat JNI (`RustCore`) dengan batch arrays: satu crossing JNI per screen read, bukan per elemen. Kalau `libdshcore.so` tidak ada atau sebuah call gagal, otomatis fallback ke implementasi Kotlin asli — perilakunya identik.

Catatan jujur: **keuntungan kecepatannya belum terukur di perangkat.** Klaim "lebih cepat" baru akan ditulis setelah ada timing sebelum/sesudah di HP asli (lihat [Roadmap](#roadmap)).

## Fitur (dari upstream)

- **Mengoperasikan aplikasi di HP**: membaca layar, mengetuk, dan mengetik lewat accessibility service; agent bisa dijeda, dihentikan, atau disela kapan pun. Android 14+ mendukung mode tidak mengganggu lewat layar virtual bila Shizuku/ADB terhubung.
- **Dipanggil dari mana saja**: floating ball untuk chat dan memberi tugas, termasuk mengirim layar saat ini ke agent.
- **Lingkungan Linux di HP**: agent bisa menjalankan Python, mengolah file yang dikirim, dan menjalankan script buatannya sendiri.
- **Mode remote**: hubungkan ke dsh di komputer/server lewat SSH (Pengaturan → Remote host); percakapan, trajectory, dan approval tetap di HP, pekerjaan berjalan di komputer. Kata sandi dan private key disimpan terenkripsi dengan Android Keystore, dan perubahan fingerprint host akan ditolak.
- **File & dokumen**: mencari, merapikan, memindah, rename, kompres/dekompres; membaca teks dari PDF/Word/Excel/PPT.
- **Pengaturan sistem**: kecerahan, volume, mode jangan ganggu, alarm, Wi-Fi, Bluetooth, lokasi; membaca dan membalas notifikasi; mengontrol media.
- **Otomasi**: terjadwal, atau terpicu kondisi seperti terhubung Wi-Fi/Bluetooth, mulai mengisi daya, tiba di lokasi, atau notifikasi masuk.
- **Penyedia model lain**: selain DeepSeek, bisa menambah OpenAI, Claude, Gemini, Grok, OpenRouter, Kimi, dan penyedia OpenAI-compatible lainnya lewat Pengaturan → Layanan model.
- **dsh utuh**: dsh berjalan apa adanya (tidak di-fork), termasuk skill, MCP, sub-agent, dan pencarian web.

## Screenshot

<img src="docs/screenshots/showcase-dark.webp" width="100%" alt="Tampilan aplikasi: beranda, operasi HP, trajectory, pemanggilan cepat, izin HP, daftar sesi">

## Mulai cepat

Belum ada release resmi dari fork ini — untuk saat ini APK dibangun dari source (lihat [Build dari source](#build-dari-source)). Bila hanya ingin memakai aplikasinya, [release upstream](https://github.com/jackwener/DSH-Android/releases/latest) adalah pilihan yang sudah teruji di perangkat.

1. Install APK (arm64, Android 10 ke atas).
2. Login akun DeepSeek, atau isi [API key](https://platform.deepseek.com/api_keys); penyedia lain bisa ditambah di Pengaturan → Layanan model.
3. Langsung beri tugas, misalnya "tampilkan 5 file terbesar di folder Download". Izin yang dibutuhkan akan diminta saat pertama kali dipakai.
4. Opsional: install Shizuku dari Pengaturan → Izin HP dan aktifkan start otomatisnya, atau gunakan pairing ADB nirkabel langsung dari halaman yang sama (Android 11+).

## Arsitektur

```mermaid
flowchart LR
  subgraph main[":main process (Kotlin · Compose)"]
    UI["Chat · trajectory · approval<br/>overlay · pengaturan"]
    CAP["CapabilityHub<br/>device tools"]
    TRG["TriggerHub<br/>otomasi"]
    SVC["Accessibility · notification listener<br/>asisten sistem · input method"]
    RUST["libdshcore.so (Rust)<br/>screen diff · matching"]
  end
  subgraph engine[":engine process (foreground service)"]
    NODE["libnode.so<br/>Node 24 · bionic"]
    DSH["dsh --profile android<br/>+ plugin device / guard / account"]
  end
  SHZ["Shizuku (opsional)"]
  API["DeepSeek API"]

  UI <-- "dsh SDK JSON-RPC (stdio)" --> DSH
  DSH <-- "capability bridge JSON-RPC (socketpair)" --> CAP
  TRG --> DSH
  CAP --- SVC
  CAP -. shell permission .-> SHZ
  CAP -- "JNI batch arrays" --> RUST
  NODE --- DSH
  DSH -- HTTPS --> API
```

- **Engine tertanam di proses aplikasi**: Node 24 dikompilasi menjadi shared library Android dan dimulai lewat JNI di foreground service `:engine`. Tanpa proot, tanpa Termux.
- **dsh tidak di-fork**: aplikasi hanya berbicara dengan dsh lewat protokol SDK-nya; adaptasi Android ada di plugin dan patch kecil.
- **Kemampuan HP di sisi aplikasi**: semua device tools diimplementasikan di Kotlin dan diekspos ke dsh lewat socket privat (lihat [kontrak engine](docs/ENGINE-CONTRACT.md)). Hot path murni di lapisan screen-processing dipindah ke Rust dengan fallback Kotlin (lihat [`docs/rust.md`](docs/rust.md)).

## Kebutuhan sistem

Android 10 ke atas, arm64-v8a. APK sekitar 84 MB (72 MB dengan R8 opt-in `-Pdsh.minify=true`, belum terverifikasi di device); siapkan ruang kosong ±500 MB. Perlu akses ke DeepSeek API (atau penyedia model lain yang dikonfigurasi).

## Keamanan & izin

Aplikasi ini **bukan sekadar harness coding**: dengan izin accessibility ia bisa membaca layar dan mengoperasikan aplikasi lain, file, dan pengaturan HP. Perlakukan seperti memberi agent kendali atas HP kamu.

- **Jangan langsung beri semua izin.** Tes dulu dengan izin minimal, dan aktifkan izin lain hanya saat fitur yang membutuhkannya benar-benar dipakai.
- **Jangan pakai API key utama** sebelum kamu percaya pada build yang kamu install; gunakan key terpisah dengan batas pemakaian.
- **Periksa asal APK.** Fork ini belum punya release resmi; APK hasil build lokal ditandatangani debug key (lihat [Status](#status-verifikasi)). Play Protect mungkin memperingatkan aplikasi ini karena ia tidak didistribusikan lewat Google Play dan memakai accessibility, pembacaan notifikasi, dan sejenisnya — pastikan dulu APK-nya memang dari build yang kamu percaya sebelum memilih "tetap install".
- Mode remote menyimpan kredensial SSH terenkripsi (Android Keystore) dan menolak koneksi bila fingerprint host berubah; verifikasi fingerprint saat pertama kali menghubungkan.

## Status verifikasi

Per commit `8011794`:

- ✅ `cargo test` (termasuk feature `jni`): **7 passed, 0 failed**; `cargo clippy -D warnings` bersih; `cargo fmt --check` OK. CI [Rust core](../../actions/workflows/rust.yml) hijau, termasuk job cross-compile Android.
- ✅ Unit test Kotlin: `ScreenModelTest` **16 passed**, `RustCoreTest` **3 passed**, 0 failures.
- ✅ `:app:assembleRelease` **BUILD SUCCESSFUL**. APK ±84 MB setelah kompresi dex (sebelumnya ±105 MB; varian R8 opt-in ±72 MB, belum terverifikasi di device), label "DSH Android but with Rust", berisi `libdshcore.so` (arm64), libnode, engine bundle, dan Shizuku; signature terverifikasi.
- ⚠️ APK build lokal ditandatangani **debug key** dan `applicationId`-nya sama dengan upstream. Di HP yang sudah terpasang DSH-Android resmi, install akan **konflik signature** — uninstall versi lama dulu (data aplikasi ikut terhapus) atau pakai HP bersih.
- ❌ **Belum dites di perangkat asli**: install, izin accessibility, jalur JNI di HP, dan timing sebelum/sesudah belum terverifikasi. Sampai itu terbukti, implementasi Kotlin tetap dipertahankan sebagai fallback.

## Build dari source

Butuh JDK 21, Android SDK (compileSdk 37.2), NDK r29, serta Rust + target `aarch64-linux-android` bila ingin membangun Rust core. Di host Linux arm64, tambahkan `-Pandroid.aapt2FromMavenOverride=<path aapt2 arm64>`.

```bash
# 1. Library native (libnode dll): unduh prebuilt terverifikasi hash,
#    tidak perlu mengompilasi Node sendiri.
#    PERHATIAN: fetch menghapus *.so di folder jniLibs, jadi jalankan ini dulu.
native/prebuilt.sh fetch            # → toolchains/out/jniLibs/arm64-v8a/

# 2. Engine bundle: dsh + plugin + patch → engine.zip
OUT_DIR=<engineOut> js/build-engine.sh

# 3. APK (dengan Rust core)
ANDROID_NDK_HOME=<ndk-r29> ./gradlew :app:assembleRelease \
  -Pdsh.buildRust=true -Pdsh.engineOut=<engineOut>
```

- Task Gradle `buildRustCore` bersifat **opt-in** lewat `-Pdsh.buildRust=true`, supaya build tanpa cargo/NDK tetap jalan dengan fallback Kotlin. Task ini menjalankan `rust/build-android.sh` (cross-compile `libdshcore.so`, API 29) sebagai bagian dari `preBuild` — karena itu build Gradle harus dijalankan **setelah** `prebuilt.sh fetch`, yang membersihkan folder jniLibs.
- Tanpa `-Pdsh.buildRust=true`, APK tetap berfungsi penuh lewat implementasi Kotlin.
- Label prebuilt native dibentuk dari versi Node + hash semua patch native. Hanya perlu rebuild bila Node di-upgrade atau patch native diubah: jalankan `native/build.sh`, lalu publikasikan dengan `native/prebuilt.sh publish`.
- Test end-to-end host (memanggil DeepSeek API sungguhan): `node js/test/host-e2e.mjs`, dengan API key di file yang ditunjuk environment variable `DSH_E2E_KEY_FILE` (default `~/.config/dsh/deepseek_api_key`).

Struktur direktori:

```text
app/        Aplikasi Android (Kotlin · Compose · Hilt · Room)
  core/engine/       proses engine, start JNI, pemulihan crash
  core/capability/   device tools (file, layar, sistem, notifikasi, media, …)
  core/trigger/      aturan otomasi dan sumber event
  feature/           UI: chat, trajectory, panel cepat, otomasi, pengaturan, login
rust/       dsh-core (crate Rust) + build-android.sh
js/         profile android dsh, plugin, patch, build-engine.sh → engine.zip
native/     build Node 24 Android, wrapper JNI, addon native, script prebuilt
tools/      script generator (string, ikon, hero README, manifest update, …)
update/     latest.json: manifest versi terbaru yang dibaca update dalam aplikasi
docs/       arsitektur, kontrak engine, token desain, rencana Rust, screenshot
```

Dokumen lain: [arsitektur](docs/ARCHITECTURE.md) • [kontrak engine](docs/ENGINE-CONTRACT.md) • [rencana Rust](docs/rust.md) • [token desain](docs/design-tokens.md) • [proses release](docs/RELEASE.md)

## Batasan saat ini

- **Layar terkunci**: dengan secure lock screen, agent tidak bisa mengoperasikan UI aplikasi lain; tugas semacam itu dijeda sampai HP dibuka. Tugas API sistem (file, pengaturan, notifikasi) tetap berjalan.
- **Shizuku setelah reboot** perlu dimulai ulang; aktifkan start otomatis (wireless debugging) di Shizuku 13.6+ pada Android 11+.
- **ROM tertentu** mungkin perlu izin manual "tampil di atas aplikasi lain"/autostart agar floating ball dan otomasi latar stabil; halaman pemeriksaan aplikasi akan memberi tahu.
- **Model pihak ketiga**: hanya endpoint Chat Completions OpenAI-compatible (HTTPS); konteks dihitung 128K; pencarian web tetap disediakan DeepSeek sehingga perlu DeepSeek API key terpisah. Kualitas tool calling bergantung pada model.
- **Cold start engine** sekitar 5 detik (angka upstream, masih dioptimalkan).
- **Mode remote** butuh dsh 0.2.2+ di komputer (Linux/macOS). Putus/sambung jaringan menginterupsi ronde yang sedang berjalan di komputer, lalu dilanjutkan otomatis setelah tersambung lagi.
- **Engine berjalan sesuai kebutuhan**: defaultnya berhenti 5 menit setelah tugas selesai demi hemat baterai. Untuk plugin yang harus selalu online, aktifkan "engine resident" di Pengaturan → Tentang → Latar belakang (akan ada notifikasi permanen).

## Roadmap

- [ ] Tes di perangkat asli: install, izin accessibility, dan kasus `ScreenModelTest` lewat jalur JNI.
- [ ] Timing sebelum/sesudah pada screen read besar — baru setelah itu klaim kecepatan ditulis.
- [ ] Port `StableIds.assign`/`resolve` ke Rust (loop pencocokan atas semua elemen).
- [ ] Fingerprinting dan rendering frame di Rust.
- [ ] Release resmi fork dengan signing key sendiri, agar tidak konflik dengan upstream.

## Kredit

- [jackwener/DSH-Android](https://github.com/jackwener/DSH-Android) — aplikasi asli yang di-fork di sini, beserta para kontributornya.
- [DeepSeek Harness](https://github.com/deepseek-ai/deepseek-harness) — engine agent.
- [Node.js](https://nodejs.org); build Android-nya mengikuti pendekatan [Termux](https://github.com/termux/termux-packages) dan [nodejs-mobile](https://github.com/nodejs-mobile/nodejs-mobile).
- [Shizuku](https://github.com/RikkaApps/Shizuku) (Apache-2.0) — installer resminya dibundel di aplikasi.
- [ripgrep](https://github.com/BurntSushi/ripgrep).
- [Apache MINA SSHD](https://mina.apache.org/sshd-project/) (Apache-2.0) dan [EdDSA-Java](https://github.com/str4d/ed25519-java) (CC0) — klien SSH mode remote.
- [dsh-llm-service-lite](https://github.com/snnh/dsh-llm-service-lite) (MIT, snnh) — adaptor model pihak ketiga, dibundel apa adanya di `js/packages/llm-service-lite/`.
- [magpie](https://github.com/yetone/magpie) (MIT) — preset penyedia dan pengalaman integrasi dsh.

## Lisensi

[Apache License 2.0](LICENSE), sama seperti upstream. Komponen pihak ketiga yang dibundel (Node.js, dsh, dsh-llm-service-lite, Shizuku, ripgrep, dll.) mengikuti lisensi masing-masing.
