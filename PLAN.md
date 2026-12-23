# ETS2 Panel: rencana

Latar belakang, arsitektur, dan protokol ada di `RND.md`. Baca itu dulu.

Pengembangan dilakukan di Linux. Game ada di Windows dan baru diuji setelah
semua fase build selesai. Jadi Fase 1-4 dikerjakan berurutan tanpa menunggu game,
dengan kriteria "selesai" yang bisa dibuktikan di Linux dan di CI. Semua
pengujian di game asli dikumpulkan di Fase 5.

## Cara kerja tanpa game

Tiga lapis pengganti game, dari yang paling cepat:

1. **Unit test** untuk logika murni: parser nama tombol, parser
   `libraryfolders.vdf`, validasi config, format paket UDP. Jalan di Linux.
2. **`fakegame`** (`plugin/examples/fakegame.rs`) sebagai pengganti ETS2 untuk
   uji end-to-end: HP/browser -> server -> plugin -> "game", dan telemetry balik.
3. **CI Windows** (`.github/workflows/build.yml`): build dan smoke test di
   Windows pada setiap push. Ini satu-satunya bukti kode Windows ter-compile.

Aturan untuk kode khusus Windows (`SendInput`, registry, vJoy, path game):

- Taruh di belakang trait atau fungsi kecil, dengan `#[cfg(windows)]` hanya di
  lapisan paling tipis. Logika di atasnya harus bisa diuji di Linux.
- Sediakan implementasi non-Windows yang hanya mencatat log, supaya server bisa
  dijalankan di Linux dengan backend apa pun.
- Sebelum push: `rustup target add x86_64-pc-windows-gnu` sekali, lalu
  `cargo check --workspace --target x86_64-pc-windows-gnu`. Ini menangkap error
  kompilasi Windows tanpa menunggu CI.
- Hindari dependency yang butuh compiler C, supaya `cargo check` lintas target
  tetap jalan tanpa toolchain tambahan.
- Setiap asumsi tentang perilaku Windows atau game yang tidak bisa dibuktikan
  di Linux dicatat sebagai butir baru di Fase 5.

## Risiko dari urutan ini

Asumsi terbesar belum terbukti: game memuat plugin dan device-nya bisa di-bind.
Kalau ternyata salah, yang terdampak hanya backend SCS; server, panel, config,
backend keyboard dan vJoy tetap terpakai. Karena itu `InputBackend` harus tetap
tipis dan tidak ada kode lain yang bergantung pada backend tertentu.

Pemeriksaan murah yang bisa dilakukan kapan saja tanpa menunggu Fase 5: unduh
zip dari release `unstable`, salin DLL ke folder plugin, jalankan game, lihat
log. Lima menit, dan menjawab pertanyaan terpenting.

## Fase 1: satu tombol dari browser sampai fakegame

- [x] Crate `server` (axum + tokio), tambahkan ke workspace
- [x] Terima telemetry UDP 25801, teruskan ke klien WebSocket
- [x] Terima `{"t":"down"|"up","id":"..."}` dari WebSocket, teruskan ke backend
- [x] Trait `InputBackend`, implementasi pertama: SCS (UDP ke 25802)
- [x] Halaman web minimal di-embed ke binary: beberapa tombol hardcode + kecepatan
- [x] Cetak alamat LAN saat start

Setup plugin otomatis:

- [x] Deteksi folder game: baca `SteamPath` dari registry
      (`HKCU\Software\Valve\Steam`), baca `steamapps/libraryfolders.vdf` untuk
      semua library, cari `appmanifest_227300.acf` (ETS2). App ID ATS: 270880, belum dipakai
- [x] Parser `libraryfolders.vdf` sebagai fungsi murni dengan unit test (contoh
      file di `tests/fixtures/`)
- [x] Kalau tidak ketemu (non-Steam, path tidak biasa): minta path manual,
      simpan di config. Opsi `--game-dir` untuk melewati deteksi
