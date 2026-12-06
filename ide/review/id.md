# GhOGhNOOS translation review — Bahasa Indonesia (id)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | kesalahan internal: label tidak didefinisikan |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | Argumen {1} dari «{2}» harus {3} tetapi {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Fungsi «{1}»: jumlah argumen yang diharapkan: {2}, diberikan: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Tidak dapat menyimpan nilai {1} ke variabel {2} |  |
| `check.bad_target` | Invalid assignment target | Target penugasan tidak valid |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Tipe operan berbeda: {1} dan {2} (tidak ada konversi otomatis; gunakan int() atau float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue hanya diizinkan di dalam perulangan |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Fungsi bawaan «{1}»: jumlah argumen yang diharapkan: {2}, diberikan: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | Parameter tipe «{1}» tidak dapat disimpulkan dari argumen |  |
| `check.comparison` | comparison | perbandingan |  |
| `check.cond_bool` | The condition must be Bool, not {1} | Kondisi harus Bool, bukan {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Tipe yang dideklarasikan {1} tidak cocok dengan tipe nilai {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | Argumen «{1}» berulang |  |
| `check.dup_field` | Field «{1}» is repeated | Field «{1}» berulang |  |
| `check.dup_fn` | Function «{1}» is defined more than once | Fungsi «{1}» didefinisikan lebih dari sekali |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | Variabel global «{1}» didefinisikan lebih dari sekali |  |
| `check.dup_param` | Parameter «{1}» is repeated | Parameter «{1}» berulang |  |
| `check.dup_type` | Type «{1}» is defined more than once | Tipe «{1}» didefinisikan lebih dari sekali |  |
| `check.dup_variant` | Variant «{1}» is repeated | Varian «{1}» berulang |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | Daftar kosong tidak memiliki tipe; tuliskan tipenya, misalnya let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Map kosong tidak memiliki tipe; tuliskan tipenya, misalnya {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float menerima satu argumen Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | Batas rentang for harus Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | Perulangan for tidak dapat menelusuri tipe {1} |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | Variabel «{1}» tidak dapat diubah; deklarasikan dengan var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | Implementasi «{1}» untuk {2} tidak memiliki metode «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | Metode «{1}» pada implementasi «{2}» tidak cocok dengan tanda tangan trait |  |
| `check.index_type` | The index must be Int, not {1} | Indeks harus Int, bukan {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int menerima satu argumen Int/Float/Bool/Str |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | Tipe parameter «{1}» tidak diketahui; tuliskan tipenya, misalnya (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len menerima tepat satu argumen Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | Kondisi perulangan harus Bool, bukan {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | Kunci Map harus Int, Str, atau Bool, bukan {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | Kunci Map harus {1}, bukan {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match tidak lengkap; varian berikut belum ditangani: {1} |  |
| `check.match_type` | match is not possible on type {1} | match tidak dapat digunakan pada tipe {1} |  |
| `check.match_wild` | match on {1} needs a _ arm | match pada {1} memerlukan cabang _ |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | Fungsi «{1}» harus mengembalikan nilai {2} di setiap jalur |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | Elemen daftar harus bertipe sama: {1} dan {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» hanya dapat digunakan pada variabel yang dapat diubah (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | Struct «{1}» tidak memiliki field bernama «{2}» |  |
| `check.no_fields` | Type {1} has no fields | Tipe {1} tidak memiliki field |  |
| `check.no_method` | Type {1} has no method named «{2}» | Tipe {1} tidak memiliki metode bernama «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | Enum «{1}» tidak memiliki varian bernama «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | Tipe None tidak diketahui; tuliskan tipenya, misalnya {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» bukan fungsi dan tidak dapat dipanggil |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | Tipe {1} tidak mengimplementasikan trait «{2}» |  |
| `check.not_indexable` | Type {1} cannot be indexed | Tipe {1} tidak dapat diindeks |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | Operator {1} tidak didefinisikan untuk tipe {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | Pola «{1}» tidak cocok dengan tipe {2} |  |
| `check.print_unit` | A Unit value cannot be printed | Nilai Unit tidak dapat dicetak |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | Variabel «{1}» sudah didefinisikan dalam cakupan ini |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | Nama «{1}» dicadangkan untuk fungsi bawaan |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Tipe lengkap Result tidak diketahui; tuliskan tipenya, misalnya {1} |  |
| `check.return_outside` | return is not allowed outside a function | return tidak diizinkan di luar fungsi |  |
| `check.return_type` | The function must return {1} but returns {2} | Fungsi harus mengembalikan {1} tetapi mengembalikan {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str menerima tepat satu argumen (bukan Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? hanya diizinkan di dalam fungsi yang mengembalikan Option atau Result |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | Tipe kesalahan ? ({1}) tidak cocok dengan tipe kesalahan fungsi ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | ? tidak dapat digunakan pada tipe {1} |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | Tipe «{1}»: jumlah parameter tipe yang diharapkan: {2}, diberikan: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | Operator tidak dapat digunakan pada tipe {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | Fungsi «{1}» tidak didefinisikan |  |
| `check.undefined_var` | Variable «{1}» is not defined | Variabel «{1}» tidak didefinisikan |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Nilai Unit tidak dapat disimpan dalam variabel |  |
| `check.unknown_trait` | Trait «{1}» is not defined | Trait «{1}» tidak didefinisikan |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | Varian «{1}»: jumlah nilai yang diharapkan: {2}, diberikan: {3} |  |
| `err.prefix` | error [line {1}]: {2} | kesalahan [baris {1}]: {2} |  |
| `font.invalid` | Invalid font file | File font tidak valid |  |
| `font.missing_table` | The font has no {1} table | Font tidak memiliki tabel {1} |  |
| `font.no_cmap` | The font has no usable cmap | Font tidak memiliki cmap yang dapat digunakan |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Tidak dapat membaca font «{1}»: {2} |  |
| `gen.bool_binary` | Bool binary operator | operator biner Bool |  |
| `gen.break_outside` | break outside a loop | break di luar perulangan |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | fungsi bawaan «{1}» (untuk sementara hanya di interpreter) |  |
| `gen.continue_outside` | continue outside a loop | continue di luar perulangan |  |
| `gen.float_fn` | the float function | fungsi float |  |
| `gen.float_type` | the Float type | tipe Float |  |
| `gen.fn_missing` | function not found | fungsi tidak ditemukan |  |
| `gen.globals` | global variables (interpreter only for now) | variabel global (untuk sementara hanya di interpreter) |  |
| `gen.int_binary` | Int binary operator | operator biner Int |  |
| `gen.int_conv` | int() on Float and Str | int() pada Float dan Str |  |
| `gen.internal` | Internal code generator error: {1} | Kesalahan internal pembuat kode: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len pada nilai bukan Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, daftar, dan Map (untuk sementara hanya di interpreter) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, fungsi anonim, dan \|> (untuk sementara hanya di interpreter) |  |
| `gen.print_type` | printing this type | mencetak tipe ini |  |
| `gen.rt_div0` | runtime error: division by zero | kesalahan runtime: pembagian dengan nol |  |
| `gen.rt_oom` | runtime error: out of heap memory | kesalahan runtime: memori heap habis |  |
| `gen.rt_overflow` | runtime error: integer overflow | kesalahan runtime: luapan bilangan bulat |  |
| `gen.str_order` | ordering comparison of strings | perbandingan urutan string |  |
| `gen.str_type` | str() on this type | str() pada tipe ini |  |
| `gen.unary` | unary operator | operator unary |  |
| `gen.unit_op` | operator on Unit | operator pada Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} belum didukung oleh backend native (gunakan perintah run) |  |
| `gen.unsupported_word` | unsupported | tidak didukung |  |
| `gen.var_missing` | variable not found | variabel tidak ditemukan |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Urutan escape tidak dikenal: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Bilangan pecahan tidak valid |  |
| `lex.bad_hex` | Invalid hexadecimal number | Bilangan heksadesimal tidak valid |  |
| `lex.bang` | '!' alone is not allowed; use not or != | '!' saja tidak diizinkan; gunakan not atau != |  |
| `lex.dot` | A single '.' is not part of the language yet | '.' tunggal belum menjadi bagian dari bahasa |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Kurung tutup yang tidak terduga |  |
| `lex.indent` | Indentation does not match any outer level | Indentasi tidak cocok dengan tingkat luar mana pun |  |
| `lex.int_too_big` | Integer literal is too large | Literal bilangan bulat terlalu besar |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Angka Persia/Arab tidak diizinkan dalam kode; gunakan 0-9 (boleh di dalam string) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» bukan kata kunci; kode GhOGhNOOS ditulis dalam bahasa Inggris: gunakan «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Tab tidak diizinkan; gunakan spasi |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Kurung tidak ditutup |  |
| `lex.unknown_char` | Unknown character: '{1}' | Karakter tidak dikenal: '{1}' |  |
| `lex.unterminated` | Unterminated string | String tidak ditutup |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | Fungsi bawaan «{1}» belum diimplementasikan |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Gagal menjalankan «{1}»: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Program dihentikan setelah {1} md (batas waktu tercapai) |  |
| `main.built` | Built: {1} ({2} bytes) | Dibangun: {1} ({2} byte) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | Modul «{1}» tidak ditemukan (file {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | Modul «{1}» hanya boleh berisi deklarasi (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | kesalahan: jalur file tidak diberikan |  |
| `main.ok` | OK: no errors found | OK: tidak ada kesalahan |  |
| `main.options` | Options: | Opsi: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Gagal membaca izin: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Gagal mengatur izin eksekusi: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Tidak dapat membaca file «{1}»: {2} |  |
| `main.thread` | Could not create a thread | Tidak dapat membuat thread |  |
| `main.u_ast` | show the syntax tree | tampilkan pohon sintaks |  |
| `main.u_build` | build a native executable (Linux x86-64) | bangun executable native (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | daftar fungsi bawaan |  |
| `main.u_check` | check syntax and types only | periksa sintaks dan tipe saja |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | cetak kesalahan sebagai error:LINE: pesan (untuk alat dan IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: GH_LANG or fa) | bahasa pesan: salah satu dari 30 kode bahasa (bawaan: GH_LANG atau fa) |  |
| `main.u_run` | type-check and run with the interpreter | periksa tipe lalu jalankan dengan interpreter |  |
| `main.u_tokens` | show the tokens | tampilkan token |  |
| `main.u_version` | show the version | tampilkan versi |  |
| `main.unknown_cmd` | Unknown command: {1} | Perintah tidak dikenal: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | Bahasa «{1}» tidak didukung; bahasa: {2} |  |
| `main.usage` | Usage: | Penggunaan: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | Gagal menulis «{1}»: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | kesalahan [baris {1}]: ekspresi tidak valid: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' setelah nama parameter |  |
| `parse.end_of_line` | end of line | akhir baris |  |
| `parse.enum_name` | an enum name | nama enum |  |
| `parse.expected` | Expected {1} but found {2} | Diharapkan {1} tetapi ditemukan {2} |  |
| `parse.field_name` | a field name | nama field |  |
| `parse.fn_name` | a function name | nama fungsi |  |
| `parse.global_name` | a global variable name | nama variabel global |  |
| `parse.indent` | an indented block | blok berindentasi |  |
| `parse.loop_var` | a loop variable name | nama variabel perulangan |  |
| `parse.member_name` | a method or field name | nama metode atau field |  |
| `parse.module_name` | a module name | nama modul |  |
| `parse.newline_after_colon` | a new line after ':' | baris baru setelah ':' |  |
| `parse.param_name` | a parameter name | nama parameter |  |
| `parse.pattern` | a pattern | pola |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | Sisi kanan \|> harus berupa pemanggilan fungsi |  |
| `parse.struct_name` | a struct name | nama struct |  |
| `parse.trait_name` | a trait name | nama trait |  |
| `parse.type_name` | a type name | nama tipe |  |
| `parse.type_param_name` | a type parameter name | nama parameter tipe |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Tipe «{1}» tidak ada (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | nama variabel |  |
| `parse.variant_name` | a variant name | nama varian |  |
| `plat.closed` | The display connection was closed | Koneksi tampilan ditutup |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Gagal terhubung ke tampilan {1}: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Belum ada jendela atau kanvas yang terbuka (panggil win_open atau canvas_open terlebih dahulu) |  |
| `plat.no_display` | The DISPLAY variable is not set | Variabel DISPLAY tidak diatur |  |
| `plat.no_window` | The window is not open | Jendela tidak terbuka |  |
| `plat.refused` | The display refused the connection: {1} | Tampilan menolak koneksi: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Gagal mengirim ke tampilan: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | peringatan: jendela tidak dapat dibuka ({1}); melanjutkan dengan kanvas di luar layar |  |
| `plat.x11_error` | X11 error code {1} | Kode kesalahan X11 {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Potongan PNG terpotong |  |
| `png.bad_color` | Unknown PNG color type | Tipe warna PNG tidak dikenal |  |
| `png.bad_data` | Invalid PNG data | Data PNG tidak valid |  |
| `png.bad_filter` | Invalid PNG filter | Filter PNG tidak valid |  |
| `png.not_png` | Not a PNG file | Bukan file PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Hanya PNG 8-bit tanpa interlace yang didukung |  |
| `png.short` | Image data is too short | Data gambar terlalu pendek |  |
| `rt.bad_conv` | invalid conversion | konversi tidak valid |  |
| `rt.bad_op` | invalid operator (internal error) | operator tidak valid (kesalahan internal) |  |
| `rt.bad_types` | incompatible types (internal error) | tipe tidak kompatibel (kesalahan internal) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | operator unary tidak valid (kesalahan internal) |  |
| `rt.div0` | division by zero | pembagian dengan nol |  |
| `rt.expect_bool` | internal error: expected Bool | kesalahan internal: diharapkan Bool |  |
| `rt.expect_int` | internal error: expected Int | kesalahan internal: diharapkan Int |  |
| `rt.index` | Index {1} is out of range (length {2}) | Indeks {1} di luar jangkauan (panjang {2}) |  |
| `rt.len_str` | len only works on Str | len hanya bekerja pada Str |  |
| `rt.no_key` | Key {1} is not in the Map | Kunci {1} tidak ada di Map |  |
| `rt.overflow` | integer overflow | luapan bilangan bulat |  |
| `rt.pop_empty` | pop is not possible on an empty list | pop tidak dapat dilakukan pada daftar kosong |  |
| `rt.prefix` | runtime error [line {1}]: {2} | kesalahan runtime [baris {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | sisa pembagian dengan nol |  |
| `rt.stack` | Recursion is too deep (stack overflow) | Rekursi terlalu dalam (luapan tumpukan) |  |
| `rt.str_to_float` | The string cannot be converted to Float | String tidak dapat dikonversi ke Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | String tidak dapat dikonversi ke Int |  |
| `rt.undefined_fn` | undefined function | fungsi tidak didefinisikan |  |
| `rt.undefined_var` | undefined variable | variabel tidak didefinisikan |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap pada Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | unwrap tidak dapat dilakukan pada None |  |
| `zlib.bad_block` | Invalid block type | Tipe blok tidak valid |  |
| `zlib.bad_distance` | Invalid distance | Jarak tidak valid |  |
| `zlib.bad_huffman` | Invalid Huffman code | Kode Huffman tidak valid |  |
| `zlib.bad_length` | Invalid length | Panjang tidak valid |  |
| `zlib.distance_far` | Distance points before the start of the data | Jarak menunjuk sebelum awal data |  |
| `zlib.repeat` | Repeat code without a previous length | Kode pengulangan tanpa panjang sebelumnya |  |
| `zlib.stored_short` | Truncated stored block | Blok tersimpan terpotong |  |
| `zlib.truncated` | Compressed data is truncated | Data terkompresi terpotong |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | Kompiler GhOGhNOOS |  |
| `cmd.about` | About | Tentang |  |
| `cmd.ast` | Show Syntax Tree | Tampilkan Pohon Sintaks |  |
| `cmd.build` | Build Native Executable | Bangun Executable Native |  |
| `cmd.change_language` | Change Display Language | Ubah Bahasa Tampilan |  |
| `cmd.clear_terminal` | Clear Terminal | Bersihkan Terminal |  |
| `cmd.close_editor` | Close Editor | Tutup Editor |  |
| `cmd.command_palette` | Command Palette... | Palet Perintah... |  |
| `cmd.compile` | Compile | Kompilasi |  |
| `cmd.copy` | Copy | Salin |  |
| `cmd.cut` | Cut | Potong |  |
| `cmd.delete_line` | Delete Line | Hapus Baris |  |
| `cmd.exit` | Exit | Keluar |  |
| `cmd.explorer` | Explorer | Penjelajah |  |
| `cmd.find` | Find | Cari |  |
| `cmd.go_to_line` | Go to Line... | Buka Baris... |  |
| `cmd.install_extension` | Install VS Code Extension | Pasang Ekstensi VS Code |  |
| `cmd.language_guide` | Language Guide | Panduan Bahasa |  |
| `cmd.maximize` | Maximize Window | Maksimalkan Jendela |  |
| `cmd.move_line_down` | Move Line Down | Pindahkan Baris ke Bawah |  |
| `cmd.move_line_up` | Move Line Up | Pindahkan Baris ke Atas |  |
| `cmd.new_file` | New File | File Baru |  |
| `cmd.new_terminal` | New Terminal | Terminal Baru |  |
| `cmd.open_folder` | Open Folder... | Buka Folder... |  |
| `cmd.paste` | Paste | Tempel |  |
| `cmd.quick_open` | Go to File... | Buka File... |  |
| `cmd.redo` | Redo | Ulangi |  |
| `cmd.replace` | Replace | Ganti |  |
| `cmd.reset_zoom` | Reset Zoom | Atur Ulang Zoom |  |
| `cmd.run` | Run Program | Jalankan Program |  |
| `cmd.run_view` | Run and Build | Jalankan dan Bangun |  |
| `cmd.samples` | Sample Code | Contoh Kode |  |
| `cmd.save` | Save | Simpan |  |
| `cmd.save_all` | Save All | Simpan Semua |  |
| `cmd.search` | Search | Cari |  |
| `cmd.select_all` | Select All | Pilih Semua |  |
| `cmd.settings` | Open Settings File | Buka File Pengaturan |  |
| `cmd.toggle_comment` | Toggle Line Comment | Alihkan Komentar Baris |  |
| `cmd.toggle_minimap` | Toggle Minimap | Alihkan Minimap |  |
| `cmd.toggle_panel` | Toggle Panel | Alihkan Panel |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Alihkan Bilah Samping Utama |  |
| `cmd.tokens` | Show Tokens | Tampilkan Token |  |
| `cmd.undo` | Undo | Urungkan |  |
| `cmd.zoom_in` | Zoom In | Perbesar |  |
| `cmd.zoom_out` | Zoom Out | Perkecil |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Buka file dari Penjelajah atau tekan Ctrl+N untuk membuat file. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Ciutkan Folder di Penjelajah |  |
| `explorer.refresh` | Refresh Explorer | Segarkan Penjelajah |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | Dukungan bahasa GhOGhNOOS: penyorotan sintaks, cuplikan, tanda kurung, dan ikon file. |  |
| `find.none` | No results | Tidak ada hasil |  |
| `find.of` | {i} of {n} | {i} dari {n} |  |
| `find.placeholder` | Find | Cari |  |
| `find.replace_placeholder` | Replace | Ganti |  |
| `folder.placeholder` | Type a folder path and press Enter. | Ketik jalur folder lalu tekan Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Ketik nomor baris antara 1 dan {n}. |  |
| `lang.placeholder` | Select Display Language | Pilih Bahasa Tampilan |  |
| `menu.edit` | Edit | Edit |  |
| `menu.file` | File | File |  |
| `menu.go` | Go | Buka |  |
| `menu.help` | Help | Bantuan |  |
| `menu.run` | Run | Jalankan |  |
| `menu.selection` | Selection | Pilihan |  |
| `menu.terminal` | Terminal | Terminal |  |
| `menu.view` | View | Tampilan |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS adalah bahasa pemrograman. IDE ini sepenuhnya ditulis dengan GhOGhNOOS. |  |
| `msg.build_ok` | Executable created: {f} | Executable dibuat: {f} |  |
| `msg.building` | Building native executable {f}... | Membangun executable native {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | Kompilasi berhasil. |  |
| `msg.compiling` | Compiling {f}... | Mengompilasi {f}... |  |
| `msg.created` | Created {f} | Dibuat {f} |  |
| `msg.debug` | Debug ({m}): | Debug ({m}): |  |
| `msg.done` | Done. | Selesai. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | Gagal memasang ekstensi VS Code. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | Ekstensi VS Code terpasang di {p}. Muat ulang VS Code untuk menggunakannya. |  |
| `msg.folder_missing` | Folder not found: {f} | Folder tidak ditemukan: {f} |  |
| `msg.language` | Display language: {l} | Bahasa tampilan: {l} |  |
| `msg.open_qq` | Open a .gh file first. | Buka file .gh terlebih dahulu. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | IDE GhOGhNOOS siap. |  |
| `msg.run_ok` | Program finished successfully. | Program selesai dengan sukses. |  |
| `msg.running` | Running {f}: | Menjalankan {f}: |  |
| `msg.save_failed` | Could not save {f} | Tidak dapat menyimpan {f} |  |
| `msg.saved` | Saved {f} | Tersimpan {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Perintah berjalan di folder proyek (batas 10 detik). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Program berhenti otomatis setelah 10 detik. |  |
| `palette.placeholder` | Type the name of a command to run. | Ketik nama perintah yang akan dijalankan. |  |
| `panel.close` | Close Panel | Tutup Panel |  |
| `panel.messages` | MESSAGES | PESAN |  |
| `panel.output` | OUTPUT | OUTPUT |  |
| `panel.problems` | PROBLEMS | MASALAH |  |
| `panel.terminal` | TERMINAL | TERMINAL |  |
| `problems.none` | No problems have been detected in the workspace. | Tidak ada masalah yang terdeteksi di ruang kerja. |  |
| `quickopen.placeholder` | Search files by name | Cari file berdasarkan nama |  |
| `search.none` | No results found. | Tidak ada hasil. |  |
| `search.placeholder` | Search | Cari |  |
| `search.results` | Results: {n} (files: {f}) | Hasil: {n} (file: {f}) |  |
| `status.errors` | Errors in program | Ada kesalahan dalam program |  |
| `status.ln_col` | Ln {l}, Col {c} | Brs {l}, Kol {c} |  |
| `status.ready` | Ready | Siap |  |
| `status.spaces` | Spaces: 4 | Spasi: 4 |  |
| `view.explorer` | EXPLORER | PENJELAJAH |  |
| `view.nothing_built` | Nothing has been built yet. | Belum ada yang dibangun. |  |
| `view.outputs` | BUILD OUTPUTS | HASIL BUILD |  |
| `view.run` | RUN AND BUILD | JALANKAN DAN BANGUN |  |
| `view.search` | SEARCH | CARI |  |
