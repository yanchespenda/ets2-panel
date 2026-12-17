# ETS2 Panel

Panel tombol dan speedometer untuk Euro Truck Simulator 2 dan American Truck
Simulator di layar HP atau tablet. Buka lewat browser, tanpa memasang aplikasi di HP.

- **Speedometer:** kecepatan, gigi, RPM, BBM, batas kecepatan, dan lampu indikator
- **Tombol kontrol:** cruise control, retarder, engine brake, suspensi udara,
  lampu, dan lainnya. Tombol menyala mengikuti keadaan truk
- **Bisa diatur:** susun tab dan tombol sendiri lewat editor di browser

> **Status:** masih pengembangan. Sudah diuji dengan game tiruan, belum di game
> asli. Lihat Fase 5 di [PLAN.md](PLAN.md).

## Instalasi

Butuh Windows 10/11 64-bit dan ETS2 atau ATS. HP harus satu jaringan Wi-Fi dengan PC.

1. Unduh zip dari [Releases](https://github.com/yanchespenda/ets2-panel/releases)
   dan ekstrak ke folder tetap, misalnya `C:\ets2-panel`. `unstable` adalah build
   terbaru dari `main`.
2. Tutup game-nya, buka terminal di folder itu, lalu jalankan:

   ```
   .\ets2-panel.exe setup
   ```

   Pilih cara mengirim tombol (lihat di bawah). Setup mencari folder game lewat
   Steam dan memasang plugin, di ETS2 dan ATS kalau keduanya ada.
3. Jalankan `ets2-panel.exe`. Scan QR code yang muncul, atau buka alamatnya di HP.
4. Jalankan game-nya. Dengan pilihan `direct`, tombol langsung bisa dipakai.
   Pilihan lain perlu [bind](#bind-tombol) dulu.

## Cara mengirim tombol

| `backend` | Kelebihan | Kekurangan |
|---|---|---|
| `direct` (disarankan) | Tanpa bind, tanpa driver, tidak bentrok dengan keyboard | Hanya fungsi yang didukung game |
| `scs` | Bisa di-bind ke fungsi apa pun di game | Tombol di-bind sendiri |
| `keyboard` | Sebagian tombol langsung jalan dengan tombol bawaan ETS2 | Tombol masuk ke jendela mana pun yang sedang aktif |
| `vjoy` | Terlihat sebagai joystick biasa | Butuh driver pihak ketiga, tombol di-bind sendiri |

Kecepatan, lampu, dan status lain selalu berasal dari plugin, apa pun pilihannya.
Untuk mengganti, jalankan `setup` lagi atau ubah `backend` di `panel.toml`.

## Bind tombol

Tidak perlu untuk `direct`. Untuk `scs` dan `vjoy`: buka menu kontrol di game, pilih fungsinya, lalu tekan
tombol di HP. Dengan `scs`, device-nya bernama "ETS2 Panel". Untuk `keyboard`,
tombol yang kolom "Keyboard"-nya kosong perlu diisi dulu di `panel.toml`.

Nama fungsi di bawah adalah nama di `controls.sii`; nama di menu game bisa
berbeda.

| Tombol | Tab | Label | Fungsi game | Keyboard |
|---|---|---|---|---|
| 01 | Rem | Retarder + | `retarderup` | `;` |
| 02 | Rem | Retarder − | `retarderdown` | `'` |
| 03 | Rem | Engine brake | `engbraketog` | `b` |
| 04 | Cruise | Cruise | `cruiectrl` | `c` |
| 05 | Cruise | Cruise + | `cruiectrlinc` |  |
| 06 | Cruise | Cruise − | `cruiectrldec` |  |
| 07 | Cruise | Resume | `cruiectrlres` |  |
| 08 | Cruise | Ganti mode | `accmode` |  |
| 09 | Rem | Engine brake + | `engbrakeup` |  |
| 10 | Rem | Engine brake − | `engbrakedwn` |  |
| 11 | Rem | Rem parkir | `parkingbrake` | `space` |
| 12 | Rem | Rem trailer (tahan) | `trailerbrake` |  |
| 13 | Suspensi | Depan naik | `frontsuspup` |  |
| 14 | Suspensi | Depan turun | `frontsuspdwn` |  |
| 15 | Suspensi | Belakang naik | `rearsuspup` |  |
| 16 | Suspensi | Belakang turun | `rearsuspdwn` |  |
| 17 | Suspensi | Reset tinggi | `suspreset` |  |
| 18 | Suspensi | Lift axle truk | `liftaxle` | `u` |
| 19 | Suspensi | Lift axle trailer | `liftaxlet` |  |
| 20 | Lampu | Lampu dekat | `light` | `l` |
| 21 | Lampu | Lampu parkir | `lightpark` |  |
| 22 | Lampu | Lampu jauh | `hblight` | `k` |
| 23 | Lampu | Beacon | `beacon` | `o` |
| 24 | Lampu | Hazard | `flasher4way` | `f` |
| 25 | Lampu | Sein kiri | `lblinker` | `[` |
| 26 | Lampu | Sein kanan | `rblinker` | `]` |
| 27 | Lampu | Wiper | `wipers` | `p` |
| 28 | Lainnya | Mesin | `engine` | `e` |
| 29 | Lainnya | Kelistrikan | `engineelect` |  |
| 30 | Lainnya | Diff lock | `diflock` | `v` |
| 31 | Lainnya | Lane assist | `laneassist` |  |
| 32 | Lainnya | Buka jendela kiri | `lwinopen` |  |
| 33 | Lainnya | Tutup jendela kiri | `lwinclose` |  |
| 34 | Lainnya | Buka jendela kanan | `rwinopen` |  |
| 35 | Lainnya | Tutup jendela kanan | `rwinclose` |  |
| 36 | Lainnya | Spion di layar | `showmirrors` | `f2` |

## Mengatur panel

Di PC yang menjalankan `ets2-panel`, buka <http://localhost:25800/edit>. Di sana
Anda bisa menambah, mengubah, menyeret, dan menghapus tombol dan tab. Setelah
disimpan, panel di HP langsung ikut berubah. Versi sebelumnya disimpan sebagai
`panel.toml.bak`.

Editor sengaja tidak bisa dibuka dari HP atau PC lain, karena panel tidak memakai
password.

Pengaturan lain, seperti `backend` dan alamat, ada di `panel.toml` di samping
`ets2-panel.exe`. Jalankan ulang setelah mengubahnya. Penjelasan
tiap pengaturan ada di dalam filenya. Kalau isinya salah, pesan saat start
menunjukkan bagian yang perlu diperbaiki. Hapus filenya untuk kembali ke default.

## Kalau ada masalah

Mulai dengan `ets2-panel.exe doctor` saat game sedang jalan dan panel ditutup.

**HP tidak bisa membuka alamatnya**

- Pastikan HP memakai Wi-Fi yang sama, bukan data seluler atau jaringan tamu.
- Saat pertama kali jalan, Windows menanyakan izin firewall. Kalau terlanjur
  ditolak, buka terminal sebagai administrator dan jalankan:

  ```
  netsh advfirewall firewall add rule name="ETS2 Panel" dir=in action=allow protocol=TCP localport=25800 profile=private
  ```

  Aturan ini hanya berlaku kalau jaringan Anda diatur sebagai "Private" di Windows.
  Aturan blokir untuk `ets2-panel.exe` yang dibuat saat menolak tadi perlu dihapus
  di Windows Defender Firewall, karena blokir lebih diutamakan.
- Kalau PC punya VPN atau beberapa jaringan, alamat yang dicetak bisa salah.
  Cari alamat IPv4 yang benar dengan `ipconfig`.

**Panel menampilkan "Tanpa game"**

- Pastikan plugin terpasang: `ets2-panel.exe plugin status`.
- Cari baris `[ets2-panel]` di `Documents\Euro Truck Simulator 2\game.log.txt`
  (atau `American Truck Simulator`).

**Tombol tidak berpengaruh di game**

- `direct`: cari `direct device ready` di `game.log.txt`. Kalau yang muncul
  `registration failed`, pakai `scs` dan bind tombolnya.
- `scs` dan `vjoy`: pastikan tombolnya sudah di-bind.
- `keyboard`: jendela ETS2 harus aktif. Kalau ETS2 jalan sebagai administrator,
  jalankan `ets2-panel.exe` sebagai administrator juga.

**Tinggi suspensi atau mode cruise adaptif tidak cocok**

Game tidak mengirim keduanya, jadi panel menghitung dari tombol yang ditekan.
Pakai "Reset tinggi" dan "Samakan: mati" untuk menyamakan lagi.

## Keamanan

Panel tidak memakai password: siapa pun di jaringan yang sama bisa membukanya dan
menekan tombol, tapi tidak bisa mengubah tombolnya. Pakai di jaringan rumah. Untuk membatasi ke PC sendiri, isi
`listen = "127.0.0.1:25800"`.

Aturan TruckersMP soal plugin belum dicek. Cek dulu sebelum dipakai online.

## Menghapus

```
.\ets2-panel.exe uninstall
```

Lalu hapus foldernya. Kalau vJoy ikut terpasang dan tidak dipakai program lain,
hapus "vJoy Device Driver" lewat Settings > Apps.

## Pengembangan

Butuh Rust. Semua kecuali bagian khusus Windows bisa dijalankan di Linux dengan
game tiruan:

```
cargo run --release -p ets2-panel
cargo run --release -p ets2-panel-plugin --example fakegame -- 300
cargo test --workspace
```

Arsitektur dan hasil riset ada di [RND.md](RND.md), rencana di [PLAN.md](PLAN.md).
Setiap push ke `main` menghasilkan rilis `unstable`; tag `v*` menghasilkan rilis
stabil. Versi di `Cargo.toml` harus sama dengan tag-nya.

## Lisensi

[MIT](LICENSE)
