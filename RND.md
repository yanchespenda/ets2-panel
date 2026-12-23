# ETS2 Panel: catatan R&D

Tujuan: panel tombol tambahan di HP (web) untuk ETS2/ATS, terhubung ke aplikasi
di Windows, dengan tiga cara kirim input yang bisa dipilih (keyboard, vJoy,
SCS Input API) dan status truk dari telemetry.

## Keputusan

| Hal | Pilihan | Alasan |
|---|---|---|
| Bahasa | Rust | Plugin game harus DLL native. Rust bisa bikin DLL itu dan server `.exe` dengan satu toolchain. Go bisa bikin DLL tapi membawa runtime + GC ke dalam proses game. C# butuh NativeAOT untuk export native. |
| Telemetry | Plugin sendiri | Plugin tetap dibutuhkan untuk Input API, jadi telemetry sekalian di DLL yang sama. Tidak bergantung pada plugin pihak ketiga. |
| IPC plugin <-> server | UDP localhost | Tanpa thread dan tanpa blocking di dalam proses game. Server belum jalan = paket hilang begitu saja. |
| Backend default | SCS Input API, device `semantical` (`direct`) | Langsung ke fungsi game: tanpa bind, tanpa driver. Device biasa (`scs`), keyboard, dan vJoy jadi alternatif. |

## Arsitektur

```
HP (browser) <--WebSocket--> server.exe <--UDP 25801 (telemetry JSON)-- plugin.dll (di dalam ETS2)
                                  |------UDP 25802 (tombol)----------->
                                  |-- SendInput (backend keyboard)
                                  |-- vJoyInterface.dll (backend vJoy)
```

Protokol UDP:

- Telemetry (plugin -> server, 10 Hz): satu objek JSON, `{"t":"tele","paused":false,"speed_kmh":...}`.
  Saat game ditutup: `{"t":"bye"}`.
- Tombol (server -> plugin): 3 byte, `['B', index 0..63, 1=tekan / 0=lepas]`.
- Fungsi (server -> plugin): `['F', 1=tekan / 0=lepas, nama...]`. Memakai nama,
  supaya server dan DLL beda versi tidak salah menekan fungsi.
- Axis (server -> plugin): `['A', nilai 16 bit big-endian, nama...]`. Nama: `aforward`,
  `abackward`, `clutch`, `trailerbrake`, atau `a1`-`a8` pada device biasa. Server
  mengulang axis yang tidak nol tiap 250 ms; plugin mengembalikannya ke nol setelah
  1 detik tanpa kabar, supaya gas tidak tertahan kalau server mati mendadak.

## Yang sudah dibuktikan

Dari header resmi SCS SDK 1.14:

- Input API 1.00: plugin mendaftarkan device di `scs_input_init`, maksimal 400
  input per device, tipe nilai `bool` atau `float`.
- Tipe device `generic` bisa di-bind lewat menu kontrol game. Tipe `semantical`
  langsung terhubung ke fungsi game tanpa binding, tapi hanya untuk sebagian
  fungsi dan tidak bisa diatur user.
- Game memanggil callback input di main thread, berulang tiap frame sampai
  plugin mengembalikan `not_found`. Callback harus cepat.
- Layout struct di `plugin/src/sdk.rs` dicek saat compile terhadap ukuran
  64-bit dari `scs_check_size` di header.

Dari PoC di repo ini (`plugin/`), dijalankan dengan game tiruan
(`plugin/examples/fakegame.rs`) di Linux:

- Keempat entry point ter-export: `scs_telemetry_init/shutdown`,
  `scs_input_init/shutdown`.
- 36 channel telemetry terdaftar, JSON terkirim, konfigurasi truk (`brand_id`,
  `retarder.steps`, `fuel.capacity`, `adblue.capacity`) dan `shifter.type` terbaca.
- Device "ETS2 Panel" terdaftar dengan 128 tombol. Paket tombol dari UDP sampai
  ke game sebagai event tekan/lepas. Paket tidak valid dibuang.

Dari uji pertama di ETS2 asli (2026-12-17, Windows, backend `direct`, dilaporkan
pemilik proyek):

- DLL dimuat dan device `direct` serta rem trailer diterima game. Semua tombol yang
  dicoba bekerja tanpa bind.
- `wipers` hanya menaikkan langkah dan tidak kembali ke mati. Karena itu panel punya
  tombol `wipers0` (mati) dan `wipersback` (turun selangkah). Keduanya belum dicoba di
  game.
- Pemeriksaan telemetry di `setup` gagal sekali walaupun plugin sudah dimuat.
  Dugaannya (belum dibuktikan) game belum mengirim apa pun saat window-nya di
  belakang, jadi `setup` sekarang menunggu 3 x 10 detik.

## Yang belum dibuktikan

