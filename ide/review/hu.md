# GhOGhNOOS translation review — Magyar (hu)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | belső hiba: nem definiált címke |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | A(z) «{2}» {1}. argumentumának {3} típusúnak kell lennie, de {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | A(z) «{1}» függvény: várt argumentumszám: {2}, megadott: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | {1} érték nem tárolható {2} változóban |  |
| `check.bad_target` | Invalid assignment target | Érvénytelen értékadási cél |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Az operandusok típusa eltér: {1} és {2} (nincs automatikus átalakítás; használja az int() vagy a float() függvényt) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | A break/continue csak cikluson belül engedélyezett |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | A(z) «{1}» beépített függvény: várt argumentumszám: {2}, megadott: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | A(z) «{1}» típusparaméter nem következtethető ki az argumentumokból |  |
| `check.comparison` | comparison | összehasonlítás |  |
| `check.cond_bool` | The condition must be Bool, not {1} | A feltételnek Bool típusúnak kell lennie, nem {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | A deklarált {1} típus nem egyezik az érték {2} típusával |  |
| `check.dup_arg` | Argument «{1}» is repeated | A(z) «{1}» argumentum ismétlődik |  |
| `check.dup_field` | Field «{1}» is repeated | A(z) «{1}» mező ismétlődik |  |
| `check.dup_fn` | Function «{1}» is defined more than once | A(z) «{1}» függvény többször van definiálva |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | A(z) «{1}» globális változó többször van definiálva |  |
| `check.dup_param` | Parameter «{1}» is repeated | A(z) «{1}» paraméter ismétlődik |  |
| `check.dup_type` | Type «{1}» is defined more than once | A(z) «{1}» típus többször van definiálva |  |
| `check.dup_variant` | Variant «{1}» is repeated | A(z) «{1}» változat ismétlődik |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | Az üres listának nincs típusa; adja meg, pl. let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Az üres Map-nek nincs típusa; adja meg, pl. {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | A float egy Int/Float/Str argumentumot vár |  |
| `check.for_range` | The bounds of a for range must be Int | A for tartomány határainak Int típusúnak kell lenniük |  |
| `check.for_type` | A for loop cannot iterate over type {1} | A for ciklus nem tudja bejárni a(z) {1} típust |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | A(z) «{1}» változó nem módosítható; deklarálja var kulcsszóval |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | A(z) «{1}» {2} típusú implementációjából hiányzik a(z) «{3}» metódus |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | A(z) «{2}» implementáció «{1}» metódusa nem egyezik a trait aláírásával |  |
| `check.index_type` | The index must be Int, not {1} | Az indexnek Int típusúnak kell lennie, nem {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | Az int egy Int/Float/Bool/Str argumentumot vár |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | A(z) «{1}» paraméter típusa ismeretlen; adja meg, pl. (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | A len pontosan egy Str argumentumot vár |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | A ciklusfeltételnek Bool típusúnak kell lennie, nem {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | A Map kulcsa Int, Str vagy Bool lehet, nem {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | A Map kulcsának {1} típusúnak kell lennie, nem {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | A match nem teljes; nem kezelt változatok: {1} |  |
| `check.match_type` | match is not possible on type {1} | A match nem használható a(z) {1} típuson |  |
| `check.match_wild` | match on {1} needs a _ arm | A(z) {1} típusú match-hez _ ág szükséges |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | A(z) «{1}» függvénynek minden ágon {2} értéket kell visszaadnia |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | A lista elemeinek azonos típusúnak kell lenniük: {1} és {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | A(z) «{1}» csak módosítható változón (var) használható |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | A(z) «{1}» struct nem tartalmaz «{2}» nevű mezőt |  |
| `check.no_fields` | Type {1} has no fields | A(z) {1} típusnak nincsenek mezői |  |
| `check.no_method` | Type {1} has no method named «{2}» | A(z) {1} típusnak nincs «{2}» nevű metódusa |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | A(z) «{1}» enum nem tartalmaz «{2}» nevű változatot |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | A None típusa ismeretlen; adja meg, pl. {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | A(z) «{1}» nem függvény, nem hívható meg |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | A(z) {1} típus nem implementálja a(z) «{2}» traitet |  |
| `check.not_indexable` | Type {1} cannot be indexed | A(z) {1} típus nem indexelhető |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | A(z) {1} operátor nincs definiálva a(z) {2} típusra |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | A(z) «{1}» minta nem illik a(z) {2} típushoz |  |
| `check.print_unit` | A Unit value cannot be printed | Unit érték nem írható ki |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | A(z) «{1}» változó már definiálva van ebben a hatókörben |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | A(z) «{1}» név egy beépített függvény számára foglalt |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | A Result teljes típusa ismeretlen; adja meg, pl. {1} |  |
| `check.return_outside` | return is not allowed outside a function | A return függvényen kívül nem engedélyezett |  |
| `check.return_type` | The function must return {1} but returns {2} | A függvénynek {1} értéket kell visszaadnia, de {2} értéket ad vissza |  |
| `check.str_arg` | str takes exactly one non-Unit argument | A str pontosan egy (nem Unit) argumentumot vár |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | A ? csak Option vagy Result típust visszaadó függvényben használható |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | A ? hibatípusa ({1}) nem egyezik a függvény hibatípusával ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | A ? nem használható a(z) {1} típuson |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | A(z) «{1}» típus: várt típusparaméterek száma: {2}, megadott: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | Az operátor nem használható a(z) {1} típussal |  |
| `check.undefined_fn` | Function «{1}» is not defined | A(z) «{1}» függvény nincs definiálva |  |
| `check.undefined_var` | Variable «{1}» is not defined | A(z) «{1}» változó nincs definiálva |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Unit érték nem tárolható változóban |  |
| `check.unknown_trait` | Trait «{1}» is not defined | A(z) «{1}» trait nincs definiálva |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | A(z) «{1}» változat: várt értékek száma: {2}, megadott: {3} |  |
| `err.prefix` | error [line {1}]: {2} | hiba [{1}. sor]: {2} |  |
| `font.invalid` | Invalid font file | Érvénytelen betűtípusfájl |  |
| `font.missing_table` | The font has no {1} table | A betűtípusnak nincs {1} táblája |  |
| `font.no_cmap` | The font has no usable cmap | A betűtípusnak nincs használható cmap táblája |  |
| `font.read_failed` | Could not read font «{1}»: {2} | A(z) «{1}» betűtípus nem olvasható: {2} |  |
| `gen.bool_binary` | Bool binary operator | kétoperandusú Bool operátor |  |
| `gen.break_outside` | break outside a loop | break cikluson kívül |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | a(z) «{1}» beépített függvény (egyelőre csak az értelmezőben) |  |
| `gen.continue_outside` | continue outside a loop | continue cikluson kívül |  |
| `gen.float_fn` | the float function | a float függvény |  |
| `gen.float_type` | the Float type | a Float típus |  |
| `gen.fn_missing` | function not found | a függvény nem található |  |
| `gen.globals` | global variables (interpreter only for now) | globális változók (egyelőre csak az értelmezőben) |  |
| `gen.int_binary` | Int binary operator | kétoperandusú Int operátor |  |
| `gen.int_conv` | int() on Float and Str | int() Float és Str értéken |  |
| `gen.internal` | Internal code generator error: {1} | A kódgenerátor belső hibája: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len nem Str értéken |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, listák és Map (egyelőre csak az értelmezőben) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, névtelen függvények és \|> (egyelőre csak az értelmezőben) |  |
| `gen.print_type` | printing this type | ennek a típusnak a kiírása |  |
| `gen.rt_div0` | runtime error: division by zero | futási hiba: nullával való osztás |  |
| `gen.rt_oom` | runtime error: out of heap memory | futási hiba: elfogyott a heap memória |  |
| `gen.rt_overflow` | runtime error: integer overflow | futási hiba: egész szám túlcsordulás |  |
| `gen.str_order` | ordering comparison of strings | karakterláncok sorrendi összehasonlítása |  |
| `gen.str_type` | str() on this type | str() ezen a típuson |  |
| `gen.unary` | unary operator | egyoperandusú operátor |  |
| `gen.unit_op` | operator on Unit | operátor Unit értéken |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: a natív háttérrendszer még nem támogatja ezt: {2} (használja a run parancsot) |  |
| `gen.unsupported_word` | unsupported | nem támogatott |  |
| `gen.var_missing` | variable not found | a változó nem található |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Ismeretlen escape-sorozat: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Érvénytelen lebegőpontos szám |  |
| `lex.bad_hex` | Invalid hexadecimal number | Érvénytelen hexadecimális szám |  |
| `lex.bang` | '!' alone is not allowed; use not or != | Az önálló '!' nem engedélyezett; használja a not vagy a != operátort |  |
| `lex.dot` | A single '.' is not part of the language yet | Az önálló '.' még nem része a nyelvnek |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Váratlan záró zárójel |  |
| `lex.indent` | Indentation does not match any outer level | A behúzás egyik külső szinttel sem egyezik |  |
| `lex.int_too_big` | Integer literal is too large | Az egész szám literál túl nagy |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | A perzsa/arab számjegyek nem engedélyezettek a kódban; használja a 0-9 számjegyeket (karakterláncban megengedett) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | A(z) «{1}» nem kulcsszó; a GhOGhNOOS-kód angolul íródik: használja ezt: «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | A tabulátor nem engedélyezett; használjon szóközöket |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Lezáratlan zárójel |  |
| `lex.unknown_char` | Unknown character: '{1}' | Ismeretlen karakter: '{1}' |  |
| `lex.unterminated` | Unterminated string | Lezáratlan karakterlánc |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | A(z) «{1}» beépített függvény nincs megvalósítva |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | A(z) «{1}» futtatása sikertelen: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | A program {1} ms után leállt (elérte az időkorlátot) |  |
| `main.built` | Built: {1} ({2} bytes) | Elkészült: {1} ({2} bájt) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | A(z) «{1}» modul nem található (fájl: {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | A(z) «{1}» modul csak deklarációkat tartalmazhat (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | hiba: nincs megadva fájlútvonal |  |
| `main.ok` | OK: no errors found | OK: nem található hiba |  |
| `main.options` | Options: | Beállítások: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Az engedélyek olvasása sikertelen: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | A futtatási engedély beállítása sikertelen: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | A(z) «{1}» fájl nem olvasható: {2} |  |
| `main.thread` | Could not create a thread | Nem sikerült szálat létrehozni |  |
| `main.u_ast` | show the syntax tree | a szintaxisfa megjelenítése |  |
| `main.u_build` | build a native executable (Linux x86-64) | natív futtatható fájl készítése (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | a beépített függvények listázása |  |
| `main.u_check` | check syntax and types only | csak a szintaxis és a típusok ellenőrzése |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | hibák kiírása error:LINE: üzenet alakban (eszközök és az IDE számára) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | az üzenetek nyelve: a 30 nyelvkód egyike (alapértelmezés: QQ_LANG vagy fa) |  |
| `main.u_run` | type-check and run with the interpreter | típusellenőrzés és futtatás az értelmezővel |  |
| `main.u_tokens` | show the tokens | a tokenek megjelenítése |  |
| `main.u_version` | show the version | a verzió megjelenítése |  |
| `main.unknown_cmd` | Unknown command: {1} | Ismeretlen parancs: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | A(z) «{1}» nyelv nem támogatott; nyelvek: {2} |  |
| `main.usage` | Usage: | Használat: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | A(z) «{1}» írása sikertelen: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | hiba [{1}. sor]: érvénytelen kifejezés: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' a paraméternév után |  |
| `parse.end_of_line` | end of line | sor vége |  |
| `parse.enum_name` | an enum name | egy enum-név |  |
| `parse.expected` | Expected {1} but found {2} | A várt elem {1}, de ez található: {2} |  |
| `parse.field_name` | a field name | egy mezőnév |  |
| `parse.fn_name` | a function name | egy függvénynév |  |
| `parse.global_name` | a global variable name | egy globális változónév |  |
| `parse.indent` | an indented block | egy behúzott blokk |  |
| `parse.loop_var` | a loop variable name | egy ciklusváltozó-név |  |
| `parse.member_name` | a method or field name | egy metódus- vagy mezőnév |  |
| `parse.module_name` | a module name | egy modulnév |  |
| `parse.newline_after_colon` | a new line after ':' | új sor a ':' után |  |
| `parse.param_name` | a parameter name | egy paraméternév |  |
| `parse.pattern` | a pattern | egy minta |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | A \|> jobb oldalának függvényhívásnak kell lennie |  |
| `parse.struct_name` | a struct name | egy struct-név |  |
| `parse.trait_name` | a trait name | egy trait-név |  |
| `parse.type_name` | a type name | egy típusnév |  |
| `parse.type_param_name` | a type parameter name | egy típusparaméter-név |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | A(z) «{1}» típus nem létezik (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | egy változónév |  |
| `parse.variant_name` | a variant name | egy változatnév |  |
| `plat.closed` | The display connection was closed | A kijelzővel való kapcsolat bezárult |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Nem sikerült csatlakozni a(z) {1} kijelzőhöz: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Még nincs megnyitva ablak vagy vászon (először hívja meg a win_open vagy a canvas_open függvényt) |  |
| `plat.no_display` | The DISPLAY variable is not set | A DISPLAY változó nincs beállítva |  |
| `plat.no_window` | The window is not open | Az ablak nincs megnyitva |  |
| `plat.refused` | The display refused the connection: {1} | A kijelző elutasította a kapcsolatot: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Nem sikerült küldeni a kijelzőnek: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | figyelmeztetés: nem sikerült ablakot nyitni ({1}); a futás képernyőn kívüli vászonnal folytatódik |  |
| `plat.x11_error` | X11 error code {1} | X11 hibakód: {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Csonka PNG-blokk |  |
| `png.bad_color` | Unknown PNG color type | Ismeretlen PNG-színtípus |  |
| `png.bad_data` | Invalid PNG data | Érvénytelen PNG-adat |  |
| `png.bad_filter` | Invalid PNG filter | Érvénytelen PNG-szűrő |  |
| `png.not_png` | Not a PNG file | Nem PNG-fájl |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Csak a 8 bites, nem váltottsoros PNG támogatott |  |
| `png.short` | Image data is too short | A képadat túl rövid |  |
| `rt.bad_conv` | invalid conversion | érvénytelen átalakítás |  |
| `rt.bad_op` | invalid operator (internal error) | érvénytelen operátor (belső hiba) |  |
| `rt.bad_types` | incompatible types (internal error) | nem kompatibilis típusok (belső hiba) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | érvénytelen egyoperandusú operátor (belső hiba) |  |
| `rt.div0` | division by zero | nullával való osztás |  |
| `rt.expect_bool` | internal error: expected Bool | belső hiba: Bool volt várható |  |
| `rt.expect_int` | internal error: expected Int | belső hiba: Int volt várható |  |
| `rt.index` | Index {1} is out of range (length {2}) | A(z) {1} index kívül esik a tartományon (hossz: {2}) |  |
| `rt.len_str` | len only works on Str | a len csak Str értéken működik |  |
| `rt.no_key` | Key {1} is not in the Map | A(z) {1} kulcs nincs a Map-ben |  |
| `rt.overflow` | integer overflow | egész szám túlcsordulás |  |
| `rt.pop_empty` | pop is not possible on an empty list | Üres listán a pop nem lehetséges |  |
| `rt.prefix` | runtime error [line {1}]: {2} | futási hiba [{1}. sor]: {2} |  |
| `rt.rem0` | remainder of division by zero | nullával való osztás maradéka |  |
| `rt.stack` | Recursion is too deep (stack overflow) | A rekurzió túl mély (veremtúlcsordulás) |  |
| `rt.str_to_float` | The string cannot be converted to Float | A karakterlánc nem alakítható Float típusúvá |  |
| `rt.str_to_int` | The string cannot be converted to Int | A karakterlánc nem alakítható Int típusúvá |  |
| `rt.undefined_fn` | undefined function | nem definiált függvény |  |
| `rt.undefined_var` | undefined variable | nem definiált változó |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap Err értéken: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | None értéken az unwrap nem lehetséges |  |
| `zlib.bad_block` | Invalid block type | Érvénytelen blokktípus |  |
| `zlib.bad_distance` | Invalid distance | Érvénytelen távolság |  |
| `zlib.bad_huffman` | Invalid Huffman code | Érvénytelen Huffman-kód |  |
| `zlib.bad_length` | Invalid length | Érvénytelen hossz |  |
| `zlib.distance_far` | Distance points before the start of the data | A távolság az adat eleje elé mutat |  |
| `zlib.repeat` | Repeat code without a previous length | Ismétlőkód előző hossz nélkül |  |
| `zlib.stored_short` | Truncated stored block | Csonka tárolt blokk |  |
| `zlib.truncated` | Compressed data is truncated | A tömörített adat csonka |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | GhOGhNOOS fordító |  |
| `cmd.about` | About | Névjegy |  |
| `cmd.ast` | Show Syntax Tree | Szintaxisfa megjelenítése |  |
| `cmd.build` | Build Native Executable | Natív futtatható fájl összeállítása |  |
| `cmd.change_language` | Change Display Language | Megjelenítési nyelv módosítása |  |
| `cmd.clear_terminal` | Clear Terminal | Terminál törlése |  |
| `cmd.close_editor` | Close Editor | Szerkesztő bezárása |  |
| `cmd.command_palette` | Command Palette... | Parancskatalógus... |  |
| `cmd.compile` | Compile | Fordítás |  |
| `cmd.copy` | Copy | Másolás |  |
| `cmd.cut` | Cut | Kivágás |  |
| `cmd.delete_line` | Delete Line | Sor törlése |  |
| `cmd.exit` | Exit | Kilépés |  |
| `cmd.explorer` | Explorer | Fájlkezelő |  |
| `cmd.find` | Find | Keresés |  |
| `cmd.go_to_line` | Go to Line... | Ugrás sorra... |  |
| `cmd.install_extension` | Install VS Code Extension | VS Code-bővítmény telepítése |  |
| `cmd.language_guide` | Language Guide | Nyelvi útmutató |  |
| `cmd.maximize` | Maximize Window | Ablak teljes méretre |  |
| `cmd.move_line_down` | Move Line Down | Sor mozgatása lefelé |  |
| `cmd.move_line_up` | Move Line Up | Sor mozgatása felfelé |  |
| `cmd.new_file` | New File | Új fájl |  |
| `cmd.new_terminal` | New Terminal | Új terminál |  |
| `cmd.open_folder` | Open Folder... | Mappa megnyitása... |  |
| `cmd.paste` | Paste | Beillesztés |  |
| `cmd.quick_open` | Go to File... | Ugrás fájlra... |  |
| `cmd.redo` | Redo | Mégis |  |
| `cmd.replace` | Replace | Csere |  |
| `cmd.reset_zoom` | Reset Zoom | Nagyítás visszaállítása |  |
| `cmd.run` | Run Program | Program futtatása |  |
| `cmd.run_view` | Run and Build | Futtatás és összeállítás |  |
| `cmd.samples` | Sample Code | Mintakód |  |
| `cmd.save` | Save | Mentés |  |
| `cmd.save_all` | Save All | Összes mentése |  |
| `cmd.search` | Search | Keresés |  |
| `cmd.select_all` | Select All | Az összes kijelölése |  |
| `cmd.settings` | Open Settings File | Beállításfájl megnyitása |  |
| `cmd.toggle_comment` | Toggle Line Comment | Sormegjegyzés be/ki |  |
| `cmd.toggle_minimap` | Toggle Minimap | Kódtérkép be/ki |  |
| `cmd.toggle_panel` | Toggle Panel | Panel be/ki |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Elsődleges oldalsáv be/ki |  |
| `cmd.tokens` | Show Tokens | Tokenek megjelenítése |  |
| `cmd.undo` | Undo | Visszavonás |  |
| `cmd.zoom_in` | Zoom In | Nagyítás |  |
| `cmd.zoom_out` | Zoom Out | Kicsinyítés |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Nyisson meg egy fájlt a fájlkezelőből, vagy nyomja meg a Ctrl+N billentyűt. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Mappák összecsukása a fájlkezelőben |  |
| `explorer.refresh` | Refresh Explorer | Fájlkezelő frissítése |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | GhOGhNOOS nyelvi támogatás: szintaxiskiemelés, kódrészletek, zárójelek és fájlikonok. |  |
| `find.none` | No results | Nincs találat |  |
| `find.of` | {i} of {n} | {i}/{n} |  |
| `find.placeholder` | Find | Keresés |  |
| `find.replace_placeholder` | Replace | Csere |  |
| `folder.placeholder` | Type a folder path and press Enter. | Írja be egy mappa elérési útját, majd nyomja meg az Entert. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Írjon be egy sorszámot 1 és {n} között. |  |
| `lang.placeholder` | Select Display Language | Megjelenítési nyelv kiválasztása |  |
| `menu.edit` | Edit | Szerkesztés |  |
| `menu.file` | File | Fájl |  |
| `menu.go` | Go | Ugrás |  |
| `menu.help` | Help | Súgó |  |
| `menu.run` | Run | Futtatás |  |
| `menu.selection` | Selection | Kijelölés |  |
| `menu.terminal` | Terminal | Terminál |  |
| `menu.view` | View | Nézet |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | A GhOGhNOOS egy programozási nyelv. Ez az IDE teljes egészében GhOGhNOOS nyelven készült. |  |
| `msg.build_ok` | Executable created: {f} | Futtatható fájl létrehozva: {f} |  |
| `msg.building` | Building native executable {f}... | A(z) {f} natív futtatható fájl összeállítása... |  |
| `msg.compile_ok` | Compilation finished successfully. | A fordítás sikeresen befejeződött. |  |
| `msg.compiling` | Compiling {f}... | {f} fordítása... |  |
| `msg.created` | Created {f} | Létrehozva: {f} |  |
| `msg.debug` | Debug ({m}): | Hibakeresés ({m}): |  |
| `msg.done` | Done. | Kész. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | A VS Code-bővítmény telepítése sikertelen. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | A VS Code-bővítmény telepítve: {p}. Töltse újra a VS Code-ot a használathoz. |  |
| `msg.folder_missing` | Folder not found: {f} | A mappa nem található: {f} |  |
| `msg.language` | Display language: {l} | Megjelenítési nyelv: {l} |  |
| `msg.open_qq` | Open a .gh file first. | Először nyisson meg egy .gh fájlt. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | A GhOGhNOOS IDE készen áll. |  |
| `msg.run_ok` | Program finished successfully. | A program sikeresen befejeződött. |  |
| `msg.running` | Running {f}: | {f} futtatása: |  |
| `msg.save_failed` | Could not save {f} | Nem sikerült menteni: {f} |  |
| `msg.saved` | Saved {f} | Mentve: {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | A parancsok a projektmappában futnak (10 másodperces korlát). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | A programok 10 másodperc után automatikusan leállnak. |  |
| `palette.placeholder` | Type the name of a command to run. | Írja be a futtatandó parancs nevét. |  |
| `panel.close` | Close Panel | Panel bezárása |  |
| `panel.messages` | MESSAGES | ÜZENETEK |  |
| `panel.output` | OUTPUT | KIMENET |  |
| `panel.problems` | PROBLEMS | PROBLÉMÁK |  |
| `panel.terminal` | TERMINAL | TERMINÁL |  |
| `problems.none` | No problems have been detected in the workspace. | A munkaterületen nem található probléma. |  |
| `quickopen.placeholder` | Search files by name | Fájlok keresése név szerint |  |
| `search.none` | No results found. | Nincs találat. |  |
| `search.placeholder` | Search | Keresés |  |
| `search.results` | Results: {n} (files: {f}) | Találatok: {n} (fájlok: {f}) |  |
| `status.errors` | Errors in program | Hibák a programban |  |
| `status.ln_col` | Ln {l}, Col {c} | {l}. sor, {c}. oszlop |  |
| `status.ready` | Ready | Kész |  |
| `status.spaces` | Spaces: 4 | Szóközök: 4 |  |
| `view.explorer` | EXPLORER | FÁJLKEZELŐ |  |
| `view.nothing_built` | Nothing has been built yet. | Még semmi sem készült el. |  |
| `view.outputs` | BUILD OUTPUTS | ÖSSZEÁLLÍTÁSI KIMENETEK |  |
| `view.run` | RUN AND BUILD | FUTTATÁS ÉS ÖSSZEÁLLÍTÁS |  |
| `view.search` | SEARCH | KERESÉS |  |