- [x] `ets2-panel plugin install | uninstall | status`: salin DLL dari samping
      `.exe` ke `<game>/bin/win_x64/plugins/` (buat foldernya kalau belum ada),
      atau hapus
- [x] Tolak install/uninstall saat game sedang jalan (DLL terkunci), dengan
      pesan yang jelas
- [x] Uninstall hanya menghapus `ets2_panel_plugin.dll`, tidak menyentuh plugin lain
- [x] `ets2-panel doctor`: plugin terpasang dan versinya sama dengan server,
      baris `[ets2-panel]` ada di `game.log.txt`, telemetry UDP masuk

**Selesai kalau:** dengan `fakegame` jalan, klik tombol di browser muncul sebagai
event di fakegame dan kecepatan di browser berubah; `plugin install/uninstall`
lolos uji terhadap folder game tiruan (`--game-dir` ke direktori sementara); CI
hijau.

**Status:** lolos di Linux (unit test, `server/tests/e2e.rs`, dan Chromium dengan
input sentuh) dan di CI Windows.

## Fase 2: panel yang layak dipakai

- [x] `panel.toml`: halaman, tombol (`id`, `label`, `button`, `mode`, `state`,
      `value`; `key` menyusul di Fase 3 bersama backend keyboard), backend, alamat listen. Buat file default kalau belum ada
- [x] Mode tombol: `hold` (tekan-tahan-lepas) dan `tap` (server melepas sendiri)
- [x] UI mengikuti `design/panel-design.html` (prototipe satu file, buka langsung
      di browser): layar pilih mode, speedometer, dan tombol kontrol per grup
      (Cruise, Rem, Suspensi, Lampu, Lainnya). Ganti state lokal di skripnya
      dengan telemetry dan kirim tombol lewat WebSocket
- [x] Tinggi suspensi dan jarak cruise adaptif tidak ada di telemetry: hitung
      dari tombol yang ditekan di panel, dan beri tombol reset
- [x] Tombol menyala mengikuti `state` dari telemetry, badge angka dari `value`
- [x] Reconnect otomatis, indikator "game belum terhubung" dan "pause"
- [x] Lepas semua tombol yang masih ditahan saat koneksi WebSocket putus
- [x] Validasi config: `id` unik, nomor tombol dalam rentang, pesan error jelas

**Selesai kalau:** panel dibuka dari HP di jaringan yang sama terhadap server +
fakegame di Linux, semua tombol di layout default sampai ke fakegame, status
mengikuti telemetry, dan mematikan fakegame/server ditangani tanpa reload manual.

**Status:** lolos di Linux dengan `server/tests/e2e.rs` dan Chromium berukuran HP
(844x390, input sentuh). Belum dibuka dari HP sungguhan.

Beda dari `design/panel-design.html`, karena game tidak punya kontrol atau data
untuk itu (lihat `RND.md`, "Nama kontrol di game"):

- Dekat/Sedang/Jauh diganti "Ganti mode" + "Samakan: mati"
- Level engine brake tidak ditampilkan, hanya ON/OFF
- "Rem darurat otomatis" dihapus; jendela jadi tombol buka dan tutup terpisah
- Tombol tanpa data telemetry (lane assist, jendela, spion) tidak menampilkan ON/OFF

## Fase 3: backend lain

- [x] Field `key` di `panel.toml`
- [x] Parser nama tombol (`F13`, `numpad1`, `ctrl+k`, ...) sebagai fungsi murni
      dengan unit test
- [x] Keyboard: `SendInput` dengan scancode di lapisan `#[cfg(windows)]`
- [x] vJoy: muat `vJoyInterface.dll` (`vJoyEnabled`, `AcquireVJD`, `SetBtn`, `RelinquishVJD`)
- [x] Deteksi vJoy: cari `vJoyInterface.dll` (registry uninstall, lalu
      `Program Files\vJoy`), panggil `vJoyEnabled`, cek device punya cukup tombol
