# GhOGhNOOS translation review — Türkçe (tr)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | iç hata: tanımsız etiket |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | «{2}» işlevinin {1}. bağımsız değişkeni {3} olmalı ama {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | «{1}» işlevi: beklenen bağımsız değişken sayısı: {2}, verilen: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | {1} değeri {2} değişkeninde saklanamaz |  |
| `check.bad_target` | Invalid assignment target | Geçersiz atama hedefi |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | İşlenen türleri farklı: {1} ve {2} (otomatik dönüştürme yok; int() veya float() kullanın) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue yalnızca bir döngünün içinde kullanılabilir |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | «{1}» yerleşik işlevi: beklenen bağımsız değişken sayısı: {2}, verilen: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | «{1}» tür parametresi bağımsız değişkenlerden çıkarılamıyor |  |
| `check.comparison` | comparison | karşılaştırma |  |
| `check.cond_bool` | The condition must be Bool, not {1} | Koşul {1} değil Bool olmalıdır |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Bildirilen {1} türü, değerin {2} türüyle uyuşmuyor |  |
| `check.dup_arg` | Argument «{1}» is repeated | «{1}» bağımsız değişkeni tekrarlanmış |  |
| `check.dup_field` | Field «{1}» is repeated | «{1}» alanı tekrarlanmış |  |
| `check.dup_fn` | Function «{1}» is defined more than once | «{1}» işlevi birden fazla kez tanımlanmış |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | «{1}» genel değişkeni birden fazla kez tanımlanmış |  |
| `check.dup_param` | Parameter «{1}» is repeated | «{1}» parametresi tekrarlanmış |  |
| `check.dup_type` | Type «{1}» is defined more than once | «{1}» türü birden fazla kez tanımlanmış |  |
| `check.dup_variant` | Variant «{1}» is repeated | «{1}» varyantı tekrarlanmış |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | Boş listenin türü yok; türü yazın, örneğin let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Boş Map'in türü yok; türü yazın, örneğin {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float bir Int/Float/Str bağımsız değişkeni alır |  |
| `check.for_range` | The bounds of a for range must be Int | for aralığının sınırları Int olmalıdır |  |
| `check.for_type` | A for loop cannot iterate over type {1} | for döngüsü {1} türü üzerinde dolaşamaz |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | «{1}» değişkeni değiştirilemez; var ile tanımlayın |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | {2} için «{1}» uygulamasında «{3}» yöntemi eksik |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | «{2}» uygulamasındaki «{1}» yöntemi trait imzasıyla uyuşmuyor |  |
| `check.index_type` | The index must be Int, not {1} | Dizin {1} değil Int olmalıdır |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int bir Int/Float/Bool/Str bağımsız değişkeni alır |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | «{1}» parametresinin türü bilinmiyor; türü yazın, örneğin (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len tam olarak bir Str bağımsız değişkeni alır |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | Döngü koşulu {1} değil Bool olmalıdır |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | Map anahtarı {1} değil Int, Str veya Bool olmalıdır |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | Map anahtarı {2} değil {1} olmalıdır |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match eksiksiz değil; şu varyantlar kapsanmıyor: {1} |  |
| `check.match_type` | match is not possible on type {1} | {1} türünde match kullanılamaz |  |
| `check.match_wild` | match on {1} needs a _ arm | {1} üzerinde match için _ dalı gerekir |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | «{1}» işlevi her yolda bir {2} değeri döndürmelidir |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | Liste öğeleri aynı türde olmalıdır: {1} ve {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» yalnızca değiştirilebilir bir değişkende (var) kullanılabilir |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | «{1}» struct'ında «{2}» adlı alan yok |  |
| `check.no_fields` | Type {1} has no fields | {1} türünün alanı yok |  |
| `check.no_method` | Type {1} has no method named «{2}» | {1} türünde «{2}» adlı yöntem yok |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | «{1}» enum'unda «{2}» adlı varyant yok |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | None'ın türü bilinmiyor; türü yazın, örneğin {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» bir işlev değil ve çağrılamaz |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | {1} türü «{2}» trait'ini uygulamıyor |  |
| `check.not_indexable` | Type {1} cannot be indexed | {1} türü dizinlenemez |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | {1} işleci {2} türü için tanımlı değil |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | «{1}» deseni {2} türüne uymuyor |  |
| `check.print_unit` | A Unit value cannot be printed | Unit değeri yazdırılamaz |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | «{1}» değişkeni bu kapsamda zaten tanımlı |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | «{1}» adı yerleşik bir işlev için ayrılmıştır |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Result'ın tam türü bilinmiyor; türü yazın, örneğin {1} |  |
| `check.return_outside` | return is not allowed outside a function | return bir işlevin dışında kullanılamaz |  |
| `check.return_type` | The function must return {1} but returns {2} | İşlev {1} döndürmeli ama {2} döndürüyor |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str tam olarak bir (Unit olmayan) bağımsız değişken alır |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? yalnızca Option veya Result döndüren bir işlevin içinde kullanılabilir |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | ? hata türü ({1}) işlevin hata türüyle ({2}) uyuşmuyor |  |
| `check.try_type` | ? cannot be used on type {1} | ? {1} türünde kullanılamaz |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | «{1}» türü: beklenen tür parametresi sayısı: {2}, verilen: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | İşleç {1} türünde kullanılamaz |  |
| `check.undefined_fn` | Function «{1}» is not defined | «{1}» işlevi tanımlı değil |  |
| `check.undefined_var` | Variable «{1}» is not defined | «{1}» değişkeni tanımlı değil |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Unit değeri bir değişkende saklanamaz |  |
| `check.unknown_trait` | Trait «{1}» is not defined | «{1}» trait'i tanımlı değil |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | «{1}» varyantı: beklenen değer sayısı: {2}, verilen: {3} |  |
| `err.prefix` | error [line {1}]: {2} | hata [satır {1}]: {2} |  |
| `font.invalid` | Invalid font file | Geçersiz yazı tipi dosyası |  |
| `font.missing_table` | The font has no {1} table | Yazı tipinde {1} tablosu yok |  |
| `font.no_cmap` | The font has no usable cmap | Yazı tipinde kullanılabilir cmap yok |  |
| `font.read_failed` | Could not read font «{1}»: {2} | «{1}» yazı tipi okunamadı: {2} |  |
| `gen.bool_binary` | Bool binary operator | Bool ikili işleci |  |
| `gen.break_outside` | break outside a loop | döngü dışında break |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | «{1}» yerleşik işlevi (şimdilik yalnızca yorumlayıcıda) |  |
| `gen.continue_outside` | continue outside a loop | döngü dışında continue |  |
| `gen.float_fn` | the float function | float işlevi |  |
| `gen.float_type` | the Float type | Float türü |  |
| `gen.fn_missing` | function not found | işlev bulunamadı |  |
| `gen.globals` | global variables (interpreter only for now) | genel değişkenler (şimdilik yalnızca yorumlayıcıda) |  |
| `gen.int_binary` | Int binary operator | Int ikili işleci |  |
| `gen.int_conv` | int() on Float and Str | Float ve Str üzerinde int() |  |
| `gen.internal` | Internal code generator error: {1} | Kod üreticisi iç hatası: {1} |  |
| `gen.len_non_str` | len on a non-Str value | Str olmayan bir değerde len |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, listeler ve Map (şimdilik yalnızca yorumlayıcıda) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, adsız işlevler ve \|> (şimdilik yalnızca yorumlayıcıda) |  |
| `gen.print_type` | printing this type | bu türü yazdırma |  |
| `gen.rt_div0` | runtime error: division by zero | çalışma zamanı hatası: sıfıra bölme |  |
| `gen.rt_oom` | runtime error: out of heap memory | çalışma zamanı hatası: heap belleği tükendi |  |
| `gen.rt_overflow` | runtime error: integer overflow | çalışma zamanı hatası: tamsayı taşması |  |
| `gen.str_order` | ordering comparison of strings | dizelerin sıralama karşılaştırması |  |
| `gen.str_type` | str() on this type | bu türde str() |  |
| `gen.unary` | unary operator | tekli işleç |  |
| `gen.unit_op` | operator on Unit | Unit üzerinde işleç |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} yerel arka uçta henüz desteklenmiyor (run komutunu kullanın) |  |
| `gen.unsupported_word` | unsupported | desteklenmiyor |  |
| `gen.var_missing` | variable not found | değişken bulunamadı |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Bilinmeyen kaçış dizisi: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Geçersiz kayan noktalı sayı |  |
| `lex.bad_hex` | Invalid hexadecimal number | Geçersiz onaltılık sayı |  |
| `lex.bang` | '!' alone is not allowed; use not or != | Tek başına '!' kullanılamaz; not veya != kullanın |  |
| `lex.dot` | A single '.' is not part of the language yet | Tek başına '.' henüz dilin parçası değil |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Beklenmeyen kapanış parantezi |  |
| `lex.indent` | Indentation does not match any outer level | Girinti hiçbir dış düzeyle eşleşmiyor |  |
| `lex.int_too_big` | Integer literal is too large | Tamsayı değeri çok büyük |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Kodda Farsça/Arapça rakamlara izin verilmez; 0-9 kullanın (dizelerin içinde serbest) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» bir anahtar sözcük değil; GhOGhNOOS kodu İngilizce yazılır: «{2}» kullanın |  |
| `lex.tab` | Tabs are not allowed; use spaces | Sekme karakterine izin verilmez; boşluk kullanın |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Kapatılmamış parantez |  |
| `lex.unknown_char` | Unknown character: '{1}' | Bilinmeyen karakter: '{1}' |  |
| `lex.unterminated` | Unterminated string | Kapatılmamış dize |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | «{1}» yerleşik işlevi uygulanmamış |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | «{1}» çalıştırılamadı: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Program {1} ms sonra durduruldu (süre sınırına ulaşıldı) |  |
| `main.built` | Built: {1} ({2} bytes) | Oluşturuldu: {1} ({2} bayt) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | «{1}» modülü bulunamadı (dosya {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | «{1}» modülü yalnızca bildirimler içerebilir (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | hata: dosya yolu verilmedi |  |
| `main.ok` | OK: no errors found | Tamam: hata bulunamadı |  |
| `main.options` | Options: | Seçenekler: |  |
| `main.perm_read` | Reading the permissions failed: {1} | İzinler okunamadı: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Çalıştırma izni ayarlanamadı: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | «{1}» dosyası okunamıyor: {2} |  |
| `main.thread` | Could not create a thread | İş parçacığı oluşturulamadı |  |
| `main.u_ast` | show the syntax tree | sözdizimi ağacını göster |  |
| `main.u_build` | build a native executable (Linux x86-64) | yerel çalıştırılabilir dosya oluştur (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | yerleşik işlevleri listele |  |
| `main.u_check` | check syntax and types only | yalnızca sözdizimi ve türleri denetle |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | hataları error:LINE: ileti biçiminde yazdır (araçlar ve IDE için) |  |
| `main.u_lang` | message language: one of 30 language codes (default: GH_LANG or fa) | iletilerin dili: 30 dil kodundan biri (varsayılan: GH_LANG veya fa) |  |
| `main.u_run` | type-check and run with the interpreter | türleri denetle ve yorumlayıcıyla çalıştır |  |
| `main.u_tokens` | show the tokens | belirteçleri göster |  |
| `main.u_version` | show the version | sürümü göster |  |
| `main.unknown_cmd` | Unknown command: {1} | Bilinmeyen komut: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | «{1}» dili desteklenmiyor; diller: {2} |  |
| `main.usage` | Usage: | Kullanım: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | «{1}» yazılamadı: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | hata [satır {1}]: geçersiz ifade: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | parametre adından sonra ':' |  |
| `parse.end_of_line` | end of line | satır sonu |  |
| `parse.enum_name` | an enum name | bir enum adı |  |
| `parse.expected` | Expected {1} but found {2} | {1} bekleniyordu ama {2} bulundu |  |
| `parse.field_name` | a field name | bir alan adı |  |
| `parse.fn_name` | a function name | bir işlev adı |  |
| `parse.global_name` | a global variable name | bir genel değişken adı |  |
| `parse.indent` | an indented block | girintili bir blok |  |
| `parse.loop_var` | a loop variable name | bir döngü değişkeni adı |  |
| `parse.member_name` | a method or field name | bir yöntem veya alan adı |  |
| `parse.module_name` | a module name | bir modül adı |  |
| `parse.newline_after_colon` | a new line after ':' | ':' sonrasında yeni satır |  |
| `parse.param_name` | a parameter name | bir parametre adı |  |
| `parse.pattern` | a pattern | bir desen |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | \|> işaretinin sağ tarafı bir işlev çağrısı olmalıdır |  |
| `parse.struct_name` | a struct name | bir struct adı |  |
| `parse.trait_name` | a trait name | bir trait adı |  |
| `parse.type_name` | a type name | bir tür adı |  |
| `parse.type_param_name` | a type parameter name | bir tür parametresi adı |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | «{1}» türü yok (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | bir değişken adı |  |
| `parse.variant_name` | a variant name | bir varyant adı |  |
| `plat.closed` | The display connection was closed | Ekran bağlantısı kapandı |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | {1} ekranına bağlanılamadı: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Henüz açık bir pencere veya tuval yok (önce win_open veya canvas_open çağırın) |  |
| `plat.no_display` | The DISPLAY variable is not set | DISPLAY değişkeni ayarlanmamış |  |
| `plat.no_window` | The window is not open | Pencere açık değil |  |
| `plat.refused` | The display refused the connection: {1} | Ekran bağlantıyı reddetti: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Ekrana gönderilemedi: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | uyarı: pencere açılamadı ({1}); ekran dışı tuvalle devam ediliyor |  |
| `plat.x11_error` | X11 error code {1} | X11 hata kodu {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Kesik PNG parçası |  |
| `png.bad_color` | Unknown PNG color type | Bilinmeyen PNG renk türü |  |
| `png.bad_data` | Invalid PNG data | Geçersiz PNG verisi |  |
| `png.bad_filter` | Invalid PNG filter | Geçersiz PNG filtresi |  |
| `png.not_png` | Not a PNG file | PNG dosyası değil |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Yalnızca 8 bit, taramalı olmayan PNG desteklenir |  |
| `png.short` | Image data is too short | Görüntü verisi çok kısa |  |
| `rt.bad_conv` | invalid conversion | geçersiz dönüştürme |  |
| `rt.bad_op` | invalid operator (internal error) | geçersiz işleç (iç hata) |  |
| `rt.bad_types` | incompatible types (internal error) | uyumsuz türler (iç hata) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | geçersiz tekli işleç (iç hata) |  |
| `rt.div0` | division by zero | sıfıra bölme |  |
| `rt.expect_bool` | internal error: expected Bool | iç hata: Bool bekleniyordu |  |
| `rt.expect_int` | internal error: expected Int | iç hata: Int bekleniyordu |  |
| `rt.index` | Index {1} is out of range (length {2}) | {1} dizini aralık dışında (uzunluk {2}) |  |
| `rt.len_str` | len only works on Str | len yalnızca Str ile çalışır |  |
| `rt.no_key` | Key {1} is not in the Map | {1} anahtarı Map'te yok |  |
| `rt.overflow` | integer overflow | tamsayı taşması |  |
| `rt.pop_empty` | pop is not possible on an empty list | Boş listede pop yapılamaz |  |
| `rt.prefix` | runtime error [line {1}]: {2} | çalışma zamanı hatası [satır {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | sıfıra bölmeden kalan |  |
| `rt.stack` | Recursion is too deep (stack overflow) | Özyineleme çok derin (yığın taşması) |  |
| `rt.str_to_float` | The string cannot be converted to Float | Dize Float türüne dönüştürülemez |  |
| `rt.str_to_int` | The string cannot be converted to Int | Dize Int türüne dönüştürülemez |  |
| `rt.undefined_fn` | undefined function | tanımsız işlev |  |
| `rt.undefined_var` | undefined variable | tanımsız değişken |  |
| `rt.unwrap_err` | unwrap on Err: {1} | Err üzerinde unwrap: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | None üzerinde unwrap yapılamaz |  |
| `zlib.bad_block` | Invalid block type | Geçersiz blok türü |  |
| `zlib.bad_distance` | Invalid distance | Geçersiz mesafe |  |
| `zlib.bad_huffman` | Invalid Huffman code | Geçersiz Huffman kodu |  |
| `zlib.bad_length` | Invalid length | Geçersiz uzunluk |  |
| `zlib.distance_far` | Distance points before the start of the data | Mesafe verinin başlangıcından önceyi gösteriyor |  |
| `zlib.repeat` | Repeat code without a previous length | Önceki uzunluk olmadan tekrar kodu |  |
| `zlib.stored_short` | Truncated stored block | Kesik saklanan blok |  |
| `zlib.truncated` | Compressed data is truncated | Sıkıştırılmış veri kesik |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | GhOGhNOOS Derleyicisi |  |
| `cmd.about` | About | Hakkında |  |
| `cmd.ast` | Show Syntax Tree | Sözdizimi Ağacını Göster |  |
| `cmd.build` | Build Native Executable | Yerel Çalıştırılabilir Dosya Oluştur |  |
| `cmd.change_language` | Change Display Language | Görüntüleme Dilini Değiştir |  |
| `cmd.clear_terminal` | Clear Terminal | Terminali Temizle |  |
| `cmd.close_editor` | Close Editor | Düzenleyiciyi Kapat |  |
| `cmd.command_palette` | Command Palette... | Komut Paleti... |  |
| `cmd.compile` | Compile | Derle |  |
| `cmd.copy` | Copy | Kopyala |  |
| `cmd.cut` | Cut | Kes |  |
| `cmd.delete_line` | Delete Line | Satırı Sil |  |
| `cmd.exit` | Exit | Çıkış |  |
| `cmd.explorer` | Explorer | Gezgin |  |
| `cmd.find` | Find | Bul |  |
| `cmd.go_to_line` | Go to Line... | Satıra Git... |  |
| `cmd.install_extension` | Install VS Code Extension | VS Code Uzantısını Yükle |  |
| `cmd.language_guide` | Language Guide | Dil Kılavuzu |  |
| `cmd.maximize` | Maximize Window | Pencereyi Büyüt |  |
| `cmd.move_line_down` | Move Line Down | Satırı Aşağı Taşı |  |
| `cmd.move_line_up` | Move Line Up | Satırı Yukarı Taşı |  |
| `cmd.new_file` | New File | Yeni Dosya |  |
| `cmd.new_terminal` | New Terminal | Yeni Terminal |  |
| `cmd.open_folder` | Open Folder... | Klasör Aç... |  |
| `cmd.paste` | Paste | Yapıştır |  |
| `cmd.quick_open` | Go to File... | Dosyaya Git... |  |
| `cmd.redo` | Redo | Yinele |  |
| `cmd.replace` | Replace | Değiştir |  |
| `cmd.reset_zoom` | Reset Zoom | Yakınlaştırmayı Sıfırla |  |
| `cmd.run` | Run Program | Programı Çalıştır |  |
| `cmd.run_view` | Run and Build | Çalıştır ve Derle |  |
| `cmd.samples` | Sample Code | Örnek Kod |  |
| `cmd.save` | Save | Kaydet |  |
| `cmd.save_all` | Save All | Tümünü Kaydet |  |
| `cmd.search` | Search | Ara |  |
| `cmd.select_all` | Select All | Tümünü Seç |  |
| `cmd.settings` | Open Settings File | Ayarlar Dosyasını Aç |  |
| `cmd.toggle_comment` | Toggle Line Comment | Satır Açıklamasını Aç/Kapat |  |
| `cmd.toggle_minimap` | Toggle Minimap | Mini Haritayı Aç/Kapat |  |
| `cmd.toggle_panel` | Toggle Panel | Paneli Aç/Kapat |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Birincil Kenar Çubuğunu Aç/Kapat |  |
| `cmd.tokens` | Show Tokens | Belirteçleri Göster |  |
| `cmd.undo` | Undo | Geri Al |  |
| `cmd.zoom_in` | Zoom In | Yakınlaştır |  |
| `cmd.zoom_out` | Zoom Out | Uzaklaştır |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Gezginden bir dosya açın veya yeni dosya için Ctrl+N tuşlarına basın. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Gezgindeki Klasörleri Daralt |  |
| `explorer.refresh` | Refresh Explorer | Gezgini Yenile |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | GhOGhNOOS dil desteği: söz dizimi vurgulama, kod parçacıkları, ayraçlar ve dosya simgeleri. |  |
| `find.none` | No results | Sonuç yok |  |
| `find.of` | {i} of {n} | {i} / {n} |  |
| `find.placeholder` | Find | Bul |  |
| `find.replace_placeholder` | Replace | Değiştir |  |
| `folder.placeholder` | Type a folder path and press Enter. | Bir klasör yolu yazıp Enter tuşuna basın. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | 1 ile {n} arasında bir satır numarası yazın. |  |
| `lang.placeholder` | Select Display Language | Görüntüleme Dilini Seçin |  |
| `menu.edit` | Edit | Düzen |  |
| `menu.file` | File | Dosya |  |
| `menu.go` | Go | Git |  |
| `menu.help` | Help | Yardım |  |
| `menu.run` | Run | Çalıştır |  |
| `menu.selection` | Selection | Seçim |  |
| `menu.terminal` | Terminal | Terminal |  |
| `menu.view` | View | Görünüm |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS bir programlama dilidir. Bu IDE tamamen GhOGhNOOS ile yazılmıştır. |  |
| `msg.build_ok` | Executable created: {f} | Çalıştırılabilir dosya oluşturuldu: {f} |  |
| `msg.building` | Building native executable {f}... | Yerel çalıştırılabilir dosya {f} oluşturuluyor... |  |
| `msg.compile_ok` | Compilation finished successfully. | Derleme başarıyla tamamlandı. |  |
| `msg.compiling` | Compiling {f}... | {f} derleniyor... |  |
| `msg.created` | Created {f} | Oluşturuldu: {f} |  |
| `msg.debug` | Debug ({m}): | Hata ayıklama ({m}): |  |
| `msg.done` | Done. | Tamamlandı. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | VS Code uzantısı yüklenemedi. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | VS Code uzantısı {p} konumuna yüklendi. Kullanmak için VS Code'u yeniden yükleyin. |  |
| `msg.folder_missing` | Folder not found: {f} | Klasör bulunamadı: {f} |  |
| `msg.language` | Display language: {l} | Görüntüleme dili: {l} |  |
| `msg.open_qq` | Open a .gh file first. | Önce bir .gh dosyası açın. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | GhOGhNOOS IDE hazır. |  |
| `msg.run_ok` | Program finished successfully. | Program başarıyla tamamlandı. |  |
| `msg.running` | Running {f}: | {f} çalıştırılıyor: |  |
| `msg.save_failed` | Could not save {f} | {f} kaydedilemedi |  |
| `msg.saved` | Saved {f} | Kaydedildi: {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Komutlar proje klasöründe çalışır (10 saniye sınırı). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Programlar 10 saniye sonra otomatik olarak durur. |  |
| `palette.placeholder` | Type the name of a command to run. | Çalıştırılacak komutun adını yazın. |  |
| `panel.close` | Close Panel | Paneli Kapat |  |
| `panel.messages` | MESSAGES | İLETİLER |  |
| `panel.output` | OUTPUT | ÇIKTI |  |
| `panel.problems` | PROBLEMS | SORUNLAR |  |
| `panel.terminal` | TERMINAL | TERMİNAL |  |
| `problems.none` | No problems have been detected in the workspace. | Çalışma alanında sorun algılanmadı. |  |
| `quickopen.placeholder` | Search files by name | Dosyaları ada göre ara |  |
| `search.none` | No results found. | Sonuç bulunamadı. |  |
| `search.placeholder` | Search | Ara |  |
| `search.results` | Results: {n} (files: {f}) | Sonuçlar: {n} (dosyalar: {f}) |  |
| `status.errors` | Errors in program | Programda hatalar var |  |
| `status.ln_col` | Ln {l}, Col {c} | Satır {l}, Sütun {c} |  |
| `status.ready` | Ready | Hazır |  |
| `status.spaces` | Spaces: 4 | Boşluk: 4 |  |
| `view.explorer` | EXPLORER | GEZGİN |  |
| `view.nothing_built` | Nothing has been built yet. | Henüz hiçbir şey derlenmedi. |  |
| `view.outputs` | BUILD OUTPUTS | DERLEME ÇIKTILARI |  |
| `view.run` | RUN AND BUILD | ÇALIŞTIR VE DERLE |  |
| `view.search` | SEARCH | ARA |  |
