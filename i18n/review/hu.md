# Qoqnoos translation review — Magyar (hu)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (150)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | belső hiba: nem definiált címke |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | A(z) «{2}» {1}. argumentumának {3} típusúnak kell lennie, de {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | A(z) «{1}» függvény: várt argumentumszám: {2}, megadott: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | {1} érték nem tárolható {2} változóban |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Az operandusok típusa eltér: {1} és {2} (nincs automatikus átalakítás; használja az int() vagy a float() függvényt) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | A break/continue csak cikluson belül engedélyezett |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | A(z) «{1}» beépített függvény: várt argumentumszám: {2}, megadott: {3} |  |
| `check.comparison` | comparison | összehasonlítás |  |
| `check.cond_bool` | The condition must be Bool, not {1} | A feltételnek Bool típusúnak kell lennie, nem {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | A deklarált {1} típus nem egyezik az érték {2} típusával |  |
| `check.dup_fn` | Function «{1}» is defined more than once | A(z) «{1}» függvény többször van definiálva |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | A(z) «{1}» globális változó többször van definiálva |  |
| `check.dup_param` | Parameter «{1}» is repeated | A(z) «{1}» paraméter ismétlődik |  |
| `check.float_arg` | float takes one Int/Float/Str argument | A float egy Int/Float/Str argumentumot vár |  |
| `check.for_range` | The bounds of a for range must be Int | A for tartomány határainak Int típusúnak kell lenniük |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | A(z) «{1}» változó nem módosítható; deklarálja var kulcsszóval |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | Az int egy Int/Float/Bool/Str argumentumot vár |  |
| `check.len_arg` | len takes exactly one Str argument | A len pontosan egy Str argumentumot vár |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | A ciklusfeltételnek Bool típusúnak kell lennie, nem {1} |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | A(z) «{1}» függvénynek minden ágon {2} értéket kell visszaadnia |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | A(z) {1} operátor nincs definiálva a(z) {2} típusra |  |
| `check.print_unit` | A Unit value cannot be printed | Unit érték nem írható ki |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | A(z) «{1}» változó már definiálva van ebben a hatókörben |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | A(z) «{1}» név egy beépített függvény számára foglalt |  |
| `check.return_outside` | return is not allowed outside a function | A return függvényen kívül nem engedélyezett |  |
| `check.return_type` | The function must return {1} but returns {2} | A függvénynek {1} értéket kell visszaadnia, de {2} értéket ad vissza |  |
| `check.str_arg` | str takes exactly one non-Unit argument | A str pontosan egy (nem Unit) argumentumot vár |  |
| `check.unary_type` | The operator cannot be used on type {1} | Az operátor nem használható a(z) {1} típussal |  |
| `check.undefined_fn` | Function «{1}» is not defined | A(z) «{1}» függvény nincs definiálva |  |
| `check.undefined_var` | Variable «{1}» is not defined | A(z) «{1}» változó nincs definiálva |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Unit érték nem tárolható változóban |  |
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
| `lex.persian_kw` | «{1}» is not a keyword; Qoqnoos code is written in English: use «{2}» | A(z) «{1}» nem kulcsszó; a Qoqnoos-kód angolul íródik: használja ezt: «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | A tabulátor nem engedélyezett; használjon szóközöket |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Lezáratlan zárójel |  |
| `lex.unknown_char` | Unknown character: '{1}' | Ismeretlen karakter: '{1}' |  |
| `lex.unterminated` | Unterminated string | Lezáratlan karakterlánc |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | A(z) «{1}» beépített függvény nincs megvalósítva |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | A(z) «{1}» futtatása sikertelen: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | A program {1} ms után leállt (elérte az időkorlátot) |  |
| `main.built` | Built: {1} ({2} bytes) | Elkészült: {1} ({2} bájt) |  |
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
| `parse.expected` | Expected {1} but found {2} | A várt elem {1}, de ez található: {2} |  |
| `parse.fn_name` | a function name | egy függvénynév |  |
| `parse.global_name` | a global variable name | egy globális változónév |  |
| `parse.indent` | an indented block | egy behúzott blokk |  |
| `parse.loop_var` | a loop variable name | egy ciklusváltozó-név |  |
| `parse.newline_after_colon` | a new line after ':' | új sor a ':' után |  |
| `parse.param_name` | a parameter name | egy paraméternév |  |
| `parse.type_name` | a type name | egy típusnév |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | A(z) «{1}» típus nem létezik (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | egy változónév |  |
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
| `rt.len_str` | len only works on Str | a len csak Str értéken működik |  |
| `rt.overflow` | integer overflow | egész szám túlcsordulás |  |
| `rt.prefix` | runtime error [line {1}]: {2} | futási hiba [{1}. sor]: {2} |  |
| `rt.rem0` | remainder of division by zero | nullával való osztás maradéka |  |
| `rt.stack` | Recursion is too deep (stack overflow) | A rekurzió túl mély (veremtúlcsordulás) |  |
| `rt.str_to_float` | The string cannot be converted to Float | A karakterlánc nem alakítható Float típusúvá |  |
| `rt.str_to_int` | The string cannot be converted to Int | A karakterlánc nem alakítható Int típusúvá |  |
| `rt.undefined_fn` | undefined function | nem definiált függvény |  |
| `rt.undefined_var` | undefined variable | nem definiált változó |  |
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
| `app.title` | Qoqnoos Compiler | Qoqnoos fordító |  |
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
| `ext.description` | Qoqnoos language support: syntax highlighting, snippets, brackets and file icons. | Qoqnoos nyelvi támogatás: szintaxiskiemelés, kódrészletek, zárójelek és fájlikonok. |  |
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
| `msg.about` | Qoqnoos is a programming language. This IDE is written entirely in Qoqnoos. | A Qoqnoos egy programozási nyelv. Ez az IDE teljes egészében Qoqnoos nyelven készült. |  |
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
| `msg.open_qq` | Open a .qq file first. | Először nyisson meg egy .qq fájlt. |  |
| `msg.ready` | Qoqnoos IDE is ready. | A Qoqnoos IDE készen áll. |  |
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