- [x] Kalau vJoy belum ada: tawarkan unduh lalu jalankan installer-nya. Wajib
      konfirmasi user, karena ini driver kernel dan butuh UAC. Jangan pernah
      install diam-diam
- [x] Kunci versi dan checksum installer di kode. Kandidat sumber: build
      bertanda tangan 2.2.2.0 dari `BrunnerInnovation/vJoy`. Jangan jadikan
      default sebelum lolos Fase 5
- [x] Atur jumlah tombol device lewat `vJoyConfig.exe` (CLI bawaan vJoy)
- [x] Kalau install gagal: tampilkan tautan unduh manual, backend lain tetap bisa dipakai
- [x] Pilih backend lewat `backend = "scs" | "keyboard" | "vjoy"` di config
- [x] Peringatan saat start kalau tombol tidak punya field yang dibutuhkan backend terpilih

**Selesai kalau:** ketiga backend bisa dipilih lewat config, unit test lolos,
`cargo check --target x86_64-pc-windows-gnu` bersih, CI hijau. Backend keyboard
dan vJoy belum dianggap berfungsi sampai Fase 5.

**Status:** lolos di Linux: unit test (parser tombol, alur `vjoy setup` dengan PC
tiruan, `VJoy` terhadap DLL tiruan) dan `server/tests/e2e.rs` untuk ketiga
backend. `cargo check` Windows bersih. `SendInput`, registry, unduhan, dan
vJoy asli diuji belakangan di CI Windows (lihat Fase 5); dialog UAC belum.

Perintahnya `ets2-panel vjoy setup` dan `vjoy status`. Setup bertanya sebelum
memasang driver dan sebelum mengganti device yang sudah ada, karena
`vJoyConfig` mengganti seluruh device termasuk axis-nya.

## Fase 4: kemudahan pakai

- [x] `ets2-panel setup`: wizard. Pilih backend -> keyboard: tidak ada yang
      dipasang; vJoy: deteksi/pasang vJoy; SCS: pasang plugin -> jalankan `doctor`
- [x] `ets2-panel uninstall`: hapus plugin dari folder game, tunjukkan cara
      melepas vJoy kalau dipasang lewat wizard
- [x] QR code alamat panel di terminal
- [x] README: instalasi, bind tombol, troubleshooting firewall
- [x] Build otomatis: `.github/workflows/build.yml` (push ke `main` -> release `unstable`, tag `v*` -> release stabil)
- [x] Samakan `version` di `Cargo.toml` dengan tag sebelum rilis stabil (satu tempat
      di `Cargo.toml` utama; CI menolak tag yang tidak cocok)

**Selesai kalau:** zip dari release `unstable` berisi `.exe`, DLL, `panel.toml`,
dan README; wizard lolos uji di Linux terhadap folder game tiruan.

**Status:** wizard dan uninstall lolos di Linux terhadap folder game tiruan
(`server/tests/setup.rs`), QR code terbaca saat didekode. Wizard dengan vJoy belum
pernah dijalankan di Windows. CI hijau, dan zip `unstable` berisi `.exe`, DLL,
`panel.toml`, dan README.

## Fase 5: uji di Windows dengan game asli

Dikerjakan dengan zip dari release `unstable`. Jangan buat tag stabil sebelum
fase ini selesai. Setiap kegagalan dicatat di `RND.md`, diperbaiki di Linux,
lalu diulang dengan build `unstable` berikutnya.

Sudah terbukti di Windows lewat CI, tanpa game (2026-12-17):

- [x] DLL bisa dimuat dan keempat entry point-nya ada
- [x] Folder game ditemukan lewat registry dan library Steam tiruan
- [x] Install/uninstall ditolak saat `eurotrucks2.exe` (program pengganti) jalan
- [x] `doctor` benar saat fakegame mati dan saat jalan
- [x] `SendInput` menekan dan melepas tombol; kode F1-F24, panah, dan tombol
      khusus lain sama dengan pemetaan Windows
