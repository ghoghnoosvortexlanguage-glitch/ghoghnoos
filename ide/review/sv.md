# GhOGhNOOS translation review — Svenska (sv)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | internt fel: odefinierad etikett |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | Argument {1} till «{2}» måste vara {3} men är {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Funktionen «{1}»: förväntat antal argument: {2}, angivet: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Kan inte lagra ett {1}-värde i en {2}-variabel |  |
| `check.bad_target` | Invalid assignment target | Ogiltigt tilldelningsmål |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Operandernas typer skiljer sig: {1} och {2} (ingen automatisk konvertering; använd int() eller float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue är bara tillåtna i en loop |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Den inbyggda funktionen «{1}»: förväntat antal argument: {2}, angivet: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | Typparametern «{1}» kan inte härledas från argumenten |  |
| `check.comparison` | comparison | jämförelse |  |
| `check.cond_bool` | The condition must be Bool, not {1} | Villkoret måste vara Bool, inte {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Den deklarerade typen {1} matchar inte värdets typ {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | Argumentet «{1}» upprepas |  |
| `check.dup_field` | Field «{1}» is repeated | Fältet «{1}» upprepas |  |
| `check.dup_fn` | Function «{1}» is defined more than once | Funktionen «{1}» är definierad mer än en gång |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | Den globala variabeln «{1}» är definierad mer än en gång |  |
| `check.dup_param` | Parameter «{1}» is repeated | Parametern «{1}» upprepas |  |
| `check.dup_type` | Type «{1}» is defined more than once | Typen «{1}» är definierad mer än en gång |  |
| `check.dup_variant` | Variant «{1}» is repeated | Varianten «{1}» upprepas |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | En tom lista har ingen typ; skriv den, t.ex. let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | En tom Map har ingen typ; skriv den, t.ex. {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float tar ett Int/Float/Str-argument |  |
| `check.for_range` | The bounds of a for range must be Int | Gränserna för ett for-intervall måste vara Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | En for-loop kan inte iterera över typen {1} |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | Variabeln «{1}» är oföränderlig; deklarera den med var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | Implementationen av «{1}» för {2} saknar metoden «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | Metoden «{1}» i implementationen av «{2}» matchar inte trait-signaturen |  |
| `check.index_type` | The index must be Int, not {1} | Indexet måste vara Int, inte {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int tar ett Int/Float/Bool/Str-argument |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | Typen för parametern «{1}» är okänd; skriv den, t.ex. (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len tar exakt ett Str-argument |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | Loopvillkoret måste vara Bool, inte {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | En Map-nyckel måste vara Int, Str eller Bool, inte {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | Map-nyckeln måste vara {1}, inte {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match är inte fullständigt; dessa varianter saknas: {1} |  |
| `check.match_type` | match is not possible on type {1} | match är inte möjligt på typen {1} |  |
| `check.match_wild` | match on {1} needs a _ arm | match på {1} behöver en _-gren |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | Funktionen «{1}» måste returnera ett {2}-värde på alla vägar |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | Listans element måste ha samma typ: {1} och {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» kan bara användas på en föränderlig variabel (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | Struct «{1}» har inget fält som heter «{2}» |  |
| `check.no_fields` | Type {1} has no fields | Typen {1} har inga fält |  |
| `check.no_method` | Type {1} has no method named «{2}» | Typen {1} har ingen metod som heter «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | Enum «{1}» har ingen variant som heter «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | Typen för None är okänd; skriv den, t.ex. {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» är ingen funktion och kan inte anropas |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | Typen {1} implementerar inte trait «{2}» |  |
| `check.not_indexable` | Type {1} cannot be indexed | Typen {1} kan inte indexeras |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | Operatorn {1} är inte definierad för typen {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | Mönstret «{1}» passar inte typen {2} |  |
| `check.print_unit` | A Unit value cannot be printed | Ett Unit-värde kan inte skrivas ut |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | Variabeln «{1}» är redan definierad i detta omfång |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | Namnet «{1}» är reserverat för en inbyggd funktion |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Den fullständiga Result-typen är okänd; skriv den, t.ex. {1} |  |
| `check.return_outside` | return is not allowed outside a function | return är inte tillåtet utanför en funktion |  |
| `check.return_type` | The function must return {1} but returns {2} | Funktionen måste returnera {1} men returnerar {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str tar exakt ett argument (inte Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? är bara tillåtet i en funktion som returnerar Option eller Result |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | Feltypen för ? ({1}) matchar inte funktionens feltyp ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | ? kan inte användas på typen {1} |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | Typen «{1}»: förväntat antal typparametrar: {2}, angivet: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | Operatorn kan inte användas med typen {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | Funktionen «{1}» är inte definierad |  |
| `check.undefined_var` | Variable «{1}» is not defined | Variabeln «{1}» är inte definierad |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Ett Unit-värde kan inte lagras i en variabel |  |
| `check.unknown_trait` | Trait «{1}» is not defined | Trait «{1}» är inte definierad |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | Varianten «{1}»: förväntat antal värden: {2}, angivet: {3} |  |
| `err.prefix` | error [line {1}]: {2} | fel [rad {1}]: {2} |  |
| `font.invalid` | Invalid font file | Ogiltig typsnittsfil |  |
| `font.missing_table` | The font has no {1} table | Typsnittet saknar tabellen {1} |  |
| `font.no_cmap` | The font has no usable cmap | Typsnittet saknar en användbar cmap |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Kunde inte läsa typsnittet «{1}»: {2} |  |
| `gen.bool_binary` | Bool binary operator | binär Bool-operator |  |
| `gen.break_outside` | break outside a loop | break utanför en loop |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | den inbyggda funktionen «{1}» (tills vidare bara i tolken) |  |
| `gen.continue_outside` | continue outside a loop | continue utanför en loop |  |
| `gen.float_fn` | the float function | funktionen float |  |
| `gen.float_type` | the Float type | typen Float |  |
| `gen.fn_missing` | function not found | funktionen hittades inte |  |
| `gen.globals` | global variables (interpreter only for now) | globala variabler (tills vidare bara i tolken) |  |
| `gen.int_binary` | Int binary operator | binär Int-operator |  |
| `gen.int_conv` | int() on Float and Str | int() på Float och Str |  |
| `gen.internal` | Internal code generator error: {1} | Internt fel i kodgeneratorn: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len på ett värde som inte är Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, listor och Map (tills vidare bara i tolken) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, anonyma funktioner och \|> (tills vidare bara i tolken) |  |
| `gen.print_type` | printing this type | utskrift av denna typ |  |
| `gen.rt_div0` | runtime error: division by zero | körningsfel: division med noll |  |
| `gen.rt_oom` | runtime error: out of heap memory | körningsfel: heap-minnet är slut |  |
| `gen.rt_overflow` | runtime error: integer overflow | körningsfel: heltalsspill |  |
| `gen.str_order` | ordering comparison of strings | ordningsjämförelse av strängar |  |
| `gen.str_type` | str() on this type | str() på denna typ |  |
| `gen.unary` | unary operator | unär operator |  |
| `gen.unit_op` | operator on Unit | operator på Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} stöds ännu inte av den inbyggda backenden (använd kommandot run) |  |
| `gen.unsupported_word` | unsupported | stöds inte |  |
| `gen.var_missing` | variable not found | variabeln hittades inte |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Okänd escapesekvens: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Ogiltigt flyttal |  |
| `lex.bad_hex` | Invalid hexadecimal number | Ogiltigt hexadecimalt tal |  |
| `lex.bang` | '!' alone is not allowed; use not or != | '!' ensamt är inte tillåtet; använd not eller != |  |
| `lex.dot` | A single '.' is not part of the language yet | En ensam '.' ingår ännu inte i språket |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Oväntad avslutande parentes |  |
| `lex.indent` | Indentation does not match any outer level | Indraget matchar ingen yttre nivå |  |
| `lex.int_too_big` | Integer literal is too large | Heltalet är för stort |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Persiska/arabiska siffror är inte tillåtna i kod; använd 0-9 (tillåtna i strängar) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» är inget nyckelord; GhOGhNOOS-kod skrivs på engelska: använd «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Tabbar är inte tillåtna; använd blanksteg |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Oavslutad parentes |  |
| `lex.unknown_char` | Unknown character: '{1}' | Okänt tecken: '{1}' |  |
| `lex.unterminated` | Unterminated string | Oavslutad sträng |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | Den inbyggda funktionen «{1}» är inte implementerad |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Det gick inte att köra «{1}»: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Programmet stoppades efter {1} ms (tidsgränsen nåddes) |  |
| `main.built` | Built: {1} ({2} bytes) | Byggd: {1} ({2} byte) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | Modulen «{1}» hittades inte (fil {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | Modulen «{1}» får bara innehålla deklarationer (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | fel: ingen filsökväg angavs |  |
| `main.ok` | OK: no errors found | OK: inga fel hittades |  |
| `main.options` | Options: | Alternativ: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Det gick inte att läsa behörigheterna: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Det gick inte att ange körbehörighet: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Kan inte läsa filen «{1}»: {2} |  |
| `main.thread` | Could not create a thread | Kunde inte skapa en tråd |  |
| `main.u_ast` | show the syntax tree | visa syntaxträdet |  |
| `main.u_build` | build a native executable (Linux x86-64) | bygg en inbyggd körbar fil (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | lista de inbyggda funktionerna |  |
| `main.u_check` | check syntax and types only | kontrollera endast syntax och typer |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | skriv fel som error:LINE: meddelande (för verktyg och IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: GH_LANG or fa) | meddelandenas språk: en av 30 språkkoder (standard: GH_LANG eller fa) |  |
| `main.u_run` | type-check and run with the interpreter | typkontrollera och kör med tolken |  |
| `main.u_tokens` | show the tokens | visa token |  |
| `main.u_version` | show the version | visa versionen |  |
| `main.unknown_cmd` | Unknown command: {1} | Okänt kommando: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | Språket «{1}» stöds inte; språk: {2} |  |
| `main.usage` | Usage: | Användning: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | Det gick inte att skriva «{1}»: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | fel [rad {1}]: ogiltigt uttryck: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' efter parameternamnet |  |
| `parse.end_of_line` | end of line | radslut |  |
| `parse.enum_name` | an enum name | ett enum-namn |  |
| `parse.expected` | Expected {1} but found {2} | Förväntade {1} men hittade {2} |  |
| `parse.field_name` | a field name | ett fältnamn |  |
| `parse.fn_name` | a function name | ett funktionsnamn |  |
| `parse.global_name` | a global variable name | ett namn på en global variabel |  |
| `parse.indent` | an indented block | ett indraget block |  |
| `parse.loop_var` | a loop variable name | ett namn på loopvariabeln |  |
| `parse.member_name` | a method or field name | ett metod- eller fältnamn |  |
| `parse.module_name` | a module name | ett modulnamn |  |
| `parse.newline_after_colon` | a new line after ':' | en ny rad efter ':' |  |
| `parse.param_name` | a parameter name | ett parameternamn |  |
| `parse.pattern` | a pattern | ett mönster |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | Högra sidan av \|> måste vara ett funktionsanrop |  |
| `parse.struct_name` | a struct name | ett struct-namn |  |
| `parse.trait_name` | a trait name | ett trait-namn |  |
| `parse.type_name` | a type name | ett typnamn |  |
| `parse.type_param_name` | a type parameter name | ett typparameternamn |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Typen «{1}» finns inte (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | ett variabelnamn |  |
| `parse.variant_name` | a variant name | ett variantnamn |  |
| `plat.closed` | The display connection was closed | Anslutningen till skärmen stängdes |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Anslutningen till skärmen {1} misslyckades: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Inget fönster eller ingen arbetsyta är öppen ännu (anropa win_open eller canvas_open först) |  |
| `plat.no_display` | The DISPLAY variable is not set | Variabeln DISPLAY är inte satt |  |
| `plat.no_window` | The window is not open | Fönstret är inte öppet |  |
| `plat.refused` | The display refused the connection: {1} | Skärmen nekade anslutningen: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Det gick inte att skicka till skärmen: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | varning: kunde inte öppna ett fönster ({1}); fortsätter med en arbetsyta utanför skärmen |  |
| `plat.x11_error` | X11 error code {1} | X11-felkod {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Avkortat PNG-block |  |
| `png.bad_color` | Unknown PNG color type | Okänd PNG-färgtyp |  |
| `png.bad_data` | Invalid PNG data | Ogiltiga PNG-data |  |
| `png.bad_filter` | Invalid PNG filter | Ogiltigt PNG-filter |  |
| `png.not_png` | Not a PNG file | Inte en PNG-fil |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Endast 8-bitars PNG utan sammanflätning stöds |  |
| `png.short` | Image data is too short | Bilddata är för korta |  |
| `rt.bad_conv` | invalid conversion | ogiltig konvertering |  |
| `rt.bad_op` | invalid operator (internal error) | ogiltig operator (internt fel) |  |
| `rt.bad_types` | incompatible types (internal error) | inkompatibla typer (internt fel) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | ogiltig unär operator (internt fel) |  |
| `rt.div0` | division by zero | division med noll |  |
| `rt.expect_bool` | internal error: expected Bool | internt fel: Bool förväntades |  |
| `rt.expect_int` | internal error: expected Int | internt fel: Int förväntades |  |
| `rt.index` | Index {1} is out of range (length {2}) | Index {1} ligger utanför intervallet (längd {2}) |  |
| `rt.len_str` | len only works on Str | len fungerar bara på Str |  |
| `rt.no_key` | Key {1} is not in the Map | Nyckeln {1} finns inte i Map |  |
| `rt.overflow` | integer overflow | heltalsspill |  |
| `rt.pop_empty` | pop is not possible on an empty list | pop är inte möjligt på en tom lista |  |
| `rt.prefix` | runtime error [line {1}]: {2} | körningsfel [rad {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | rest vid division med noll |  |
| `rt.stack` | Recursion is too deep (stack overflow) | Rekursionen är för djup (stackspill) |  |
| `rt.str_to_float` | The string cannot be converted to Float | Strängen kan inte konverteras till Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | Strängen kan inte konverteras till Int |  |
| `rt.undefined_fn` | undefined function | odefinierad funktion |  |
| `rt.undefined_var` | undefined variable | odefinierad variabel |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap på Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | unwrap är inte möjligt på None |  |
| `zlib.bad_block` | Invalid block type | Ogiltig blocktyp |  |
| `zlib.bad_distance` | Invalid distance | Ogiltigt avstånd |  |
| `zlib.bad_huffman` | Invalid Huffman code | Ogiltig Huffman-kod |  |
| `zlib.bad_length` | Invalid length | Ogiltig längd |  |
| `zlib.distance_far` | Distance points before the start of the data | Avståndet pekar före datans början |  |
| `zlib.repeat` | Repeat code without a previous length | Upprepningskod utan föregående längd |  |
| `zlib.stored_short` | Truncated stored block | Avkortat lagrat block |  |
| `zlib.truncated` | Compressed data is truncated | Komprimerade data är avkortade |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | GhOGhNOOS-kompilator |  |
| `cmd.about` | About | Om |  |
| `cmd.ast` | Show Syntax Tree | Visa syntaxträd |  |
| `cmd.build` | Build Native Executable | Bygg inbyggd körbar fil |  |
| `cmd.change_language` | Change Display Language | Ändra visningsspråk |  |
| `cmd.clear_terminal` | Clear Terminal | Rensa terminal |  |
| `cmd.close_editor` | Close Editor | Stäng redigeraren |  |
| `cmd.command_palette` | Command Palette... | Kommandopalett... |  |
| `cmd.compile` | Compile | Kompilera |  |
| `cmd.copy` | Copy | Kopiera |  |
| `cmd.cut` | Cut | Klipp ut |  |
| `cmd.delete_line` | Delete Line | Ta bort rad |  |
| `cmd.exit` | Exit | Avsluta |  |
| `cmd.explorer` | Explorer | Utforskaren |  |
| `cmd.find` | Find | Sök |  |
| `cmd.go_to_line` | Go to Line... | Gå till rad... |  |
| `cmd.install_extension` | Install VS Code Extension | Installera VS Code-tillägg |  |
| `cmd.language_guide` | Language Guide | Språkguide |  |
| `cmd.maximize` | Maximize Window | Maximera fönstret |  |
| `cmd.move_line_down` | Move Line Down | Flytta rad nedåt |  |
| `cmd.move_line_up` | Move Line Up | Flytta rad uppåt |  |
| `cmd.new_file` | New File | Ny fil |  |
| `cmd.new_terminal` | New Terminal | Ny terminal |  |
| `cmd.open_folder` | Open Folder... | Öppna mapp... |  |
| `cmd.paste` | Paste | Klistra in |  |
| `cmd.quick_open` | Go to File... | Gå till fil... |  |
| `cmd.redo` | Redo | Gör om |  |
| `cmd.replace` | Replace | Ersätt |  |
| `cmd.reset_zoom` | Reset Zoom | Återställ zoom |  |
| `cmd.run` | Run Program | Kör program |  |
| `cmd.run_view` | Run and Build | Kör och bygg |  |
| `cmd.samples` | Sample Code | Exempelkod |  |
| `cmd.save` | Save | Spara |  |
| `cmd.save_all` | Save All | Spara alla |  |
| `cmd.search` | Search | Sök |  |
| `cmd.select_all` | Select All | Markera allt |  |
| `cmd.settings` | Open Settings File | Öppna inställningsfil |  |
| `cmd.toggle_comment` | Toggle Line Comment | Växla radkommentar |  |
| `cmd.toggle_minimap` | Toggle Minimap | Växla minikarta |  |
| `cmd.toggle_panel` | Toggle Panel | Växla panel |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Växla primärt sidofält |  |
| `cmd.tokens` | Show Tokens | Visa token |  |
| `cmd.undo` | Undo | Ångra |  |
| `cmd.zoom_in` | Zoom In | Zooma in |  |
| `cmd.zoom_out` | Zoom Out | Zooma ut |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Öppna en fil från utforskaren eller tryck Ctrl+N för att skapa en. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Fäll ihop mappar i utforskaren |  |
| `explorer.refresh` | Refresh Explorer | Uppdatera utforskaren |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | Stöd för språket GhOGhNOOS: syntaxmarkering, kodsnuttar, parenteser och filikoner. |  |
| `find.none` | No results | Inga resultat |  |
| `find.of` | {i} of {n} | {i} av {n} |  |
| `find.placeholder` | Find | Sök |  |
| `find.replace_placeholder` | Replace | Ersätt |  |
| `folder.placeholder` | Type a folder path and press Enter. | Skriv en mappsökväg och tryck på Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Skriv ett radnummer mellan 1 och {n}. |  |
| `lang.placeholder` | Select Display Language | Välj visningsspråk |  |
| `menu.edit` | Edit | Redigera |  |
| `menu.file` | File | Arkiv |  |
| `menu.go` | Go | Gå |  |
| `menu.help` | Help | Hjälp |  |
| `menu.run` | Run | Kör |  |
| `menu.selection` | Selection | Markering |  |
| `menu.terminal` | Terminal | Terminal |  |
| `menu.view` | View | Visa |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS är ett programmeringsspråk. Denna IDE är helt skriven i GhOGhNOOS. |  |
| `msg.build_ok` | Executable created: {f} | Körbar fil skapad: {f} |  |
| `msg.building` | Building native executable {f}... | Bygger inbyggd körbar fil {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | Kompileringen lyckades. |  |
| `msg.compiling` | Compiling {f}... | Kompilerar {f}... |  |
| `msg.created` | Created {f} | Skapade {f} |  |
| `msg.debug` | Debug ({m}): | Felsök ({m}): |  |
| `msg.done` | Done. | Klart. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | Det gick inte att installera VS Code-tillägget. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | VS Code-tillägget installerades i {p}. Ladda om VS Code för att använda det. |  |
| `msg.folder_missing` | Folder not found: {f} | Mappen hittades inte: {f} |  |
| `msg.language` | Display language: {l} | Visningsspråk: {l} |  |
| `msg.open_qq` | Open a .gh file first. | Öppna en .gh-fil först. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | GhOGhNOOS IDE är klar. |  |
| `msg.run_ok` | Program finished successfully. | Programmet avslutades utan fel. |  |
| `msg.running` | Running {f}: | Kör {f}: |  |
| `msg.save_failed` | Could not save {f} | Kunde inte spara {f} |  |
| `msg.saved` | Saved {f} | Sparade {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Kommandon körs i projektmappen (gräns på 10 sekunder). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Program stoppas automatiskt efter 10 sekunder. |  |
| `palette.placeholder` | Type the name of a command to run. | Skriv namnet på ett kommando att köra. |  |
| `panel.close` | Close Panel | Stäng panelen |  |
| `panel.messages` | MESSAGES | MEDDELANDEN |  |
| `panel.output` | OUTPUT | UTDATA |  |
| `panel.problems` | PROBLEMS | PROBLEM |  |
| `panel.terminal` | TERMINAL | TERMINAL |  |
| `problems.none` | No problems have been detected in the workspace. | Inga problem har upptäckts i arbetsytan. |  |
| `quickopen.placeholder` | Search files by name | Sök filer efter namn |  |
| `search.none` | No results found. | Inga resultat hittades. |  |
| `search.placeholder` | Search | Sök |  |
| `search.results` | Results: {n} (files: {f}) | Resultat: {n} (filer: {f}) |  |
| `status.errors` | Errors in program | Fel i programmet |  |
| `status.ln_col` | Ln {l}, Col {c} | Rad {l}, kol {c} |  |
| `status.ready` | Ready | Klar |  |
| `status.spaces` | Spaces: 4 | Blanksteg: 4 |  |
| `view.explorer` | EXPLORER | UTFORSKAREN |  |
| `view.nothing_built` | Nothing has been built yet. | Inget har byggts ännu. |  |
| `view.outputs` | BUILD OUTPUTS | BYGGUTDATA |  |
| `view.run` | RUN AND BUILD | KÖR OCH BYGG |  |
| `view.search` | SEARCH | SÖK |  |
