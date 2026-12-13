# NumLang

**NumLang** adalah bahasa pemrograman eksperimental berbasis *opcode* angka yang dibangun dari nol menggunakan **Rust** (Lexer → Parser/AST → Tree-Walking Interpreter).

## Fitur (v0.2)
- Tipe data bilangan bulat (`i64`) dan teks (`String`) dengan penggabungan `+`
- Aritmatika dengan prioritas operator (`+`, `-`, `*`, `/`, minus unary) dan perbandingan (`==`, `!=`, `<`, `<=`, `>`, `>=`)
- Kontrol alur `if / else` dan perulangan `while`
- Input interaktif dari keyboard
- Definisi fungsi, parameter, nilai kembali (`return`), dan rekursi
- Komentar satu baris menggunakan `#`
- Mode eksekusi file `.num` dan mode interaktif (REPL)
- *Unit test* otomatis dengan `cargo test`

## Daftar Opcode

| Opcode | Fungsi | Contoh |
| :---: | :--- | :--- |
| `0` | Deklarasi / ubah variabel | `0 x = 10` |
| `1` | Cetak output ke layar | `1 ("Hasil: " + x)` |
| `2` | Percabangan (`if`) | `2 (x > 5) { 1 (x) }` |
| `3` | Alternatif (`else`, setelah `2`) | `3 { 1 (0) }` |
| `4` | Perulangan (`while`) | `4 (i < 5) { 0 i = i + 1 }` |
| `5` | Baca input keyboard ke variabel | `5 nama` |
| `6` | Definisi fungsi | `6 tambah(a, b) { 7 (a + b) }` |
| `7` | Kembalikan nilai (`return`) | `7 (a + b)` |
| `8` | Panggil fungsi sebagai perintah | `8 sapa("Lana")` |

## Contoh Kode

```text
# Menghitung faktorial secara rekursif
6 faktorial(n) {
    2 (n <= 1) {
        7 (1)
    }
    7 (n * faktorial(n - 1))
}

1 ("5! = " + faktorial(5))