- [x] Installer vJoy: checksum cocok, tanda tangan valid, terpasang tanpa restart
      di Windows Server 2022 dan 2025
- [x] `vJoyConfig` mengubah device dari 8 ke 64 tombol, dan Windows melihat tombol
      yang ditekan dari panel lewat backend vJoy

Backend `direct` (uji ini dulu):

- [x] Baris `direct device ready` muncul di `game.log.txt`, bukan `registration failed`
- [x] Tombol dari HP langsung menggerakkan fungsi di game tanpa bind
- [x] Tiap tombol default pertama (36) bekerja, kecuali wiper yang tidak bisa mati
- [ ] `Wipers off` dan `Wipers −` mematikan wiper
- [ ] Tombol baru di tab Vehicle sampai HUD menjalankan fungsi yang benar
- [ ] `setup` menerima telemetry dalam 3 x 10 detik setelah pindah ke game
- [ ] Speedometer bergerak halus di HP
- [ ] Klaster berganti sesuai merek truk: Scania, Volvo, DAF, MAN, Mercedes, Renault,
      Iveco (`brand_id` di game belum dilihat langsung, namanya masih asumsi)
- [ ] Nama dan id seri tampil benar (matikan listrik truk untuk melihat id-nya)
- [ ] Truk listrik (`scania.s_2024e`, `daf.xf_electric`, `renault.etech_t`) memakai
      klasternya sendiri; persen baterai, kWh/100km, dan arah CHARGE/POWER cocok
      dengan dasbor di game
- [ ] Lampu di speedometer bisa ditekan, dan sein berkedip seirama dengan game
- [ ] Profil lama tetap mendukungnya (SDK menyebut `controls.sii` yang baru)
- [ ] Baris `pedals device ready` dan `trailer brake device ready` muncul
- [ ] Slider rem trailer bertahap, bukan hanya nyala/mati (asumsi), dan tidak
      mengganggu tombol "Trailer brake (hold)"
- [ ] Slider gas/rem bekerja bersama setir dan pedal asli
- [ ] Di ATS: plugin dimuat, panel menampilkan mph, dan tombol bekerja

Plugin dan backend SCS:

- [x] `ets2-panel setup` menemukan folder game dari Steam dan memasang DLL
- [x] Baris `[ets2-panel]` muncul di `Documents/Euro Truck Simulator 2/game.log.txt`
- [ ] Device "ETS2 Panel" muncul di menu kontrol, `Button 01` bisa di-bind
- [ ] Tombol dari HP menggerakkan fungsi di game, status di HP mengikuti
- [ ] Input tetap diproses saat window game tidak fokus (catat hasilnya)
- [ ] `plugin uninstall` saat game tertutup berhasil; saat game terbuka ditolak
      dengan pesan yang benar
- [ ] `doctor` melaporkan keadaan yang benar sebelum dan sesudah install

Backend keyboard:

- [ ] Tombol huruf biasa sampai ke game
- [ ] ETS2 mengenali F13-F24 atau tidak (catat tombol mana saja)
- [ ] Nilai `key` default cocok dengan tombol bawaan ETS2 di profil baru
- [ ] Kombinasi seperti `ctrl+k` terbaca oleh ETS2
- [ ] Tombol tetap sampai kalau game dijalankan sebagai administrator (Windows
      bisa menolak `SendInput` dari program biasa)

Backend vJoy:

- [ ] Deteksi benar saat vJoy belum ada dan saat sudah ada
- [ ] Installer kandidat terpasang di Windows 10 dan 11
- [ ] Tombol vJoy bisa di-bind dan sampai ke game
- [ ] `vjoy setup` dijalankan sebagai user biasa: pertanyaan, UAC diterima dan ditolak
- [ ] Device tanpa axis (hanya tombol) dikenali ETS2
- [ ] Pesan yang benar saat device dipakai program lain

Lain-lain:

