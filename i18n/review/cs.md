# Qoqnoos translation review — Čeština (cs)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (150)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | vnitřní chyba: nedefinované návěští |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | Argument {1} funkce «{2}» musí být {3}, ale je {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Funkce «{1}»: očekávaný počet argumentů: {2}, zadáno: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Hodnotu {1} nelze uložit do proměnné {2} |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Typy operandů se liší: {1} a {2} (automatický převod neexistuje; použijte int() nebo float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue jsou povoleny jen uvnitř cyklu |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Vestavěná funkce «{1}»: očekávaný počet argumentů: {2}, zadáno: {3} |  |
| `check.comparison` | comparison | porovnání |  |
| `check.cond_bool` | The condition must be Bool, not {1} | Podmínka musí být Bool, ne {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Deklarovaný typ {1} neodpovídá typu hodnoty {2} |  |
| `check.dup_fn` | Function «{1}» is defined more than once | Funkce «{1}» je definována vícekrát |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | Globální proměnná «{1}» je definována vícekrát |  |
| `check.dup_param` | Parameter «{1}» is repeated | Parametr «{1}» se opakuje |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float přijímá jeden argument Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | Meze rozsahu for musí být Int |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | Proměnná «{1}» je neměnná; deklarujte ji pomocí var |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int přijímá jeden argument Int/Float/Bool/Str |  |
| `check.len_arg` | len takes exactly one Str argument | len přijímá právě jeden argument Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | Podmínka cyklu musí být Bool, ne {1} |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | Funkce «{1}» musí vracet hodnotu {2} ve všech větvích |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | Operátor {1} není pro typ {2} definován |  |
| `check.print_unit` | A Unit value cannot be printed | Hodnotu Unit nelze vypsat |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | Proměnná «{1}» je již v tomto rozsahu definována |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | Název «{1}» je vyhrazen pro vestavěnou funkci |  |
| `check.return_outside` | return is not allowed outside a function | return není povolen mimo funkci |  |
| `check.return_type` | The function must return {1} but returns {2} | Funkce musí vracet {1}, ale vrací {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str přijímá právě jeden argument (ne Unit) |  |
| `check.unary_type` | The operator cannot be used on type {1} | Operátor nelze použít s typem {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | Funkce «{1}» není definována |  |
| `check.undefined_var` | Variable «{1}» is not defined | Proměnná «{1}» není definována |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Hodnotu Unit nelze uložit do proměnné |  |
| `err.prefix` | error [line {1}]: {2} | chyba [řádek {1}]: {2} |  |
| `font.invalid` | Invalid font file | Neplatný soubor písma |  |
| `font.missing_table` | The font has no {1} table | Písmo nemá tabulku {1} |  |
| `font.no_cmap` | The font has no usable cmap | Písmo nemá použitelnou cmap |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Písmo «{1}» nelze načíst: {2} |  |
| `gen.bool_binary` | Bool binary operator | binární operátor Bool |  |
| `gen.break_outside` | break outside a loop | break mimo cyklus |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | vestavěná funkce «{1}» (zatím jen v interpretu) |  |
| `gen.continue_outside` | continue outside a loop | continue mimo cyklus |  |
| `gen.float_fn` | the float function | funkce float |  |
| `gen.float_type` | the Float type | typ Float |  |
| `gen.fn_missing` | function not found | funkce nenalezena |  |
| `gen.globals` | global variables (interpreter only for now) | globální proměnné (zatím jen v interpretu) |  |
| `gen.int_binary` | Int binary operator | binární operátor Int |  |
| `gen.int_conv` | int() on Float and Str | int() na Float a Str |  |
| `gen.internal` | Internal code generator error: {1} | Vnitřní chyba generátoru kódu: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len na hodnotě, která není Str |  |
| `gen.print_type` | printing this type | výpis tohoto typu |  |
| `gen.rt_div0` | runtime error: division by zero | chyba za běhu: dělení nulou |  |
| `gen.rt_oom` | runtime error: out of heap memory | chyba za běhu: došla paměť heap |  |
| `gen.rt_overflow` | runtime error: integer overflow | chyba za běhu: přetečení celého čísla |  |
| `gen.str_order` | ordering comparison of strings | porovnání pořadí řetězců |  |
| `gen.str_type` | str() on this type | str() na tomto typu |  |
| `gen.unary` | unary operator | unární operátor |  |
| `gen.unit_op` | operator on Unit | operátor na Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} zatím nativní backend nepodporuje (použijte příkaz run) |  |
| `gen.unsupported_word` | unsupported | nepodporováno |  |
| `gen.var_missing` | variable not found | proměnná nenalezena |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Neznámá řídicí sekvence: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Neplatné číslo s plovoucí čárkou |  |
| `lex.bad_hex` | Invalid hexadecimal number | Neplatné šestnáctkové číslo |  |
| `lex.bang` | '!' alone is not allowed; use not or != | Samotný '!' není povolen; použijte not nebo != |  |
| `lex.dot` | A single '.' is not part of the language yet | Samostatná '.' zatím není součástí jazyka |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Neočekávaná uzavírací závorka |  |
| `lex.indent` | Indentation does not match any outer level | Odsazení neodpovídá žádné vnější úrovni |  |
| `lex.int_too_big` | Integer literal is too large | Celočíselný literál je příliš velký |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Perské/arabské číslice nejsou v kódu povoleny; použijte 0-9 (v řetězcích jsou povoleny) |  |
| `lex.persian_kw` | «{1}» is not a keyword; Qoqnoos code is written in English: use «{2}» | «{1}» není klíčové slovo; kód Qoqnoos se píše anglicky: použijte «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Tabulátory nejsou povoleny; použijte mezery |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Neuzavřená závorka |  |
| `lex.unknown_char` | Unknown character: '{1}' | Neznámý znak: '{1}' |  |
| `lex.unterminated` | Unterminated string | Neukončený řetězec |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | Vestavěná funkce «{1}» není implementována |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Spuštění «{1}» se nezdařilo: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Program byl zastaven po {1} ms (dosažen časový limit) |  |
| `main.built` | Built: {1} ({2} bytes) | Sestaveno: {1} ({2} bajtů) |  |
| `main.no_file` | error: no file path was given | chyba: nebyla zadána cesta k souboru |  |
| `main.ok` | OK: no errors found | OK: nebyly nalezeny žádné chyby |  |
| `main.options` | Options: | Možnosti: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Čtení oprávnění se nezdařilo: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Nastavení oprávnění ke spuštění se nezdařilo: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Soubor «{1}» nelze přečíst: {2} |  |
| `main.thread` | Could not create a thread | Vlákno nelze vytvořit |  |
| `main.u_ast` | show the syntax tree | zobrazit syntaktický strom |  |
| `main.u_build` | build a native executable (Linux x86-64) | sestavit nativní spustitelný soubor (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | vypsat vestavěné funkce |  |
| `main.u_check` | check syntax and types only | zkontrolovat jen syntaxi a typy |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | vypisovat chyby jako error:LINE: zpráva (pro nástroje a IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | jazyk zpráv: jeden z 30 kódů jazyků (výchozí: QQ_LANG nebo fa) |  |
| `main.u_run` | type-check and run with the interpreter | zkontrolovat typy a spustit v interpretu |  |
| `main.u_tokens` | show the tokens | zobrazit tokeny |  |
| `main.u_version` | show the version | zobrazit verzi |  |
| `main.unknown_cmd` | Unknown command: {1} | Neznámý příkaz: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | Jazyk «{1}» není podporován; jazyky: {2} |  |
| `main.usage` | Usage: | Použití: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | Zápis «{1}» se nezdařil: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | chyba [řádek {1}]: neplatný výraz: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' za názvem parametru |  |
| `parse.end_of_line` | end of line | konec řádku |  |
| `parse.expected` | Expected {1} but found {2} | Očekáváno {1}, ale nalezeno {2} |  |
| `parse.fn_name` | a function name | název funkce |  |
| `parse.global_name` | a global variable name | název globální proměnné |  |
| `parse.indent` | an indented block | odsazený blok |  |
| `parse.loop_var` | a loop variable name | název proměnné cyklu |  |
| `parse.newline_after_colon` | a new line after ':' | nový řádek za ':' |  |
| `parse.param_name` | a parameter name | název parametru |  |
| `parse.type_name` | a type name | název typu |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Typ «{1}» neexistuje (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | název proměnné |  |
| `plat.closed` | The display connection was closed | Připojení k displeji bylo uzavřeno |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Připojení k displeji {1} se nezdařilo: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Zatím není otevřeno žádné okno ani plátno (nejprve zavolejte win_open nebo canvas_open) |  |
| `plat.no_display` | The DISPLAY variable is not set | Proměnná DISPLAY není nastavena |  |
| `plat.no_window` | The window is not open | Okno není otevřeno |  |
| `plat.refused` | The display refused the connection: {1} | Displej odmítl připojení: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Odeslání na displej se nezdařilo: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | upozornění: okno nelze otevřít ({1}); pokračuje se s plátnem mimo obrazovku |  |
| `plat.x11_error` | X11 error code {1} | Kód chyby X11 {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Zkrácený blok PNG |  |
| `png.bad_color` | Unknown PNG color type | Neznámý typ barvy PNG |  |
| `png.bad_data` | Invalid PNG data | Neplatná data PNG |  |
| `png.bad_filter` | Invalid PNG filter | Neplatný filtr PNG |  |
| `png.not_png` | Not a PNG file | Nejde o soubor PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Podporováno je jen 8bitové PNG bez prokládání |  |
| `png.short` | Image data is too short | Data obrázku jsou příliš krátká |  |
| `rt.bad_conv` | invalid conversion | neplatný převod |  |
| `rt.bad_op` | invalid operator (internal error) | neplatný operátor (vnitřní chyba) |  |
| `rt.bad_types` | incompatible types (internal error) | nekompatibilní typy (vnitřní chyba) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | neplatný unární operátor (vnitřní chyba) |  |
| `rt.div0` | division by zero | dělení nulou |  |
| `rt.expect_bool` | internal error: expected Bool | vnitřní chyba: očekáván Bool |  |
| `rt.expect_int` | internal error: expected Int | vnitřní chyba: očekáván Int |  |
| `rt.len_str` | len only works on Str | len funguje jen na Str |  |
| `rt.overflow` | integer overflow | přetečení celého čísla |  |
| `rt.prefix` | runtime error [line {1}]: {2} | chyba za běhu [řádek {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | zbytek po dělení nulou |  |
| `rt.stack` | Recursion is too deep (stack overflow) | Rekurze je příliš hluboká (přetečení zásobníku) |  |
| `rt.str_to_float` | The string cannot be converted to Float | Řetězec nelze převést na Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | Řetězec nelze převést na Int |  |
| `rt.undefined_fn` | undefined function | nedefinovaná funkce |  |
| `rt.undefined_var` | undefined variable | nedefinovaná proměnná |  |
| `zlib.bad_block` | Invalid block type | Neplatný typ bloku |  |
| `zlib.bad_distance` | Invalid distance | Neplatná vzdálenost |  |
| `zlib.bad_huffman` | Invalid Huffman code | Neplatný Huffmanův kód |  |
| `zlib.bad_length` | Invalid length | Neplatná délka |  |
| `zlib.distance_far` | Distance points before the start of the data | Vzdálenost ukazuje před začátek dat |  |
| `zlib.repeat` | Repeat code without a previous length | Kód opakování bez předchozí délky |  |
| `zlib.stored_short` | Truncated stored block | Zkrácený uložený blok |  |
| `zlib.truncated` | Compressed data is truncated | Komprimovaná data jsou zkrácená |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | Qoqnoos Compiler | Kompilátor Qoqnoos |  |
| `cmd.about` | About | O aplikaci |  |
| `cmd.ast` | Show Syntax Tree | Zobrazit syntaktický strom |  |
| `cmd.build` | Build Native Executable | Sestavit nativní spustitelný soubor |  |
| `cmd.change_language` | Change Display Language | Změnit jazyk zobrazení |  |
| `cmd.clear_terminal` | Clear Terminal | Vymazat terminál |  |
| `cmd.close_editor` | Close Editor | Zavřít editor |  |
| `cmd.command_palette` | Command Palette... | Paleta příkazů... |  |
| `cmd.compile` | Compile | Kompilovat |  |
| `cmd.copy` | Copy | Kopírovat |  |
| `cmd.cut` | Cut | Vyjmout |  |
| `cmd.delete_line` | Delete Line | Odstranit řádek |  |
| `cmd.exit` | Exit | Ukončit |  |
| `cmd.explorer` | Explorer | Průzkumník |  |
| `cmd.find` | Find | Najít |  |
| `cmd.go_to_line` | Go to Line... | Přejít na řádek... |  |
| `cmd.install_extension` | Install VS Code Extension | Nainstalovat rozšíření VS Code |  |
| `cmd.language_guide` | Language Guide | Průvodce jazykem |  |
| `cmd.maximize` | Maximize Window | Maximalizovat okno |  |
| `cmd.move_line_down` | Move Line Down | Přesunout řádek dolů |  |
| `cmd.move_line_up` | Move Line Up | Přesunout řádek nahoru |  |
| `cmd.new_file` | New File | Nový soubor |  |
| `cmd.new_terminal` | New Terminal | Nový terminál |  |
| `cmd.open_folder` | Open Folder... | Otevřít složku... |  |
| `cmd.paste` | Paste | Vložit |  |
| `cmd.quick_open` | Go to File... | Přejít na soubor... |  |
| `cmd.redo` | Redo | Znovu |  |
| `cmd.replace` | Replace | Nahradit |  |
| `cmd.reset_zoom` | Reset Zoom | Obnovit přiblížení |  |
| `cmd.run` | Run Program | Spustit program |  |
| `cmd.run_view` | Run and Build | Spustit a sestavit |  |
| `cmd.samples` | Sample Code | Ukázkový kód |  |
| `cmd.save` | Save | Uložit |  |
| `cmd.save_all` | Save All | Uložit vše |  |
| `cmd.search` | Search | Hledat |  |
| `cmd.select_all` | Select All | Vybrat vše |  |
| `cmd.settings` | Open Settings File | Otevřít soubor nastavení |  |
| `cmd.toggle_comment` | Toggle Line Comment | Přepnout řádkový komentář |  |
| `cmd.toggle_minimap` | Toggle Minimap | Přepnout minimapu |  |
| `cmd.toggle_panel` | Toggle Panel | Přepnout panel |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Přepnout primární boční panel |  |
| `cmd.tokens` | Show Tokens | Zobrazit tokeny |  |
| `cmd.undo` | Undo | Zpět |  |
| `cmd.zoom_in` | Zoom In | Přiblížit |  |
| `cmd.zoom_out` | Zoom Out | Oddálit |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Otevřete soubor z průzkumníka nebo stiskněte Ctrl+N pro nový soubor. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Sbalit složky v průzkumníku |  |
| `explorer.refresh` | Refresh Explorer | Aktualizovat průzkumník |  |
| `ext.description` | Qoqnoos language support: syntax highlighting, snippets, brackets and file icons. | Podpora jazyka Qoqnoos: zvýraznění syntaxe, fragmenty kódu, závorky a ikony souborů. |  |
| `find.none` | No results | Žádné výsledky |  |
| `find.of` | {i} of {n} | {i} z {n} |  |
| `find.placeholder` | Find | Najít |  |
| `find.replace_placeholder` | Replace | Nahradit |  |
| `folder.placeholder` | Type a folder path and press Enter. | Zadejte cestu ke složce a stiskněte Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Zadejte číslo řádku od 1 do {n}. |  |
| `lang.placeholder` | Select Display Language | Vyberte jazyk zobrazení |  |
| `menu.edit` | Edit | Upravit |  |
| `menu.file` | File | Soubor |  |
| `menu.go` | Go | Přejít |  |
| `menu.help` | Help | Nápověda |  |
| `menu.run` | Run | Spustit |  |
| `menu.selection` | Selection | Výběr |  |
| `menu.terminal` | Terminal | Terminál |  |
| `menu.view` | View | Zobrazit |  |
| `msg.about` | Qoqnoos is a programming language. This IDE is written entirely in Qoqnoos. | Qoqnoos je programovací jazyk. Toto IDE je celé napsané v jazyce Qoqnoos. |  |
| `msg.build_ok` | Executable created: {f} | Spustitelný soubor vytvořen: {f} |  |
| `msg.building` | Building native executable {f}... | Sestavuje se nativní spustitelný soubor {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | Kompilace byla úspěšně dokončena. |  |
| `msg.compiling` | Compiling {f}... | Kompiluje se {f}... |  |
| `msg.created` | Created {f} | Vytvořeno {f} |  |
| `msg.debug` | Debug ({m}): | Ladění ({m}): |  |
| `msg.done` | Done. | Hotovo. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | Instalace rozšíření VS Code se nezdařila. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | Rozšíření VS Code bylo nainstalováno do {p}. Znovu načtěte VS Code. |  |
| `msg.folder_missing` | Folder not found: {f} | Složka nenalezena: {f} |  |
| `msg.language` | Display language: {l} | Jazyk zobrazení: {l} |  |
| `msg.open_qq` | Open a .qq file first. | Nejprve otevřete soubor .qq. |  |
| `msg.ready` | Qoqnoos IDE is ready. | IDE Qoqnoos je připraveno. |  |
| `msg.run_ok` | Program finished successfully. | Program byl úspěšně dokončen. |  |
| `msg.running` | Running {f}: | Spouští se {f}: |  |
| `msg.save_failed` | Could not save {f} | Soubor {f} nelze uložit |  |
| `msg.saved` | Saved {f} | Uloženo {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Příkazy se spouštějí ve složce projektu (limit 10 sekund). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Programy se automaticky zastaví po 10 sekundách. |  |
| `palette.placeholder` | Type the name of a command to run. | Zadejte název příkazu, který chcete spustit. |  |
| `panel.close` | Close Panel | Zavřít panel |  |
| `panel.messages` | MESSAGES | ZPRÁVY |  |
| `panel.output` | OUTPUT | VÝSTUP |  |
| `panel.problems` | PROBLEMS | PROBLÉMY |  |
| `panel.terminal` | TERMINAL | TERMINÁL |  |
| `problems.none` | No problems have been detected in the workspace. | V pracovním prostoru nebyly zjištěny žádné problémy. |  |
| `quickopen.placeholder` | Search files by name | Hledat soubory podle názvu |  |
| `search.none` | No results found. | Nebyly nalezeny žádné výsledky. |  |
| `search.placeholder` | Search | Hledat |  |
| `search.results` | Results: {n} (files: {f}) | Výsledky: {n} (soubory: {f}) |  |
| `status.errors` | Errors in program | Chyby v programu |  |
| `status.ln_col` | Ln {l}, Col {c} | Ř {l}, sl {c} |  |
| `status.ready` | Ready | Připraveno |  |
| `status.spaces` | Spaces: 4 | Mezery: 4 |  |
| `view.explorer` | EXPLORER | PRŮZKUMNÍK |  |
| `view.nothing_built` | Nothing has been built yet. | Zatím nebylo nic sestaveno. |  |
| `view.outputs` | BUILD OUTPUTS | VÝSTUPY SESTAVENÍ |  |
| `view.run` | RUN AND BUILD | SPUSTIT A SESTAVIT |  |
| `view.search` | SEARCH | HLEDAT |  |
