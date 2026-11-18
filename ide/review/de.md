# GhOGhNOOS translation review — Deutsch (de)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | interner Fehler: nicht definierte Marke |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | Argument {1} von «{2}» muss {3} sein, ist aber {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Funktion «{1}»: erwartete Anzahl an Argumenten: {2}, übergeben: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Ein {1}-Wert kann nicht in einer {2}-Variablen gespeichert werden |  |
| `check.bad_target` | Invalid assignment target | Ungültiges Zuweisungsziel |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Die Operandentypen unterscheiden sich: {1} und {2} (keine automatische Umwandlung; verwenden Sie int() oder float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue sind nur innerhalb einer Schleife erlaubt |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Integrierte Funktion «{1}»: erwartete Anzahl an Argumenten: {2}, übergeben: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | Der Typparameter «{1}» lässt sich nicht aus den Argumenten ableiten |  |
| `check.comparison` | comparison | Vergleich |  |
| `check.cond_bool` | The condition must be Bool, not {1} | Die Bedingung muss Bool sein, nicht {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Der deklarierte Typ {1} passt nicht zum Werttyp {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | Das Argument «{1}» kommt mehrfach vor |  |
| `check.dup_field` | Field «{1}» is repeated | Das Feld «{1}» kommt mehrfach vor |  |
| `check.dup_fn` | Function «{1}» is defined more than once | Die Funktion «{1}» ist mehrfach definiert |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | Die globale Variable «{1}» ist mehrfach definiert |  |
| `check.dup_param` | Parameter «{1}» is repeated | Der Parameter «{1}» kommt mehrfach vor |  |
| `check.dup_type` | Type «{1}» is defined more than once | Der Typ «{1}» ist mehrfach definiert |  |
| `check.dup_variant` | Variant «{1}» is repeated | Die Variante «{1}» kommt mehrfach vor |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | Eine leere Liste hat keinen Typ; geben Sie ihn an, z. B. let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Eine leere Map hat keinen Typ; geben Sie ihn an, z. B. {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float nimmt ein Int/Float/Str-Argument |  |
| `check.for_range` | The bounds of a for range must be Int | Die Grenzen eines for-Bereichs müssen Int sein |  |
| `check.for_type` | A for loop cannot iterate over type {1} | Eine for-Schleife kann nicht über den Typ {1} laufen |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | Die Variable «{1}» ist unveränderlich; deklarieren Sie sie mit var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | Der Implementierung von «{1}» für {2} fehlt die Methode «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | Die Methode «{1}» in der Implementierung von «{2}» passt nicht zur trait-Signatur |  |
| `check.index_type` | The index must be Int, not {1} | Der Index muss Int sein, nicht {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int nimmt ein Int/Float/Bool/Str-Argument |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | Der Typ des Parameters «{1}» ist unbekannt; geben Sie ihn an, z. B. (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len nimmt genau ein Str-Argument |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | Die Schleifenbedingung muss Bool sein, nicht {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | Ein Map-Schlüssel muss Int, Str oder Bool sein, nicht {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | Der Map-Schlüssel muss {1} sein, nicht {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match ist nicht vollständig; diese Varianten fehlen: {1} |  |
| `check.match_type` | match is not possible on type {1} | match ist auf dem Typ {1} nicht möglich |  |
| `check.match_wild` | match on {1} needs a _ arm | match auf {1} braucht einen _-Zweig |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | Die Funktion «{1}» muss auf jedem Pfad einen {2}-Wert zurückgeben |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | Listenelemente müssen denselben Typ haben: {1} und {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» ist nur auf einer veränderlichen Variablen (var) möglich |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | Das struct «{1}» hat kein Feld namens «{2}» |  |
| `check.no_fields` | Type {1} has no fields | Der Typ {1} hat keine Felder |  |
| `check.no_method` | Type {1} has no method named «{2}» | Der Typ {1} hat keine Methode namens «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | Das enum «{1}» hat keine Variante namens «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | Der Typ von None ist unbekannt; geben Sie ihn an, z. B. {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» ist keine Funktion und kann nicht aufgerufen werden |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | Der Typ {1} implementiert den trait «{2}» nicht |  |
| `check.not_indexable` | Type {1} cannot be indexed | Der Typ {1} kann nicht indiziert werden |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | Der Operator {1} ist für den Typ {2} nicht definiert |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | Das Muster «{1}» passt nicht zum Typ {2} |  |
| `check.print_unit` | A Unit value cannot be printed | Ein Unit-Wert kann nicht ausgegeben werden |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | Die Variable «{1}» ist in diesem Bereich bereits definiert |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | Der Name «{1}» ist für eine integrierte Funktion reserviert |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Der vollständige Result-Typ ist unbekannt; geben Sie ihn an, z. B. {1} |  |
| `check.return_outside` | return is not allowed outside a function | return ist außerhalb einer Funktion nicht erlaubt |  |
| `check.return_type` | The function must return {1} but returns {2} | Die Funktion muss {1} zurückgeben, gibt aber {2} zurück |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str nimmt genau ein Argument (nicht Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? ist nur in einer Funktion erlaubt, die Option oder Result zurückgibt |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | Der Fehlertyp von ? ({1}) passt nicht zum Fehlertyp der Funktion ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | ? kann nicht auf den Typ {1} angewendet werden |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | Typ «{1}»: erwartete Anzahl an Typparametern: {2}, übergeben: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | Der Operator kann nicht auf den Typ {1} angewendet werden |  |
| `check.undefined_fn` | Function «{1}» is not defined | Die Funktion «{1}» ist nicht definiert |  |
| `check.undefined_var` | Variable «{1}» is not defined | Die Variable «{1}» ist nicht definiert |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Ein Unit-Wert kann nicht in einer Variablen gespeichert werden |  |
| `check.unknown_trait` | Trait «{1}» is not defined | Der trait «{1}» ist nicht definiert |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | Variante «{1}»: erwartete Anzahl an Werten: {2}, übergeben: {3} |  |
| `err.prefix` | error [line {1}]: {2} | Fehler [Zeile {1}]: {2} |  |
| `font.invalid` | Invalid font file | Ungültige Schriftartdatei |  |
| `font.missing_table` | The font has no {1} table | Die Schriftart hat keine {1}-Tabelle |  |
| `font.no_cmap` | The font has no usable cmap | Die Schriftart hat keine nutzbare cmap |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Schriftart «{1}» konnte nicht gelesen werden: {2} |  |
| `gen.bool_binary` | Bool binary operator | binärer Bool-Operator |  |
| `gen.break_outside` | break outside a loop | break außerhalb einer Schleife |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | integrierte Funktion «{1}» (vorerst nur im Interpreter) |  |
| `gen.continue_outside` | continue outside a loop | continue außerhalb einer Schleife |  |
| `gen.float_fn` | the float function | die Funktion float |  |
| `gen.float_type` | the Float type | der Typ Float |  |
| `gen.fn_missing` | function not found | Funktion nicht gefunden |  |
| `gen.globals` | global variables (interpreter only for now) | globale Variablen (vorerst nur im Interpreter) |  |
| `gen.int_binary` | Int binary operator | binärer Int-Operator |  |
| `gen.int_conv` | int() on Float and Str | int() auf Float und Str |  |
| `gen.internal` | Internal code generator error: {1} | Interner Fehler des Codegenerators: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len auf einem Nicht-Str-Wert |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, Listen und Map (vorerst nur im Interpreter) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, anonyme Funktionen und \|> (vorerst nur im Interpreter) |  |
| `gen.print_type` | printing this type | Ausgabe dieses Typs |  |
| `gen.rt_div0` | runtime error: division by zero | Laufzeitfehler: Division durch null |  |
| `gen.rt_oom` | runtime error: out of heap memory | Laufzeitfehler: heap-Speicher erschöpft |  |
| `gen.rt_overflow` | runtime error: integer overflow | Laufzeitfehler: Ganzzahlüberlauf |  |
| `gen.str_order` | ordering comparison of strings | Ordnungsvergleich von Zeichenfolgen |  |
| `gen.str_type` | str() on this type | str() auf diesem Typ |  |
| `gen.unary` | unary operator | unärer Operator |  |
| `gen.unit_op` | operator on Unit | Operator auf Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} wird vom nativen Backend noch nicht unterstützt (verwenden Sie den Befehl run) |  |
| `gen.unsupported_word` | unsupported | nicht unterstützt |  |
| `gen.var_missing` | variable not found | Variable nicht gefunden |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Unbekannte Escapesequenz: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Ungültige Gleitkommazahl |  |
| `lex.bad_hex` | Invalid hexadecimal number | Ungültige Hexadezimalzahl |  |
| `lex.bang` | '!' alone is not allowed; use not or != | '!' allein ist nicht erlaubt; verwenden Sie not oder != |  |
| `lex.dot` | A single '.' is not part of the language yet | Ein einzelner '.' gehört noch nicht zur Sprache |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Unerwartete schließende Klammer |  |
| `lex.indent` | Indentation does not match any outer level | Die Einrückung passt zu keiner äußeren Ebene |  |
| `lex.int_too_big` | Integer literal is too large | Das Ganzzahlliteral ist zu groß |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Persische/arabische Ziffern sind im Code nicht erlaubt; verwenden Sie 0-9 (in Zeichenfolgen erlaubt) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» ist kein Schlüsselwort; GhOGhNOOS-Code wird auf Englisch geschrieben: verwenden Sie «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Tabulatoren sind nicht erlaubt; verwenden Sie Leerzeichen |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Nicht geschlossene Klammer |  |
| `lex.unknown_char` | Unknown character: '{1}' | Unbekanntes Zeichen: '{1}' |  |
| `lex.unterminated` | Unterminated string | Nicht abgeschlossene Zeichenfolge |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | Die integrierte Funktion «{1}» ist nicht implementiert |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Ausführen von «{1}» fehlgeschlagen: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Das Programm wurde nach {1} ms angehalten (Zeitlimit erreicht) |  |
| `main.built` | Built: {1} ({2} bytes) | Erstellt: {1} ({2} Byte) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | Modul «{1}» nicht gefunden (Datei {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | Das Modul «{1}» darf nur Deklarationen enthalten (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | Fehler: kein Dateipfad angegeben |  |
| `main.ok` | OK: no errors found | OK: keine Fehler gefunden |  |
| `main.options` | Options: | Optionen: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Lesen der Berechtigungen fehlgeschlagen: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Setzen der Ausführungsberechtigung fehlgeschlagen: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Die Datei «{1}» kann nicht gelesen werden: {2} |  |
| `main.thread` | Could not create a thread | Thread konnte nicht erstellt werden |  |
| `main.u_ast` | show the syntax tree | den Syntaxbaum anzeigen |  |
| `main.u_build` | build a native executable (Linux x86-64) | eine native ausführbare Datei erstellen (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | die integrierten Funktionen auflisten |  |
| `main.u_check` | check syntax and types only | nur Syntax und Typen prüfen |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | Fehler als error:LINE: Meldung ausgeben (für Werkzeuge und die IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | Sprache der Meldungen: einer der 30 Sprachcodes (Standard: QQ_LANG oder fa) |  |
| `main.u_run` | type-check and run with the interpreter | Typen prüfen und mit dem Interpreter ausführen |  |
| `main.u_tokens` | show the tokens | die Token anzeigen |  |
| `main.u_version` | show the version | die Version anzeigen |  |
| `main.unknown_cmd` | Unknown command: {1} | Unbekannter Befehl: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | Die Sprache «{1}» wird nicht unterstützt; Sprachen: {2} |  |
| `main.usage` | Usage: | Verwendung: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | Schreiben von «{1}» fehlgeschlagen: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | Fehler [Zeile {1}]: ungültiger Ausdruck: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' nach dem Parameternamen |  |
| `parse.end_of_line` | end of line | Zeilenende |  |
| `parse.enum_name` | an enum name | ein enum-Name |  |
| `parse.expected` | Expected {1} but found {2} | Erwartet wurde {1}, gefunden wurde {2} |  |
| `parse.field_name` | a field name | ein Feldname |  |
| `parse.fn_name` | a function name | ein Funktionsname |  |
| `parse.global_name` | a global variable name | ein Name für eine globale Variable |  |
| `parse.indent` | an indented block | ein eingerückter Block |  |
| `parse.loop_var` | a loop variable name | ein Name für die Schleifenvariable |  |
| `parse.member_name` | a method or field name | ein Methoden- oder Feldname |  |
| `parse.module_name` | a module name | ein Modulname |  |
| `parse.newline_after_colon` | a new line after ':' | eine neue Zeile nach ':' |  |
| `parse.param_name` | a parameter name | ein Parametername |  |
| `parse.pattern` | a pattern | ein Muster |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | Die rechte Seite von \|> muss ein Funktionsaufruf sein |  |
| `parse.struct_name` | a struct name | ein struct-Name |  |
| `parse.trait_name` | a trait name | ein trait-Name |  |
| `parse.type_name` | a type name | ein Typname |  |
| `parse.type_param_name` | a type parameter name | ein Typparametername |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Der Typ «{1}» existiert nicht (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | ein Variablenname |  |
| `parse.variant_name` | a variant name | ein Variantenname |  |
| `plat.closed` | The display connection was closed | Die Verbindung zur Anzeige wurde geschlossen |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Verbindung zur Anzeige {1} fehlgeschlagen: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Es ist noch kein Fenster und keine Zeichenfläche geöffnet (rufen Sie zuerst win_open oder canvas_open auf) |  |
| `plat.no_display` | The DISPLAY variable is not set | Die Variable DISPLAY ist nicht gesetzt |  |
| `plat.no_window` | The window is not open | Das Fenster ist nicht geöffnet |  |
| `plat.refused` | The display refused the connection: {1} | Die Anzeige hat die Verbindung abgelehnt: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Senden an die Anzeige fehlgeschlagen: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | Warnung: Fenster konnte nicht geöffnet werden ({1}); es wird mit einer Zeichenfläche ohne Bildschirm fortgesetzt |  |
| `plat.x11_error` | X11 error code {1} | X11-Fehlercode {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Abgeschnittener PNG-Block |  |
| `png.bad_color` | Unknown PNG color type | Unbekannter PNG-Farbtyp |  |
| `png.bad_data` | Invalid PNG data | Ungültige PNG-Daten |  |
| `png.bad_filter` | Invalid PNG filter | Ungültiger PNG-Filter |  |
| `png.not_png` | Not a PNG file | Keine PNG-Datei |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Nur 8-Bit-PNG ohne Zeilensprung wird unterstützt |  |
| `png.short` | Image data is too short | Die Bilddaten sind zu kurz |  |
| `rt.bad_conv` | invalid conversion | ungültige Umwandlung |  |
| `rt.bad_op` | invalid operator (internal error) | ungültiger Operator (interner Fehler) |  |
| `rt.bad_types` | incompatible types (internal error) | inkompatible Typen (interner Fehler) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | ungültiger unärer Operator (interner Fehler) |  |
| `rt.div0` | division by zero | Division durch null |  |
| `rt.expect_bool` | internal error: expected Bool | interner Fehler: Bool erwartet |  |
| `rt.expect_int` | internal error: expected Int | interner Fehler: Int erwartet |  |
| `rt.index` | Index {1} is out of range (length {2}) | Index {1} liegt außerhalb des Bereichs (Länge {2}) |  |
| `rt.len_str` | len only works on Str | len funktioniert nur mit Str |  |
| `rt.no_key` | Key {1} is not in the Map | Schlüssel {1} ist nicht in der Map |  |
| `rt.overflow` | integer overflow | Ganzzahlüberlauf |  |
| `rt.pop_empty` | pop is not possible on an empty list | pop ist auf einer leeren Liste nicht möglich |  |
| `rt.prefix` | runtime error [line {1}]: {2} | Laufzeitfehler [Zeile {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | Rest einer Division durch null |  |
| `rt.stack` | Recursion is too deep (stack overflow) | Die Rekursion ist zu tief (Stapelüberlauf) |  |
| `rt.str_to_float` | The string cannot be converted to Float | Die Zeichenfolge kann nicht in Float umgewandelt werden |  |
| `rt.str_to_int` | The string cannot be converted to Int | Die Zeichenfolge kann nicht in Int umgewandelt werden |  |
| `rt.undefined_fn` | undefined function | nicht definierte Funktion |  |
| `rt.undefined_var` | undefined variable | nicht definierte Variable |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap auf Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | unwrap ist auf None nicht möglich |  |
| `zlib.bad_block` | Invalid block type | Ungültiger Blocktyp |  |
| `zlib.bad_distance` | Invalid distance | Ungültige Entfernung |  |
| `zlib.bad_huffman` | Invalid Huffman code | Ungültiger Huffman-Code |  |
| `zlib.bad_length` | Invalid length | Ungültige Länge |  |
| `zlib.distance_far` | Distance points before the start of the data | Die Entfernung zeigt vor den Anfang der Daten |  |
| `zlib.repeat` | Repeat code without a previous length | Wiederholungscode ohne vorherige Länge |  |
| `zlib.stored_short` | Truncated stored block | Abgeschnittener gespeicherter Block |  |
| `zlib.truncated` | Compressed data is truncated | Die komprimierten Daten sind abgeschnitten |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | GhOGhNOOS-Compiler |  |
| `cmd.about` | About | Info |  |
| `cmd.ast` | Show Syntax Tree | Syntaxbaum anzeigen |  |
| `cmd.build` | Build Native Executable | Native ausführbare Datei erstellen |  |
| `cmd.change_language` | Change Display Language | Anzeigesprache ändern |  |
| `cmd.clear_terminal` | Clear Terminal | Terminal leeren |  |
| `cmd.close_editor` | Close Editor | Editor schließen |  |
| `cmd.command_palette` | Command Palette... | Befehlspalette... |  |
| `cmd.compile` | Compile | Kompilieren |  |
| `cmd.copy` | Copy | Kopieren |  |
| `cmd.cut` | Cut | Ausschneiden |  |
| `cmd.delete_line` | Delete Line | Zeile löschen |  |
| `cmd.exit` | Exit | Beenden |  |
| `cmd.explorer` | Explorer | Explorer |  |
| `cmd.find` | Find | Suchen |  |
| `cmd.go_to_line` | Go to Line... | Gehe zu Zeile... |  |
| `cmd.install_extension` | Install VS Code Extension | VS Code-Erweiterung installieren |  |
| `cmd.language_guide` | Language Guide | Sprachhandbuch |  |
| `cmd.maximize` | Maximize Window | Fenster maximieren |  |
| `cmd.move_line_down` | Move Line Down | Zeile nach unten verschieben |  |
| `cmd.move_line_up` | Move Line Up | Zeile nach oben verschieben |  |
| `cmd.new_file` | New File | Neue Datei |  |
| `cmd.new_terminal` | New Terminal | Neues Terminal |  |
| `cmd.open_folder` | Open Folder... | Ordner öffnen... |  |
| `cmd.paste` | Paste | Einfügen |  |
| `cmd.quick_open` | Go to File... | Gehe zu Datei... |  |
| `cmd.redo` | Redo | Wiederholen |  |
| `cmd.replace` | Replace | Ersetzen |  |
| `cmd.reset_zoom` | Reset Zoom | Zoom zurücksetzen |  |
| `cmd.run` | Run Program | Programm ausführen |  |
| `cmd.run_view` | Run and Build | Ausführen und Erstellen |  |
| `cmd.samples` | Sample Code | Beispielcode |  |
| `cmd.save` | Save | Speichern |  |
| `cmd.save_all` | Save All | Alle speichern |  |
| `cmd.search` | Search | Suchen |  |
| `cmd.select_all` | Select All | Alles auswählen |  |
| `cmd.settings` | Open Settings File | Einstellungsdatei öffnen |  |
| `cmd.toggle_comment` | Toggle Line Comment | Zeilenkommentar umschalten |  |
| `cmd.toggle_minimap` | Toggle Minimap | Minimap umschalten |  |
| `cmd.toggle_panel` | Toggle Panel | Panel umschalten |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Primäre Seitenleiste umschalten |  |
| `cmd.tokens` | Show Tokens | Token anzeigen |  |
| `cmd.undo` | Undo | Rückgängig |  |
| `cmd.zoom_in` | Zoom In | Vergrößern |  |
| `cmd.zoom_out` | Zoom Out | Verkleinern |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Öffnen Sie eine Datei im Explorer oder drücken Sie Strg+N für eine neue Datei. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Ordner im Explorer zuklappen |  |
| `explorer.refresh` | Refresh Explorer | Explorer aktualisieren |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | Unterstützung für die Sprache GhOGhNOOS: Syntaxhervorhebung, Codeausschnitte, Klammern und Dateisymbole. |  |
| `find.none` | No results | Keine Ergebnisse |  |
| `find.of` | {i} of {n} | {i} von {n} |  |
| `find.placeholder` | Find | Suchen |  |
| `find.replace_placeholder` | Replace | Ersetzen |  |
| `folder.placeholder` | Type a folder path and press Enter. | Geben Sie einen Ordnerpfad ein und drücken Sie die Eingabetaste. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Geben Sie eine Zeilennummer zwischen 1 und {n} ein. |  |
| `lang.placeholder` | Select Display Language | Anzeigesprache auswählen |  |
| `menu.edit` | Edit | Bearbeiten |  |
| `menu.file` | File | Datei |  |
| `menu.go` | Go | Gehe zu |  |
| `menu.help` | Help | Hilfe |  |
| `menu.run` | Run | Ausführen |  |
| `menu.selection` | Selection | Auswahl |  |
| `menu.terminal` | Terminal | Terminal |  |
| `menu.view` | View | Anzeigen |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS ist eine Programmiersprache. Diese IDE ist vollständig in GhOGhNOOS geschrieben. |  |
| `msg.build_ok` | Executable created: {f} | Ausführbare Datei erstellt: {f} |  |
| `msg.building` | Building native executable {f}... | Native ausführbare Datei {f} wird erstellt... |  |
| `msg.compile_ok` | Compilation finished successfully. | Kompilierung erfolgreich abgeschlossen. |  |
| `msg.compiling` | Compiling {f}... | {f} wird kompiliert... |  |
| `msg.created` | Created {f} | {f} erstellt |  |
| `msg.debug` | Debug ({m}): | Debuggen ({m}): |  |
| `msg.done` | Done. | Fertig. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | Die Installation der VS Code-Erweiterung ist fehlgeschlagen. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | VS Code-Erweiterung in {p} installiert. Laden Sie VS Code neu, um sie zu verwenden. |  |
| `msg.folder_missing` | Folder not found: {f} | Ordner nicht gefunden: {f} |  |
| `msg.language` | Display language: {l} | Anzeigesprache: {l} |  |
| `msg.open_qq` | Open a .qq file first. | Öffnen Sie zuerst eine .qq-Datei. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | Die GhOGhNOOS-IDE ist bereit. |  |
| `msg.run_ok` | Program finished successfully. | Programm erfolgreich beendet. |  |
| `msg.running` | Running {f}: | {f} wird ausgeführt: |  |
| `msg.save_failed` | Could not save {f} | {f} konnte nicht gespeichert werden |  |
| `msg.saved` | Saved {f} | {f} gespeichert |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Befehle werden im Projektordner ausgeführt (Limit 10 Sekunden). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Programme werden nach 10 Sekunden automatisch beendet. |  |
| `palette.placeholder` | Type the name of a command to run. | Geben Sie den Namen eines Befehls ein. |  |
| `panel.close` | Close Panel | Panel schließen |  |
| `panel.messages` | MESSAGES | MELDUNGEN |  |
| `panel.output` | OUTPUT | AUSGABE |  |
| `panel.problems` | PROBLEMS | PROBLEME |  |
| `panel.terminal` | TERMINAL | TERMINAL |  |
| `problems.none` | No problems have been detected in the workspace. | Im Arbeitsbereich wurden keine Probleme erkannt. |  |
| `quickopen.placeholder` | Search files by name | Dateien nach Namen suchen |  |
| `search.none` | No results found. | Keine Ergebnisse gefunden. |  |
| `search.placeholder` | Search | Suchen |  |
| `search.results` | Results: {n} (files: {f}) | Ergebnisse: {n} (Dateien: {f}) |  |
| `status.errors` | Errors in program | Fehler im Programm |  |
| `status.ln_col` | Ln {l}, Col {c} | Zeile {l}, Spalte {c} |  |
| `status.ready` | Ready | Bereit |  |
| `status.spaces` | Spaces: 4 | Leerzeichen: 4 |  |
| `view.explorer` | EXPLORER | EXPLORER |  |
| `view.nothing_built` | Nothing has been built yet. | Es wurde noch nichts erstellt. |  |
| `view.outputs` | BUILD OUTPUTS | BUILD-AUSGABEN |  |
| `view.run` | RUN AND BUILD | AUSFÜHREN UND ERSTELLEN |  |
| `view.search` | SEARCH | SUCHEN |  |