- [ ] Dialog firewall Windows saat server pertama jalan, HP bisa tersambung
- [ ] `doctor` menemukan `game.log.txt` saat folder Documents dipindah (OneDrive)
- [ ] Buka panel dari HP sungguhan (Android dan iOS), termasuk saat layar terkunci
      dan Wi-Fi putus sambil menahan tombol
- [ ] App Android di HP sungguhan: menemukan PC lewat Wi-Fi (firewall Windows harus
      mengizinkan UDP 25800), layar tetap menyala, tombol dan slider bekerja
- [ ] Tombol "tap" 80 ms terbaca oleh game
- [ ] Nama di menu kontrol untuk tiap nilai `game` di `panel.toml`
- [ ] Urutan `accmode` (asumsi: mati, dekat, sedang, jauh) dan suspensi bergerak
      per tekan atau selama ditahan (panel menghitung per tekan)
- [ ] Menutup jendela console melepas tombol yang masih ditahan
- [ ] QR code terbaca dari jendela console Windows (Command Prompt dan Terminal)
- [ ] Pesan error tetap terlihat saat `ets2-panel.exe` dibuka dengan klik dua kali
- [ ] Langkah firewall di `README.md` benar

**Selesai kalau:** satu sesi main penuh dengan panel, dengan backend `direct`. Lalu
buat tag `v0.1.0`.

**Kalau `direct` gagal**, jadikan `scs` default. **Kalau `scs` juga gagal** (device
tidak muncul atau tidak bisa di-bind): jadikan vJoy atau keyboard sebagai default, plugin hanya untuk telemetry.

## Ditunda

- [x] Device tipe `semantical`: backend `direct`, sekarang menjadi default. Lolos
      dengan fakegame, belum di game asli
- [x] Dukungan ATS: deteksi Steam, plugin, `doctor`, dan panel dalam mil dan galon.
      Lolos dengan fakegame, belum di game asli
- [x] Editor layout di browser (`/edit`): hanya dari PC yang menjalankan server.
      Lolos di Chromium dengan mouse, belum dicoba di Windows
- [x] Slider analog: gas, rem, kopling, rem trailer. Lolos dengan fakegame dan di
      Chromium; axis vJoy asli terbukti di Windows lewat CI. Belum di game asli
- [x] App Android (`android/`): WebView yang memuat panel dari server, mencari PC
      otomatis, layar tetap menyala. Ditulis dengan Kotlin. Belum di HP sungguhan
- [x] Klaster digital per merek truk dan lampu yang bisa ditekan di speedometer.
      Lolos dengan fakegame di Chromium, belum di game asli
- Bind otomatis dengan mengedit `controls.sii`: dibatalkan, sudah tidak perlu
  karena `direct` tidak memakai bind

## Keputusan terbuka

Belum dijawab pemilik proyek. Tidak ada yang menghalangi pekerjaan: pakai
asumsi di bawah dan lanjut, lalu sesuaikan kalau jawabannya datang.

1. **Daftar tombol versi pertama.** Asumsi: retarder +/-, engine brake, cruise
   control (on, +, -, resume), suspensi depan/belakang naik/turun, lift axle,
   diff lock, lampu, wiper, beacon.
2. **Perangkat.** Asumsi: HP mendatar; layout harus tetap rapi di tablet.
3. **TruckersMP.** Asumsi: single player. Cek aturan plugin sebelum dipakai online.
4. **Publik atau pribadi.** Asumsi: repo publik, jadi README dan release dikerjakan.

## Aturan kerja

- Kode di dalam plugin tidak boleh panic, blocking, atau membuat thread: ia
  jalan di dalam proses game.
- Setiap perubahan plugin diuji dengan `fakegame` sebelum di-push.
- Jangan menandai sesuatu "berfungsi" kalau baru terbukti dengan fakegame atau
  baru ter-compile. Tulis apa yang sebenarnya diuji.
- Temuan dari game asli ditulis ke `RND.md`, bagian "Yang belum dibuktikan"
  dipindah ke "Yang sudah dibuktikan" begitu terjawab.