1. **Build Windows.** Terbukti di CI: build MSVC, semua tes, dan alur panel ->
   plugin -> `fakegame` lolos di Windows. Belum pernah dijalankan di PC biasa.
   Nama DLL bukan `ets2_panel.dll` karena di MSVC file `.pdb`-nya akan bentrok
   dengan milik `ets2-panel.exe`.
2. **Di game asli.** Apakah device `scs` muncul di menu kontrol dan tombolnya bisa
   di-bind.
3. **Fokus window.** Apakah game tetap memproses device saat tidak fokus.
4. **Backend keyboard.** Apakah ETS2 mengenali F13-F24. Kalau tidak, backend
   ini terbatas pada tombol keyboard yang masih kosong.
5. **Backend vJoy.** Terbukti di CI Windows sampai Windows melihat tombolnya
   (`joyGetPosEx`). Yang belum: bind dan terbaca di ETS2.
6. **TruckersMP.** Aturan untuk plugin DLL custom belum dicek.

## Batasan telemetry

Tidak ada channel untuk tinggi suspensi udara, level engine brake (hanya
on/off), dan jarak adaptive cruise control. Tombolnya tetap berfungsi, tapi
panel tidak bisa menampilkan statusnya. Yang tersedia: kecepatan, RPM, gigi,
kecepatan cruise control, level retarder, engine brake on/off, rem parkir,
lampu, sein, wiper, diff lock, lift axle, BBM, tekanan udara.

## Nama kontrol di game

Dari `controls.sii` milik pemain lain yang dibagikan di GitHub (bukan dokumentasi
resmi, belum dicek di game). Nama yang dipakai tiap tombol ada di field
`game` di `panel.toml`.

- Cruise adaptif hanya punya satu kontrol, `accmode`. Tidak ada kontrol jarak.
- Suspensi: `frontsuspup/dwn`, `rearsuspup/dwn`, dan `suspreset`.
- Jendela: buka dan tutup terpisah (`lwinopen`, `lwinclose`, ...).
- Tidak terlihat kontrol untuk menyalakan/mematikan rem darurat otomatis.
  `embrake` ("Emergency Brake" di menu) kemungkinan rem darurat itu sendiri, jadi
  tombolnya hanya aktif selama ditahan.
- Tab Vehicle sampai HUD mengikuti menu Keys & Buttons. Nama menu yang baru
  (`cabinlight`, `winlshadeup/dwn`, `winrshadeup/dwn`, `entrdoors`, `parking_cams`)
  berasal dari `controls.sii` versi terbaru yang ditemukan. Pasangan nama dan menu
  untuk HUD (`advmouse` = Quick Info, `advetamode` = Navigation Destination Mode, dan
  seterusnya) disimpulkan dari tombol bawaan dan urutannya.
- Fungsi yang ekspresinya memuat `semantical.<nama>` bisa dijalankan langsung oleh
  device tipe `semantical`, tanpa bind. Ini tertulis di `scssdk_input_device.h`
  SDK resmi (1.14 dan 1.15), lengkap dengan contoh `input_semantical`. Daftar yang
  didaftarkan plugin ada di `plugin/src/functions.rs`.

Nilai `key` default di `panel.toml` adalah tombol yang paling sering muncul di
sembilan profil semacam itu. Catatan: tombol `b` terikat ke `motorbrake`,
sedangkan tombol panel "Engine brake" dimaksudkan untuk `engbraketog`.

## vJoy

Dari source dan release `BrunnerInnovation/vJoy` 2.2.2.0 (Windows 10/11):

- `vJoySetup_v2.2.2.0_Win10_Win11.exe`, SHA-256
  `ef569a3105cd301b89580f18f60c66b339e95296acf2c0dfcaf4b4bbf8ab68fe`, dihitung
  sendiri karena release tidak mencantumkan checksum. Digest Authenticode di
  dalamnya cocok dengan isi file, penanda tangan Brunner Elektronik AG. Windows
  menyatakan tanda tangannya valid.
- Lokasi DLL: nilai `DllX64Location` di kunci uninstall
  `{8E31F76F-74C3-47F1-9550-E041EEDC5FBB}_is1`, biasanya `Program Files\vJoy\x64`.
- `vJoyConfig.exe` adalah komponen opsional installer, butuh administrator, dan
  `vJoyConfig 1 -f -b 128` mengganti seluruh device 1.
- Program yang membuka device belakangan membaca semua axis di tengah sampai ada
  laporan baru, jadi axis vJoy dikirim berkala walaupun nol.
- Kalau server dimatikan paksa, vJoy menahan posisi axis terakhir. Tidak ada
  pengaman untuk ini.
- Satu device hanya bisa dipakai satu program, jadi nomornya diatur lewat
  `vjoy_device`.

## Fungsi analog

Di `controls.sii`, yang jelas menerima nilai bertahap hanya `aforward`,
`abackward`, `clutch`, dan `steering`. `trailerbrake` memakai nilai `semantical` apa
adanya, jadi mungkin bertahap. Retarder hanya punya tombol per level. `steering`
sengaja tidak dipasang di panel.

