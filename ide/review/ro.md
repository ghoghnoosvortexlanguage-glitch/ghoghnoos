# GhOGhNOOS translation review — Română (ro)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | eroare internă: etichetă nedefinită |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | Argumentul {1} al «{2}» trebuie să fie {3}, dar este {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Funcția «{1}»: număr de argumente așteptat: {2}, primit: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Nu se poate stoca o valoare {1} într-o variabilă {2} |  |
| `check.bad_target` | Invalid assignment target | Țintă de atribuire nevalidă |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Tipurile operanzilor diferă: {1} și {2} (nu există conversie automată; folosiți int() sau float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue sunt permise doar într-o buclă |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Funcția predefinită «{1}»: număr de argumente așteptat: {2}, primit: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | Parametrul de tip «{1}» nu poate fi dedus din argumente |  |
| `check.comparison` | comparison | comparație |  |
| `check.cond_bool` | The condition must be Bool, not {1} | Condiția trebuie să fie Bool, nu {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Tipul declarat {1} nu corespunde tipului valorii {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | Argumentul «{1}» se repetă |  |
| `check.dup_field` | Field «{1}» is repeated | Câmpul «{1}» se repetă |  |
| `check.dup_fn` | Function «{1}» is defined more than once | Funcția «{1}» este definită de mai multe ori |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | Variabila globală «{1}» este definită de mai multe ori |  |
| `check.dup_param` | Parameter «{1}» is repeated | Parametrul «{1}» se repetă |  |
| `check.dup_type` | Type «{1}» is defined more than once | Tipul «{1}» este definit de mai multe ori |  |
| `check.dup_variant` | Variant «{1}» is repeated | Varianta «{1}» se repetă |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | O listă goală nu are tip; scrieți-l, de ex. let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Un Map gol nu are tip; scrieți-l, de ex. {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float primește un argument Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | Limitele unui interval for trebuie să fie Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | O buclă for nu poate parcurge tipul {1} |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | Variabila «{1}» este imuabilă; declarați-o cu var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | Implementării «{1}» pentru {2} îi lipsește metoda «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | Metoda «{1}» din implementarea «{2}» nu corespunde semnăturii trait-ului |  |
| `check.index_type` | The index must be Int, not {1} | Indicele trebuie să fie Int, nu {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int primește un argument Int/Float/Bool/Str |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | Tipul parametrului «{1}» este necunoscut; scrieți-l, de ex. (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len primește exact un argument Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | Condiția buclei trebuie să fie Bool, nu {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | Cheia unui Map trebuie să fie Int, Str sau Bool, nu {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | Cheia Map trebuie să fie {1}, nu {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match nu este exhaustiv; variante neacoperite: {1} |  |
| `check.match_type` | match is not possible on type {1} | match nu este posibil pe tipul {1} |  |
| `check.match_wild` | match on {1} needs a _ arm | Un match pe {1} are nevoie de o ramură _ |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | Funcția «{1}» trebuie să returneze o valoare {2} pe toate căile |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | Elementele listei trebuie să aibă același tip: {1} și {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» se poate folosi doar pe o variabilă modificabilă (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | Struct-ul «{1}» nu are un câmp numit «{2}» |  |
| `check.no_fields` | Type {1} has no fields | Tipul {1} nu are câmpuri |  |
| `check.no_method` | Type {1} has no method named «{2}» | Tipul {1} nu are o metodă numită «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | Enum-ul «{1}» nu are o variantă numită «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | Tipul lui None este necunoscut; scrieți-l, de ex. {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» nu este o funcție și nu poate fi apelat |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | Tipul {1} nu implementează trait-ul «{2}» |  |
| `check.not_indexable` | Type {1} cannot be indexed | Tipul {1} nu poate fi indexat |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | Operatorul {1} nu este definit pentru tipul {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | Modelul «{1}» nu se potrivește cu tipul {2} |  |
| `check.print_unit` | A Unit value cannot be printed | O valoare Unit nu poate fi afișată |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | Variabila «{1}» este deja definită în acest domeniu |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | Numele «{1}» este rezervat pentru o funcție predefinită |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Tipul complet al Result este necunoscut; scrieți-l, de ex. {1} |  |
| `check.return_outside` | return is not allowed outside a function | return nu este permis în afara unei funcții |  |
| `check.return_type` | The function must return {1} but returns {2} | Funcția trebuie să returneze {1}, dar returnează {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str primește exact un argument (nu Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? este permis doar într-o funcție care returnează Option sau Result |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | Tipul de eroare al ? ({1}) nu corespunde cu tipul de eroare al funcției ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | ? nu poate fi folosit pe tipul {1} |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | Tipul «{1}»: număr de parametri de tip așteptat: {2}, primit: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | Operatorul nu poate fi folosit cu tipul {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | Funcția «{1}» nu este definită |  |
| `check.undefined_var` | Variable «{1}» is not defined | Variabila «{1}» nu este definită |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | O valoare Unit nu poate fi stocată într-o variabilă |  |
| `check.unknown_trait` | Trait «{1}» is not defined | Trait-ul «{1}» nu este definit |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | Varianta «{1}»: număr de valori așteptat: {2}, primit: {3} |  |
| `err.prefix` | error [line {1}]: {2} | eroare [linia {1}]: {2} |  |
| `font.invalid` | Invalid font file | Fișier de font nevalid |  |
| `font.missing_table` | The font has no {1} table | Fontul nu are tabelul {1} |  |
| `font.no_cmap` | The font has no usable cmap | Fontul nu are un cmap utilizabil |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Fontul «{1}» nu a putut fi citit: {2} |  |
| `gen.bool_binary` | Bool binary operator | operator binar Bool |  |
| `gen.break_outside` | break outside a loop | break în afara unei bucle |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | funcția predefinită «{1}» (deocamdată doar în interpretor) |  |
| `gen.continue_outside` | continue outside a loop | continue în afara unei bucle |  |
| `gen.float_fn` | the float function | funcția float |  |
| `gen.float_type` | the Float type | tipul Float |  |
| `gen.fn_missing` | function not found | funcția nu a fost găsită |  |
| `gen.globals` | global variables (interpreter only for now) | variabile globale (deocamdată doar în interpretor) |  |
| `gen.int_binary` | Int binary operator | operator binar Int |  |
| `gen.int_conv` | int() on Float and Str | int() pe Float și Str |  |
| `gen.internal` | Internal code generator error: {1} | Eroare internă a generatorului de cod: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len pe o valoare care nu este Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, liste și Map (deocamdată doar în interpretor) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, funcții anonime și \|> (deocamdată doar în interpretor) |  |
| `gen.print_type` | printing this type | afișarea acestui tip |  |
| `gen.rt_div0` | runtime error: division by zero | eroare la rulare: împărțire la zero |  |
| `gen.rt_oom` | runtime error: out of heap memory | eroare la rulare: memoria heap s-a epuizat |  |
| `gen.rt_overflow` | runtime error: integer overflow | eroare la rulare: depășire de întreg |  |
| `gen.str_order` | ordering comparison of strings | comparația de ordine a șirurilor |  |
| `gen.str_type` | str() on this type | str() pe acest tip |  |
| `gen.unary` | unary operator | operator unar |  |
| `gen.unit_op` | operator on Unit | operator pe Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} nu este încă acceptat de backendul nativ (folosiți comanda run) |  |
| `gen.unsupported_word` | unsupported | neacceptat |  |
| `gen.var_missing` | variable not found | variabila nu a fost găsită |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Secvență de escape necunoscută: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Număr în virgulă mobilă nevalid |  |
| `lex.bad_hex` | Invalid hexadecimal number | Număr hexazecimal nevalid |  |
| `lex.bang` | '!' alone is not allowed; use not or != | '!' singur nu este permis; folosiți not sau != |  |
| `lex.dot` | A single '.' is not part of the language yet | Un '.' izolat nu face încă parte din limbaj |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Paranteză de închidere neașteptată |  |
| `lex.indent` | Indentation does not match any outer level | Indentarea nu corespunde niciunui nivel exterior |  |
| `lex.int_too_big` | Integer literal is too large | Literalul întreg este prea mare |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Cifrele persane/arabe nu sunt permise în cod; folosiți 0-9 (sunt permise în șiruri) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» nu este un cuvânt cheie; codul GhOGhNOOS se scrie în engleză: folosiți «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Tabulatoarele nu sunt permise; folosiți spații |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Paranteză neînchisă |  |
| `lex.unknown_char` | Unknown character: '{1}' | Caracter necunoscut: '{1}' |  |
| `lex.unterminated` | Unterminated string | Șir neterminat |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | Funcția predefinită «{1}» nu este implementată |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Rularea «{1}» a eșuat: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Programul a fost oprit după {1} ms (s-a atins limita de timp) |  |
| `main.built` | Built: {1} ({2} bytes) | Construit: {1} ({2} octeți) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | Modulul «{1}» nu a fost găsit (fișierul {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | Modulul «{1}» poate conține doar declarații (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | eroare: nu s-a dat calea unui fișier |  |
| `main.ok` | OK: no errors found | OK: nu s-au găsit erori |  |
| `main.options` | Options: | Opțiuni: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Citirea permisiunilor a eșuat: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Setarea permisiunii de execuție a eșuat: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Fișierul «{1}» nu poate fi citit: {2} |  |
| `main.thread` | Could not create a thread | Nu s-a putut crea un fir de execuție |  |
| `main.u_ast` | show the syntax tree | afișarea arborelui sintactic |  |
| `main.u_build` | build a native executable (Linux x86-64) | construirea unui executabil nativ (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | listarea funcțiilor predefinite |  |
| `main.u_check` | check syntax and types only | verificarea doar a sintaxei și tipurilor |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | afișarea erorilor ca error:LINE: mesaj (pentru instrumente și IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | limba mesajelor: unul dintre cele 30 de coduri de limbă (implicit: QQ_LANG sau fa) |  |
| `main.u_run` | type-check and run with the interpreter | verificarea tipurilor și rularea cu interpretorul |  |
| `main.u_tokens` | show the tokens | afișarea tokenurilor |  |
| `main.u_version` | show the version | afișarea versiunii |  |
| `main.unknown_cmd` | Unknown command: {1} | Comandă necunoscută: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | Limba «{1}» nu este acceptată; limbi: {2} |  |
| `main.usage` | Usage: | Utilizare: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | Scrierea «{1}» a eșuat: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | eroare [linia {1}]: expresie nevalidă: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' după numele parametrului |  |
| `parse.end_of_line` | end of line | sfârșitul liniei |  |
| `parse.enum_name` | an enum name | un nume de enum |  |
| `parse.expected` | Expected {1} but found {2} | Se aștepta {1}, dar s-a găsit {2} |  |
| `parse.field_name` | a field name | un nume de câmp |  |
| `parse.fn_name` | a function name | un nume de funcție |  |
| `parse.global_name` | a global variable name | un nume de variabilă globală |  |
| `parse.indent` | an indented block | un bloc indentat |  |
| `parse.loop_var` | a loop variable name | un nume de variabilă de buclă |  |
| `parse.member_name` | a method or field name | un nume de metodă sau câmp |  |
| `parse.module_name` | a module name | un nume de modul |  |
| `parse.newline_after_colon` | a new line after ':' | o linie nouă după ':' |  |
| `parse.param_name` | a parameter name | un nume de parametru |  |
| `parse.pattern` | a pattern | un model |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | Partea dreaptă a \|> trebuie să fie un apel de funcție |  |
| `parse.struct_name` | a struct name | un nume de struct |  |
| `parse.trait_name` | a trait name | un nume de trait |  |
| `parse.type_name` | a type name | un nume de tip |  |
| `parse.type_param_name` | a type parameter name | un nume de parametru de tip |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Tipul «{1}» nu există (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | un nume de variabilă |  |
| `parse.variant_name` | a variant name | un nume de variantă |  |
| `plat.closed` | The display connection was closed | Conexiunea cu ecranul a fost închisă |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Conectarea la ecranul {1} a eșuat: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Nu este deschisă încă nicio fereastră sau pânză (apelați mai întâi win_open sau canvas_open) |  |
| `plat.no_display` | The DISPLAY variable is not set | Variabila DISPLAY nu este setată |  |
| `plat.no_window` | The window is not open | Fereastra nu este deschisă |  |
| `plat.refused` | The display refused the connection: {1} | Ecranul a refuzat conexiunea: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Trimiterea către ecran a eșuat: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | avertisment: nu s-a putut deschide o fereastră ({1}); se continuă cu o pânză în afara ecranului |  |
| `plat.x11_error` | X11 error code {1} | Cod de eroare X11 {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Bloc PNG trunchiat |  |
| `png.bad_color` | Unknown PNG color type | Tip de culoare PNG necunoscut |  |
| `png.bad_data` | Invalid PNG data | Date PNG nevalide |  |
| `png.bad_filter` | Invalid PNG filter | Filtru PNG nevalid |  |
| `png.not_png` | Not a PNG file | Nu este un fișier PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Este acceptat doar PNG pe 8 biți neîntrețesut |  |
| `png.short` | Image data is too short | Datele imaginii sunt prea scurte |  |
| `rt.bad_conv` | invalid conversion | conversie nevalidă |  |
| `rt.bad_op` | invalid operator (internal error) | operator nevalid (eroare internă) |  |
| `rt.bad_types` | incompatible types (internal error) | tipuri incompatibile (eroare internă) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | operator unar nevalid (eroare internă) |  |
| `rt.div0` | division by zero | împărțire la zero |  |
| `rt.expect_bool` | internal error: expected Bool | eroare internă: se aștepta Bool |  |
| `rt.expect_int` | internal error: expected Int | eroare internă: se aștepta Int |  |
| `rt.index` | Index {1} is out of range (length {2}) | Indicele {1} este în afara intervalului (lungime {2}) |  |
| `rt.len_str` | len only works on Str | len funcționează doar pe Str |  |
| `rt.no_key` | Key {1} is not in the Map | Cheia {1} nu este în Map |  |
| `rt.overflow` | integer overflow | depășire de întreg |  |
| `rt.pop_empty` | pop is not possible on an empty list | pop nu este posibil pe o listă goală |  |
| `rt.prefix` | runtime error [line {1}]: {2} | eroare la rulare [linia {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | restul împărțirii la zero |  |
| `rt.stack` | Recursion is too deep (stack overflow) | Recursivitatea este prea adâncă (depășire de stivă) |  |
| `rt.str_to_float` | The string cannot be converted to Float | Șirul nu poate fi convertit în Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | Șirul nu poate fi convertit în Int |  |
| `rt.undefined_fn` | undefined function | funcție nedefinită |  |
| `rt.undefined_var` | undefined variable | variabilă nedefinită |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap pe Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | unwrap nu este posibil pe None |  |
| `zlib.bad_block` | Invalid block type | Tip de bloc nevalid |  |
| `zlib.bad_distance` | Invalid distance | Distanță nevalidă |  |
| `zlib.bad_huffman` | Invalid Huffman code | Cod Huffman nevalid |  |
| `zlib.bad_length` | Invalid length | Lungime nevalidă |  |
| `zlib.distance_far` | Distance points before the start of the data | Distanța indică înainte de începutul datelor |  |
| `zlib.repeat` | Repeat code without a previous length | Cod de repetare fără lungime anterioară |  |
| `zlib.stored_short` | Truncated stored block | Bloc stocat trunchiat |  |
| `zlib.truncated` | Compressed data is truncated | Datele comprimate sunt trunchiate |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | Compilator GhOGhNOOS |  |
| `cmd.about` | About | Despre |  |
| `cmd.ast` | Show Syntax Tree | Afișare arbore sintactic |  |
| `cmd.build` | Build Native Executable | Construire executabil nativ |  |
| `cmd.change_language` | Change Display Language | Schimbare limbă de afișare |  |
| `cmd.clear_terminal` | Clear Terminal | Golire terminal |  |
| `cmd.close_editor` | Close Editor | Închidere editor |  |
| `cmd.command_palette` | Command Palette... | Paleta de comenzi... |  |
| `cmd.compile` | Compile | Compilare |  |
| `cmd.copy` | Copy | Copiere |  |
| `cmd.cut` | Cut | Decupare |  |
| `cmd.delete_line` | Delete Line | Ștergere linie |  |
| `cmd.exit` | Exit | Ieșire |  |
| `cmd.explorer` | Explorer | Explorator |  |
| `cmd.find` | Find | Căutare |  |
| `cmd.go_to_line` | Go to Line... | Salt la linie... |  |
| `cmd.install_extension` | Install VS Code Extension | Instalare extensie VS Code |  |
| `cmd.language_guide` | Language Guide | Ghidul limbajului |  |
| `cmd.maximize` | Maximize Window | Maximizare fereastră |  |
| `cmd.move_line_down` | Move Line Down | Mutare linie în jos |  |
| `cmd.move_line_up` | Move Line Up | Mutare linie în sus |  |
| `cmd.new_file` | New File | Fișier nou |  |
| `cmd.new_terminal` | New Terminal | Terminal nou |  |
| `cmd.open_folder` | Open Folder... | Deschidere folder... |  |
| `cmd.paste` | Paste | Lipire |  |
| `cmd.quick_open` | Go to File... | Salt la fișier... |  |
| `cmd.redo` | Redo | Refacere |  |
| `cmd.replace` | Replace | Înlocuire |  |
| `cmd.reset_zoom` | Reset Zoom | Resetare zoom |  |
| `cmd.run` | Run Program | Rulare program |  |
| `cmd.run_view` | Run and Build | Rulare și construire |  |
| `cmd.samples` | Sample Code | Cod exemplu |  |
| `cmd.save` | Save | Salvare |  |
| `cmd.save_all` | Save All | Salvare totală |  |
| `cmd.search` | Search | Căutare |  |
| `cmd.select_all` | Select All | Selectare totală |  |
| `cmd.settings` | Open Settings File | Deschidere fișier de setări |  |
| `cmd.toggle_comment` | Toggle Line Comment | Comutare comentariu de linie |  |
| `cmd.toggle_minimap` | Toggle Minimap | Comutare minihartă |  |
| `cmd.toggle_panel` | Toggle Panel | Comutare panou |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Comutare bară laterală principală |  |
| `cmd.tokens` | Show Tokens | Afișare tokenuri |  |
| `cmd.undo` | Undo | Anulare |  |
| `cmd.zoom_in` | Zoom In | Mărire |  |
| `cmd.zoom_out` | Zoom Out | Micșorare |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Deschideți un fișier din explorator sau apăsați Ctrl+N pentru unul nou. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Restrângere foldere în explorator |  |
| `explorer.refresh` | Refresh Explorer | Reîmprospătare explorator |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | Suport pentru limbajul GhOGhNOOS: evidențierea sintaxei, fragmente, paranteze și pictograme de fișiere. |  |
| `find.none` | No results | Niciun rezultat |  |
| `find.of` | {i} of {n} | {i} din {n} |  |
| `find.placeholder` | Find | Căutare |  |
| `find.replace_placeholder` | Replace | Înlocuire |  |
| `folder.placeholder` | Type a folder path and press Enter. | Tastați calea unui folder și apăsați Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Tastați un număr de linie între 1 și {n}. |  |
| `lang.placeholder` | Select Display Language | Selectați limba de afișare |  |
| `menu.edit` | Edit | Editare |  |
| `menu.file` | File | Fișier |  |
| `menu.go` | Go | Salt |  |
| `menu.help` | Help | Ajutor |  |
| `menu.run` | Run | Rulare |  |
| `menu.selection` | Selection | Selecție |  |
| `menu.terminal` | Terminal | Terminal |  |
| `menu.view` | View | Vizualizare |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS este un limbaj de programare. Acest IDE este scris în întregime în GhOGhNOOS. |  |
| `msg.build_ok` | Executable created: {f} | Executabil creat: {f} |  |
| `msg.building` | Building native executable {f}... | Se construiește executabilul nativ {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | Compilarea s-a încheiat cu succes. |  |
| `msg.compiling` | Compiling {f}... | Se compilează {f}... |  |
| `msg.created` | Created {f} | S-a creat {f} |  |
| `msg.debug` | Debug ({m}): | Depanare ({m}): |  |
| `msg.done` | Done. | Gata. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | Instalarea extensiei VS Code a eșuat. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | Extensia VS Code a fost instalată în {p}. Reîncărcați VS Code pentru a o folosi. |  |
| `msg.folder_missing` | Folder not found: {f} | Folderul nu a fost găsit: {f} |  |
| `msg.language` | Display language: {l} | Limbă de afișare: {l} |  |
| `msg.open_qq` | Open a .qq file first. | Deschideți mai întâi un fișier .qq. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | IDE-ul GhOGhNOOS este gata. |  |
| `msg.run_ok` | Program finished successfully. | Programul s-a încheiat cu succes. |  |
| `msg.running` | Running {f}: | Se rulează {f}: |  |
| `msg.save_failed` | Could not save {f} | Nu s-a putut salva {f} |  |
| `msg.saved` | Saved {f} | S-a salvat {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Comenzile rulează în folderul proiectului (limită de 10 secunde). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Programele se opresc automat după 10 secunde. |  |
| `palette.placeholder` | Type the name of a command to run. | Tastați numele unei comenzi de rulat. |  |
| `panel.close` | Close Panel | Închidere panou |  |
| `panel.messages` | MESSAGES | MESAJE |  |
| `panel.output` | OUTPUT | IEȘIRE |  |
| `panel.problems` | PROBLEMS | PROBLEME |  |
| `panel.terminal` | TERMINAL | TERMINAL |  |
| `problems.none` | No problems have been detected in the workspace. | Nu s-au detectat probleme în spațiul de lucru. |  |
| `quickopen.placeholder` | Search files by name | Căutare fișiere după nume |  |
| `search.none` | No results found. | Nu s-au găsit rezultate. |  |
| `search.placeholder` | Search | Căutare |  |
| `search.results` | Results: {n} (files: {f}) | Rezultate: {n} (fișiere: {f}) |  |
| `status.errors` | Errors in program | Erori în program |  |
| `status.ln_col` | Ln {l}, Col {c} | Ln {l}, Col {c} |  |
| `status.ready` | Ready | Gata |  |
| `status.spaces` | Spaces: 4 | Spații: 4 |  |
| `view.explorer` | EXPLORER | EXPLORATOR |  |
| `view.nothing_built` | Nothing has been built yet. | Nu s-a construit încă nimic. |  |
| `view.outputs` | BUILD OUTPUTS | REZULTATE CONSTRUIRE |  |
| `view.run` | RUN AND BUILD | RULARE ȘI CONSTRUIRE |  |
| `view.search` | SEARCH | CĂUTARE |  |
