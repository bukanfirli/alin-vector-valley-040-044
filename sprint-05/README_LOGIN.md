# Login dan Menjalankan Vector Valley — Sprint 05

## Persiapan

Pasang Rust/Cargo, `wasm-pack`, dan perangkat build C/C++ yang sesuai dengan platform. Buka terminal di folder utama `sprint-05`, lalu jalankan:

```sh
rustup target add wasm32-unknown-unknown
cd game_wasm
cargo test --locked
wasm-pack build --target web --out-dir ../public/pkg
cd ../server
cargo run --locked
```

Tes latihan dapat gagal sebelum fungsi di `game_wasm/src/tower.rs` selesai diimplementasikan. Setelah mengubahnya, jalankan kembali tes dan build WASM. Server harus tetap berjalan saat bermain.

## Login

Buka <http://localhost:43108/>. Akun uji yang digunakan:

- Username: `251524044`
- Kata sandi: `kwekganteng`

Login pertama dengan username yang belum terdaftar akan membuat akun lokal. Jika akun ini sudah terdaftar, gunakan kata sandi yang sama. Gunakan kredensial tersebut hanya untuk pengujian aplikasi lokal; jangan gunakan ulang kata sandi dari layanan lain. Setelah server dimulai ulang, login dengan akun yang sama untuk memeriksa progres tersimpan.

Login ditangani server lokal melalui `/api/login`; tidak memerlukan layanan login eksternal. Port bawaan adalah `43108` dan dapat diubah melalui variabel lingkungan `VECTOR_VALLEY_PORT`.

## Data lokal

Database SQLite berada di `server/game.db` dan dibuat serta dimigrasikan saat server dijalankan. Untuk pengumpulan ini, sertakan database sesuai instruksi dosen. Database menyimpan akun uji dan progres yang tersimpan; pastikan tidak ada akun atau data pribadi lain di dalamnya.
