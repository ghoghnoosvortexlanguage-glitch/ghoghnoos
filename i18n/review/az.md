# Qoqnoos translation review — Azərbaycan dili (az)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (150)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | daxili xəta: təyin olunmamış nişan |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | «{2}» funksiyasının {1} nömrəli arqumenti: gözlənilən tip {3}, verilən tip {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | «{1}» funksiyası: gözlənilən arqument sayı: {2}, verilən: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | {1} dəyəri {2} dəyişənində saxlanıla bilməz |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Operandların tipləri fərqlidir: {1} və {2} (avtomatik çevirmə yoxdur; int() və ya float() istifadə edin) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue yalnız dövrün içində icazəlidir |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | «{1}» daxili funksiyası: gözlənilən arqument sayı: {2}, verilən: {3} |  |
| `check.comparison` | comparison | müqayisə |  |
| `check.cond_bool` | The condition must be Bool, not {1} | Şərt {1} deyil, Bool olmalıdır |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Elan olunan {1} tipi dəyərin {2} tipinə uyğun gəlmir |  |
| `check.dup_fn` | Function «{1}» is defined more than once | «{1}» funksiyası bir neçə dəfə təyin olunub |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | «{1}» qlobal dəyişəni bir neçə dəfə təyin olunub |  |
| `check.dup_param` | Parameter «{1}» is repeated | «{1}» parametri təkrarlanır |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float bir Int/Float/Str arqumenti qəbul edir |  |
| `check.for_range` | The bounds of a for range must be Int | for aralığının sərhədləri Int olmalıdır |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | «{1}» dəyişəni dəyişdirilə bilməz; onu var ilə elan edin |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int bir Int/Float/Bool/Str arqumenti qəbul edir |  |
| `check.len_arg` | len takes exactly one Str argument | len düz bir Str arqumenti qəbul edir |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | Dövr şərti {1} deyil, Bool olmalıdır |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | «{1}» funksiyası bütün yollarda {2} dəyəri qaytarmalıdır |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | {1} operatoru {2} tipi üçün təyin olunmayıb |  |
| `check.print_unit` | A Unit value cannot be printed | Unit dəyəri çap oluna bilməz |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | «{1}» dəyişəni bu əhatədə artıq təyin olunub |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | «{1}» adı daxili funksiya üçün ayrılıb |  |
| `check.return_outside` | return is not allowed outside a function | return funksiyadan kənarda icazəli deyil |  |
| `check.return_type` | The function must return {1} but returns {2} | Funksiya {1} qaytarmalıdır, lakin {2} qaytarır |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str düz bir (Unit olmayan) arqument qəbul edir |  |
| `check.unary_type` | The operator cannot be used on type {1} | Operator {1} tipi ilə istifadə oluna bilməz |  |
| `check.undefined_fn` | Function «{1}» is not defined | «{1}» funksiyası təyin olunmayıb |  |
| `check.undefined_var` | Variable «{1}» is not defined | «{1}» dəyişəni təyin olunmayıb |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Unit dəyəri dəyişəndə saxlanıla bilməz |  |
| `err.prefix` | error [line {1}]: {2} | xəta [sətir {1}]: {2} |  |
| `font.invalid` | Invalid font file | Yanlış şrift faylı |  |
| `font.missing_table` | The font has no {1} table | Şriftdə {1} cədvəli yoxdur |  |
| `font.no_cmap` | The font has no usable cmap | Şriftdə istifadə oluna bilən cmap yoxdur |  |
| `font.read_failed` | Could not read font «{1}»: {2} | «{1}» şrifti oxuna bilmədi: {2} |  |
| `gen.bool_binary` | Bool binary operator | Bool ikili operatoru |  |
| `gen.break_outside` | break outside a loop | dövrdən kənarda break |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | «{1}» daxili funksiyası (hələlik yalnız interpretatorda) |  |
| `gen.continue_outside` | continue outside a loop | dövrdən kənarda continue |  |
| `gen.float_fn` | the float function | float funksiyası |  |
| `gen.float_type` | the Float type | Float tipi |  |
| `gen.fn_missing` | function not found | funksiya tapılmadı |  |
| `gen.globals` | global variables (interpreter only for now) | qlobal dəyişənlər (hələlik yalnız interpretatorda) |  |
| `gen.int_binary` | Int binary operator | Int ikili operatoru |  |
| `gen.int_conv` | int() on Float and Str | Float və Str üzərində int() |  |
| `gen.internal` | Internal code generator error: {1} | Kod generatorunun daxili xətası: {1} |  |
| `gen.len_non_str` | len on a non-Str value | Str olmayan dəyər üzərində len |  |
| `gen.print_type` | printing this type | bu tipin çapı |  |
| `gen.rt_div0` | runtime error: division by zero | icra xətası: sıfıra bölmə |  |
| `gen.rt_oom` | runtime error: out of heap memory | icra xətası: heap yaddaşı bitdi |  |
| `gen.rt_overflow` | runtime error: integer overflow | icra xətası: tam ədəd daşması |  |
| `gen.str_order` | ordering comparison of strings | sətirlərin sıra müqayisəsi |  |
| `gen.str_type` | str() on this type | bu tip üzərində str() |  |
| `gen.unary` | unary operator | birli operator |  |
| `gen.unit_op` | operator on Unit | Unit üzərində operator |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} hələ yerli backend tərəfindən dəstəklənmir (run əmrindən istifadə edin) |  |
| `gen.unsupported_word` | unsupported | dəstəklənmir |  |
| `gen.var_missing` | variable not found | dəyişən tapılmadı |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Naməlum escape ardıcıllığı: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Yanlış sürüşkən nöqtəli ədəd |  |
| `lex.bad_hex` | Invalid hexadecimal number | Yanlış onaltılıq ədəd |  |
| `lex.bang` | '!' alone is not allowed; use not or != | Tək '!' icazəli deyil; not və ya != istifadə edin |  |
| `lex.dot` | A single '.' is not part of the language yet | Tək '.' hələ dilin bir hissəsi deyil |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Gözlənilməz bağlayan mötərizə |  |
| `lex.indent` | Indentation does not match any outer level | Girinti heç bir xarici səviyyəyə uyğun gəlmir |  |
| `lex.int_too_big` | Integer literal is too large | Tam ədəd çox böyükdür |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Kodda fars/ərəb rəqəmlərinə icazə verilmir; 0-9 istifadə edin (sətirlərin içində olar) |  |
| `lex.persian_kw` | «{1}» is not a keyword; Qoqnoos code is written in English: use «{2}» | «{1}» açar söz deyil; Qoqnoos kodu ingiliscə yazılır: «{2}» istifadə edin |  |
| `lex.tab` | Tabs are not allowed; use spaces | Tab simvoluna icazə verilmir; boşluqdan istifadə edin |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Bağlanmamış mötərizə |  |
| `lex.unknown_char` | Unknown character: '{1}' | Naməlum simvol: '{1}' |  |
| `lex.unterminated` | Unterminated string | Bağlanmamış sətir |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | «{1}» daxili funksiyası həyata keçirilməyib |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | «{1}» işə salına bilmədi: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Proqram {1} ms sonra dayandırıldı (vaxt limitinə çatıldı) |  |
| `main.built` | Built: {1} ({2} bytes) | Quruldu: {1} ({2} bayt) |  |
| `main.no_file` | error: no file path was given | xəta: fayl yolu verilməyib |  |
| `main.ok` | OK: no errors found | OK: xəta tapılmadı |  |
| `main.options` | Options: | Seçimlər: |  |
| `main.perm_read` | Reading the permissions failed: {1} | İcazələri oxumaq alınmadı: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | İcra icazəsini təyin etmək alınmadı: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | «{1}» faylı oxuna bilmir: {2} |  |
| `main.thread` | Could not create a thread | Axın yaradıla bilmədi |  |
| `main.u_ast` | show the syntax tree | sintaksis ağacını göstər |  |
| `main.u_build` | build a native executable (Linux x86-64) | yerli icra faylı qur (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | daxili funksiyaları sırala |  |
| `main.u_check` | check syntax and types only | yalnız sintaksis və tipləri yoxla |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | xətaları error:LINE: mesaj formasında çap et (alətlər və IDE üçün) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | mesajların dili: 30 dil kodundan biri (standart: QQ_LANG və ya fa) |  |
| `main.u_run` | type-check and run with the interpreter | tipləri yoxla və interpretatorla işə sal |  |
| `main.u_tokens` | show the tokens | tokenləri göstər |  |
| `main.u_version` | show the version | versiyanı göstər |  |
| `main.unknown_cmd` | Unknown command: {1} | Naməlum əmr: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | «{1}» dili dəstəklənmir; dillər: {2} |  |
| `main.usage` | Usage: | İstifadə: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | «{1}» yazıla bilmədi: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | xəta [sətir {1}]: yanlış ifadə: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | parametr adından sonra ':' |  |
| `parse.end_of_line` | end of line | sətrin sonu |  |
| `parse.expected` | Expected {1} but found {2} | {1} gözlənilirdi, lakin {2} tapıldı |  |
| `parse.fn_name` | a function name | funksiya adı |  |
| `parse.global_name` | a global variable name | qlobal dəyişən adı |  |
| `parse.indent` | an indented block | girintili blok |  |
| `parse.loop_var` | a loop variable name | dövr dəyişəninin adı |  |
| `parse.newline_after_colon` | a new line after ':' | ':' işarəsindən sonra yeni sətir |  |
| `parse.param_name` | a parameter name | parametr adı |  |
| `parse.type_name` | a type name | tip adı |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | «{1}» tipi mövcud deyil (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | dəyişən adı |  |
| `plat.closed` | The display connection was closed | Ekran bağlantısı bağlandı |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | {1} ekranına qoşulmaq alınmadı: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Hələ heç bir pəncərə və ya kətan açılmayıb (əvvəlcə win_open və ya canvas_open çağırın) |  |
| `plat.no_display` | The DISPLAY variable is not set | DISPLAY dəyişəni təyin olunmayıb |  |
| `plat.no_window` | The window is not open | Pəncərə açıq deyil |  |
| `plat.refused` | The display refused the connection: {1} | Ekran bağlantını rədd etdi: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Ekrana göndərmək alınmadı: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | xəbərdarlıq: pəncərə açıla bilmədi ({1}); ekrandan kənar kətanla davam edilir |  |
| `plat.x11_error` | X11 error code {1} | X11 xəta kodu {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Kəsilmiş PNG hissəsi |  |
| `png.bad_color` | Unknown PNG color type | Naməlum PNG rəng tipi |  |
| `png.bad_data` | Invalid PNG data | Yanlış PNG məlumatı |  |
| `png.bad_filter` | Invalid PNG filter | Yanlış PNG filtri |  |
| `png.not_png` | Not a PNG file | PNG faylı deyil |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Yalnız 8 bitlik, növbəli olmayan PNG dəstəklənir |  |
| `png.short` | Image data is too short | Şəkil məlumatı çox qısadır |  |
| `rt.bad_conv` | invalid conversion | yanlış çevirmə |  |
| `rt.bad_op` | invalid operator (internal error) | yanlış operator (daxili xəta) |  |
| `rt.bad_types` | incompatible types (internal error) | uyğunsuz tiplər (daxili xəta) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | yanlış birli operator (daxili xəta) |  |
| `rt.div0` | division by zero | sıfıra bölmə |  |
| `rt.expect_bool` | internal error: expected Bool | daxili xəta: Bool gözlənilirdi |  |
| `rt.expect_int` | internal error: expected Int | daxili xəta: Int gözlənilirdi |  |
| `rt.len_str` | len only works on Str | len yalnız Str üzərində işləyir |  |
| `rt.overflow` | integer overflow | tam ədəd daşması |  |
| `rt.prefix` | runtime error [line {1}]: {2} | icra xətası [sətir {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | sıfıra bölmənin qalığı |  |
| `rt.stack` | Recursion is too deep (stack overflow) | Rekursiya çox dərindir (stek daşması) |  |
| `rt.str_to_float` | The string cannot be converted to Float | Sətir Float tipinə çevrilə bilməz |  |
| `rt.str_to_int` | The string cannot be converted to Int | Sətir Int tipinə çevrilə bilməz |  |
| `rt.undefined_fn` | undefined function | təyin olunmamış funksiya |  |
| `rt.undefined_var` | undefined variable | təyin olunmamış dəyişən |  |
| `zlib.bad_block` | Invalid block type | Yanlış blok tipi |  |
| `zlib.bad_distance` | Invalid distance | Yanlış məsafə |  |
| `zlib.bad_huffman` | Invalid Huffman code | Yanlış Huffman kodu |  |
| `zlib.bad_length` | Invalid length | Yanlış uzunluq |  |
| `zlib.distance_far` | Distance points before the start of the data | Məsafə məlumatın əvvəlindən qabağı göstərir |  |
| `zlib.repeat` | Repeat code without a previous length | Əvvəlki uzunluq olmadan təkrar kodu |  |
| `zlib.stored_short` | Truncated stored block | Kəsilmiş saxlanılan blok |  |
| `zlib.truncated` | Compressed data is truncated | Sıxılmış məlumat kəsilib |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | Qoqnoos Compiler | Qoqnoos Kompilyatoru |  |
| `cmd.about` | About | Haqqında |  |
| `cmd.ast` | Show Syntax Tree | Sintaksis ağacını göstər |  |
| `cmd.build` | Build Native Executable | Yerli icra faylı qur |  |
| `cmd.change_language` | Change Display Language | Ekran dilini dəyiş |  |
| `cmd.clear_terminal` | Clear Terminal | Terminalı təmizlə |  |
| `cmd.close_editor` | Close Editor | Redaktoru bağla |  |
| `cmd.command_palette` | Command Palette... | Əmrlər paleti... |  |
| `cmd.compile` | Compile | Kompilyasiya et |  |
| `cmd.copy` | Copy | Kopyala |  |
| `cmd.cut` | Cut | Kəs |  |
| `cmd.delete_line` | Delete Line | Sətri sil |  |
| `cmd.exit` | Exit | Çıxış |  |
| `cmd.explorer` | Explorer | Bələdçi |  |
| `cmd.find` | Find | Tap |  |
| `cmd.go_to_line` | Go to Line... | Sətrə keç... |  |
| `cmd.install_extension` | Install VS Code Extension | VS Code genişlənməsini quraşdır |  |
| `cmd.language_guide` | Language Guide | Dil bələdçisi |  |
| `cmd.maximize` | Maximize Window | Pəncərəni böyüt |  |
| `cmd.move_line_down` | Move Line Down | Sətri aşağı köçür |  |
| `cmd.move_line_up` | Move Line Up | Sətri yuxarı köçür |  |
| `cmd.new_file` | New File | Yeni fayl |  |
| `cmd.new_terminal` | New Terminal | Yeni terminal |  |
| `cmd.open_folder` | Open Folder... | Qovluğu aç... |  |
| `cmd.paste` | Paste | Yapışdır |  |
| `cmd.quick_open` | Go to File... | Fayla keç... |  |
| `cmd.redo` | Redo | Təkrarla |  |
| `cmd.replace` | Replace | Əvəz et |  |
| `cmd.reset_zoom` | Reset Zoom | Miqyası sıfırla |  |
| `cmd.run` | Run Program | Proqramı işə sal |  |
| `cmd.run_view` | Run and Build | İşə sal və qur |  |
| `cmd.samples` | Sample Code | Nümunə kod |  |
| `cmd.save` | Save | Saxla |  |
| `cmd.save_all` | Save All | Hamısını saxla |  |
| `cmd.search` | Search | Axtarış |  |
| `cmd.select_all` | Select All | Hamısını seç |  |
| `cmd.settings` | Open Settings File | Parametrlər faylını aç |  |
| `cmd.toggle_comment` | Toggle Line Comment | Sətir şərhini aç/bağla |  |
| `cmd.toggle_minimap` | Toggle Minimap | Mini xəritəni aç/bağla |  |
| `cmd.toggle_panel` | Toggle Panel | Paneli aç/bağla |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Əsas yan paneli aç/bağla |  |
| `cmd.tokens` | Show Tokens | Tokenləri göstər |  |
| `cmd.undo` | Undo | Geri al |  |
| `cmd.zoom_in` | Zoom In | Böyüt |  |
| `cmd.zoom_out` | Zoom Out | Kiçilt |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Bələdçidən fayl açın və ya yeni fayl üçün Ctrl+N basın. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Bələdçidə qovluqları yığ |  |
| `explorer.refresh` | Refresh Explorer | Bələdçini yenilə |  |
| `ext.description` | Qoqnoos language support: syntax highlighting, snippets, brackets and file icons. | Qoqnoos dil dəstəyi: sintaksis vurğulama, kod parçaları, mötərizələr və fayl ikonları. |  |
| `find.none` | No results | Nəticə yoxdur |  |
| `find.of` | {i} of {n} | {i} / {n} |  |
| `find.placeholder` | Find | Tap |  |
| `find.replace_placeholder` | Replace | Əvəz et |  |
| `folder.placeholder` | Type a folder path and press Enter. | Qovluq yolunu yazın və Enter basın. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | 1 ilə {n} arasında sətir nömrəsi yazın. |  |
| `lang.placeholder` | Select Display Language | Ekran dilini seçin |  |
| `menu.edit` | Edit | Redaktə |  |
| `menu.file` | File | Fayl |  |
| `menu.go` | Go | Keç |  |
| `menu.help` | Help | Kömək |  |
| `menu.run` | Run | İşə sal |  |
| `menu.selection` | Selection | Seçim |  |
| `menu.terminal` | Terminal | Terminal |  |
| `menu.view` | View | Görünüş |  |
| `msg.about` | Qoqnoos is a programming language. This IDE is written entirely in Qoqnoos. | Qoqnoos proqramlaşdırma dilidir. Bu IDE tamamilə Qoqnoos ilə yazılıb. |  |
| `msg.build_ok` | Executable created: {f} | İcra faylı yaradıldı: {f} |  |
| `msg.building` | Building native executable {f}... | Yerli icra faylı {f} qurulur... |  |
| `msg.compile_ok` | Compilation finished successfully. | Kompilyasiya uğurla başa çatdı. |  |
| `msg.compiling` | Compiling {f}... | {f} kompilyasiya olunur... |  |
| `msg.created` | Created {f} | Yaradıldı: {f} |  |
| `msg.debug` | Debug ({m}): | Sazlama ({m}): |  |
| `msg.done` | Done. | Hazırdır. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | VS Code genişlənməsini quraşdırmaq alınmadı. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | VS Code genişlənməsi {p} qovluğuna quraşdırıldı. İstifadə üçün VS Code-u yenidən yükləyin. |  |
| `msg.folder_missing` | Folder not found: {f} | Qovluq tapılmadı: {f} |  |
| `msg.language` | Display language: {l} | Ekran dili: {l} |  |
| `msg.open_qq` | Open a .qq file first. | Əvvəlcə .qq faylı açın. |  |
| `msg.ready` | Qoqnoos IDE is ready. | Qoqnoos IDE hazırdır. |  |
| `msg.run_ok` | Program finished successfully. | Proqram uğurla başa çatdı. |  |
| `msg.running` | Running {f}: | {f} işə salınır: |  |
| `msg.save_failed` | Could not save {f} | {f} saxlanıla bilmədi |  |
| `msg.saved` | Saved {f} | Saxlanıldı: {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Əmrlər layihə qovluğunda işləyir (10 saniyə limiti). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Proqramlar 10 saniyədən sonra avtomatik dayanır. |  |
| `palette.placeholder` | Type the name of a command to run. | İşə salınacaq əmrin adını yazın. |  |
| `panel.close` | Close Panel | Paneli bağla |  |
| `panel.messages` | MESSAGES | MESAJLAR |  |
| `panel.output` | OUTPUT | ÇIXIŞ |  |
| `panel.problems` | PROBLEMS | PROBLEMLƏR |  |
| `panel.terminal` | TERMINAL | TERMİNAL |  |
| `problems.none` | No problems have been detected in the workspace. | İş sahəsində problem aşkarlanmadı. |  |
| `quickopen.placeholder` | Search files by name | Faylları ada görə axtar |  |
| `search.none` | No results found. | Nəticə tapılmadı. |  |
| `search.placeholder` | Search | Axtarış |  |
| `search.results` | Results: {n} (files: {f}) | Nəticələr: {n} (fayllar: {f}) |  |
| `status.errors` | Errors in program | Proqramda xətalar var |  |
| `status.ln_col` | Ln {l}, Col {c} | Sətir {l}, Sütun {c} |  |
| `status.ready` | Ready | Hazır |  |
| `status.spaces` | Spaces: 4 | Boşluq: 4 |  |
| `view.explorer` | EXPLORER | BƏLƏDÇİ |  |
| `view.nothing_built` | Nothing has been built yet. | Hələ heç nə qurulmayıb. |  |
| `view.outputs` | BUILD OUTPUTS | QURMA NƏTİCƏLƏRİ |  |
| `view.run` | RUN AND BUILD | İŞƏ SAL VƏ QUR |  |
| `view.search` | SEARCH | AXTARIŞ |  |