## App Android

- Pencarian PC: app mengirim `ets2-panel?` lewat broadcast UDP ke port 25800, server
  menjawab `ets2-panel <port> <nama PC>`. Port pencarian tetap 25800 walaupun
  `listen` diganti.
- Isi panel selalu dari server, jadi app tidak perlu di-update saat panel berubah.
- WebView lama (di bawah versi 84) menampilkan panel berdempet, karena belum kenal
  `gap` pada flexbox.
- Pencarian PC gagal di emulator API 36 sejak 2026-12-23, juga dengan versi Java yang
  sebelumnya lolos. Di API 29 dan di LAN sungguhan pencarian bekerja.
- Tanpa secret `ANDROID_KEYSTORE`, tiap build CI memakai kunci berbeda, jadi app harus
  dihapus dulu sebelum memasang versi baru.

## Klaster per merek

`server/src/clusters.js` menggambar klaster dengan SVG. Tidak ada foto atau logo yang
disalin; bentuknya mengikuti acuan ini:

| Merek | Acuan | Kejelasan |
|---|---|---|
| Mercedes | Foto pers Daimler Truck, tampilan dua jam bundar | Jelas |
| Iveco | Tangkapan layar S-Way di blog SCS | Jelas |
| Scania | Tangkapan layar Smart Dash di blog SCS (ETS2 1.57) | Jelas, sisi kanan sebagian |
| Renault | Foto pers T 2024 dan E-Tech T di blog SCS | Tata letak jelas; garis rpm menggantikan garis daya versi listrik |
| DAF | Foto pers XF/XG 2021 | Sebagian tertutup setir |
| MAN | Foto pers TGX 2020 | Sebagian tertutup setir |
| Volvo | Foto pers FH 2020 dan FH6 di blog SCS | Kabur; bagian kanan perkiraan |
| Scania S BEV | Tangkapan layar di blog SCS (2024-07) | Jelas |
| DAF XF Electric | Tangkapan layar di blog SCS (2025-10) | Jelas |
| Renault E-Tech T | Tangkapan layar di blog SCS (2024-05) | Jelas |

- Seri dibaca dari atribut `id` dan `name` pada konfigurasi `truck`. Nama folder truk
  di game (`scania.s_2016`, `daf.2021`, ...) diambil dari infobox wiki Truck Simulator
  dan repo mod `ets2-titan-powertrain`; awalan `vehicle.` masih asumsi, dan panel
  menerima id dengan atau tanpa awalan itu.
- Hanya tiga truk listrik yang punya klaster sendiri. `daf.2021` dan `daf.xd` memakai
  layar yang sama di game, begitu juga `volvo.fh_2021` dan `volvo.fh_2024` (tampilan
  peta dan jam bundar adalah pilihan layar, bukan beda seri). SDK tidak memberi tahu
  dasbor mana yang dipasang.
- SDK tidak mengirim daya motor. Skala CHARGE/POWER diperkirakan dari
  `truck.effective.throttle`, `truck.effective.brake`, retarder, dan engine brake.
  Baterai dianggap memakai channel bahan bakar (kWh sebagai ganti liter).
- Acuannya gambar diam. Gerak jarum mengikuti telemetry, tapi jarum yang menyapu
  skala saat listrik dinyalakan adalah perkiraan, belum dibandingkan dengan video.
- Game hanya mengirim satu tekanan angin, jadi sirkuit 1 dan 2 menampilkan nilai sama.
- Sein memakai `truck.light.lblinker`/`rblinker` (lampu sedang menyala), bukan
  `truck.lblinker` (sein aktif), supaya kedipnya seirama dengan game.
- Tanpa `?.`, `??`, dan `inset`: WebView bawaan Android 10 (versi 74) tidak mengenalnya.

## Protokol WebSocket

- Server -> panel: `{"t":"config","pages":[...]}` saat tersambung dan setiap kali
  editor menyimpan, telemetry apa
  adanya dari plugin, dan `{"t":"ping"}` tiap detik.
- Panel -> server: `{"t":"down"|"up","id":"..."}` `{"t":"set","id":"...","value":0..1}`
  untuk slider, dan `{"t":"pong"}`.
- Masing-masing sisi menganggap koneksi putus setelah 4 detik tanpa kabar.
  Server lalu melepas tombol yang masih ditahan oleh panel itu.

## Langkah berikutnya

Lihat `PLAN.md`. Pengembangan di Linux; pengujian di game asli ada di Fase 5.

## Menjalankan PoC

```
cargo build --release -p ets2-panel-plugin
cargo run --release -p ets2-panel-plugin --example fakegame -- 30
```

Selama fakegame jalan, dengarkan UDP 25801 untuk telemetry dan kirim 3 byte ke
UDP 25802 untuk menekan tombol.
