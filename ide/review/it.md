# GhOGhNOOS translation review — Italiano (it)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | errore interno: etichetta non definita |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | L'argomento {1} di «{2}» deve essere {3} ma è {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Funzione «{1}»: numero di argomenti previsto: {2}, fornito: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Impossibile memorizzare un valore {1} in una variabile {2} |  |
| `check.bad_target` | Invalid assignment target | Destinazione di assegnazione non valida |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | I tipi degli operandi sono diversi: {1} e {2} (non esiste conversione automatica; usare int() o float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue sono consentiti solo all'interno di un ciclo |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Funzione predefinita «{1}»: numero di argomenti previsto: {2}, fornito: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | Impossibile dedurre il parametro di tipo «{1}» dagli argomenti |  |
| `check.comparison` | comparison | confronto |  |
| `check.cond_bool` | The condition must be Bool, not {1} | La condizione deve essere Bool, non {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Il tipo dichiarato {1} non corrisponde al tipo del valore {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | L'argomento «{1}» è ripetuto |  |
| `check.dup_field` | Field «{1}» is repeated | Il campo «{1}» è ripetuto |  |
| `check.dup_fn` | Function «{1}» is defined more than once | La funzione «{1}» è definita più di una volta |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | La variabile globale «{1}» è definita più di una volta |  |
| `check.dup_param` | Parameter «{1}» is repeated | Il parametro «{1}» è ripetuto |  |
| `check.dup_type` | Type «{1}» is defined more than once | Il tipo «{1}» è definito più di una volta |  |
| `check.dup_variant` | Variant «{1}» is repeated | La variante «{1}» è ripetuta |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | Una lista vuota non ha tipo; scriverlo, ad es. let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Una Map vuota non ha tipo; scriverlo, ad es. {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float accetta un argomento Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | I limiti di un intervallo for devono essere Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | Un ciclo for non può scorrere il tipo {1} |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | La variabile «{1}» è immutabile; dichiararla con var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | All'implementazione di «{1}» per {2} manca il metodo «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | Il metodo «{1}» nell'implementazione di «{2}» non corrisponde alla firma del trait |  |
| `check.index_type` | The index must be Int, not {1} | L'indice deve essere Int, non {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int accetta un argomento Int/Float/Bool/Str |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | Il tipo del parametro «{1}» è sconosciuto; scriverlo, ad es. (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len accetta esattamente un argomento Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | La condizione del ciclo deve essere Bool, non {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | La chiave di una Map deve essere Int, Str o Bool, non {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | La chiave della Map deve essere {1}, non {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | Il match non è esaustivo; varianti non coperte: {1} |  |
| `check.match_type` | match is not possible on type {1} | match non è possibile sul tipo {1} |  |
| `check.match_wild` | match on {1} needs a _ arm | Un match su {1} richiede un ramo _ |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | La funzione «{1}» deve restituire un valore {2} in tutti i percorsi |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | Gli elementi della lista devono avere lo stesso tipo: {1} e {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» si può usare solo su una variabile modificabile (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | Lo struct «{1}» non ha un campo chiamato «{2}» |  |
| `check.no_fields` | Type {1} has no fields | Il tipo {1} non ha campi |  |
| `check.no_method` | Type {1} has no method named «{2}» | Il tipo {1} non ha un metodo chiamato «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | L'enum «{1}» non ha una variante chiamata «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | Il tipo di None è sconosciuto; scriverlo, ad es. {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» non è una funzione e non può essere chiamato |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | Il tipo {1} non implementa il trait «{2}» |  |
| `check.not_indexable` | Type {1} cannot be indexed | Il tipo {1} non è indicizzabile |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | L'operatore {1} non è definito per il tipo {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | Il pattern «{1}» non corrisponde al tipo {2} |  |
| `check.print_unit` | A Unit value cannot be printed | Un valore Unit non può essere stampato |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | La variabile «{1}» è già definita in questo ambito |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | Il nome «{1}» è riservato a una funzione predefinita |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Il tipo completo di Result è sconosciuto; scriverlo, ad es. {1} |  |
| `check.return_outside` | return is not allowed outside a function | return non è consentito fuori da una funzione |  |
| `check.return_type` | The function must return {1} but returns {2} | La funzione deve restituire {1} ma restituisce {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str accetta esattamente un argomento (non Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? è consentito solo in una funzione che restituisce Option o Result |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | Il tipo di errore di ? ({1}) non corrisponde a quello della funzione ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | ? non può essere usato sul tipo {1} |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | Tipo «{1}»: numero di parametri di tipo previsto: {2}, fornito: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | L'operatore non può essere usato con il tipo {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | La funzione «{1}» non è definita |  |
| `check.undefined_var` | Variable «{1}» is not defined | La variabile «{1}» non è definita |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Un valore Unit non può essere memorizzato in una variabile |  |
| `check.unknown_trait` | Trait «{1}» is not defined | Il trait «{1}» non è definito |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | Variante «{1}»: numero di valori previsto: {2}, fornito: {3} |  |
| `err.prefix` | error [line {1}]: {2} | errore [riga {1}]: {2} |  |
| `font.invalid` | Invalid font file | File di carattere non valido |  |
| `font.missing_table` | The font has no {1} table | Il carattere non ha la tabella {1} |  |
| `font.no_cmap` | The font has no usable cmap | Il carattere non ha una cmap utilizzabile |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Impossibile leggere il carattere «{1}»: {2} |  |
| `gen.bool_binary` | Bool binary operator | operatore binario Bool |  |
| `gen.break_outside` | break outside a loop | break fuori da un ciclo |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | funzione predefinita «{1}» (per ora solo nell'interprete) |  |
| `gen.continue_outside` | continue outside a loop | continue fuori da un ciclo |  |
| `gen.float_fn` | the float function | la funzione float |  |
| `gen.float_type` | the Float type | il tipo Float |  |
| `gen.fn_missing` | function not found | funzione non trovata |  |
| `gen.globals` | global variables (interpreter only for now) | variabili globali (per ora solo nell'interprete) |  |
| `gen.int_binary` | Int binary operator | operatore binario Int |  |
| `gen.int_conv` | int() on Float and Str | int() su Float e Str |  |
| `gen.internal` | Internal code generator error: {1} | Errore interno del generatore di codice: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len su un valore non Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, liste e Map (per ora solo nell'interprete) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, funzioni anonime e \|> (per ora solo nell'interprete) |  |
| `gen.print_type` | printing this type | stampa di questo tipo |  |
| `gen.rt_div0` | runtime error: division by zero | errore di esecuzione: divisione per zero |  |
| `gen.rt_oom` | runtime error: out of heap memory | errore di esecuzione: memoria heap esaurita |  |
| `gen.rt_overflow` | runtime error: integer overflow | errore di esecuzione: overflow di intero |  |
| `gen.str_order` | ordering comparison of strings | confronto di ordine tra stringhe |  |
| `gen.str_type` | str() on this type | str() su questo tipo |  |
| `gen.unary` | unary operator | operatore unario |  |
| `gen.unit_op` | operator on Unit | operatore su Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} non è ancora supportato dal backend nativo (usare il comando run) |  |
| `gen.unsupported_word` | unsupported | non supportato |  |
| `gen.var_missing` | variable not found | variabile non trovata |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Sequenza di escape sconosciuta: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Numero in virgola mobile non valido |  |
| `lex.bad_hex` | Invalid hexadecimal number | Numero esadecimale non valido |  |
| `lex.bang` | '!' alone is not allowed; use not or != | '!' da solo non è consentito; usare not o != |  |
| `lex.dot` | A single '.' is not part of the language yet | Un '.' isolato non fa ancora parte del linguaggio |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Parentesi di chiusura inattesa |  |
| `lex.indent` | Indentation does not match any outer level | Il rientro non corrisponde ad alcun livello esterno |  |
| `lex.int_too_big` | Integer literal is too large | Il letterale intero è troppo grande |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Le cifre persiane/arabe non sono consentite nel codice; usare 0-9 (consentite nelle stringhe) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» non è una parola chiave; il codice GhOGhNOOS si scrive in inglese: usare «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Le tabulazioni non sono consentite; usare gli spazi |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Parentesi non chiusa |  |
| `lex.unknown_char` | Unknown character: '{1}' | Carattere sconosciuto: '{1}' |  |
| `lex.unterminated` | Unterminated string | Stringa non terminata |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | La funzione predefinita «{1}» non è implementata |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Esecuzione di «{1}» non riuscita: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Il programma è stato fermato dopo {1} ms (limite di tempo raggiunto) |  |
| `main.built` | Built: {1} ({2} bytes) | Compilato: {1} ({2} byte) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | Modulo «{1}» non trovato (file {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | Il modulo «{1}» può contenere solo dichiarazioni (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | errore: nessun percorso di file indicato |  |
| `main.ok` | OK: no errors found | OK: nessun errore trovato |  |
| `main.options` | Options: | Opzioni: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Lettura dei permessi non riuscita: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Impostazione del permesso di esecuzione non riuscita: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Impossibile leggere il file «{1}»: {2} |  |
| `main.thread` | Could not create a thread | Impossibile creare un thread |  |
| `main.u_ast` | show the syntax tree | mostrare l'albero sintattico |  |
| `main.u_build` | build a native executable (Linux x86-64) | compilare un eseguibile nativo (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | elencare le funzioni predefinite |  |
| `main.u_check` | check syntax and types only | controllare solo sintassi e tipi |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | mostrare gli errori come error:LINE: messaggio (per strumenti e IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: GH_LANG or fa) | lingua dei messaggi: uno dei 30 codici di lingua (predefinito: GH_LANG o fa) |  |
| `main.u_run` | type-check and run with the interpreter | controllare i tipi ed eseguire con l'interprete |  |
| `main.u_tokens` | show the tokens | mostrare i token |  |
| `main.u_version` | show the version | mostrare la versione |  |
| `main.unknown_cmd` | Unknown command: {1} | Comando sconosciuto: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | La lingua «{1}» non è supportata; lingue: {2} |  |
| `main.usage` | Usage: | Uso: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | Scrittura di «{1}» non riuscita: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | errore [riga {1}]: espressione non valida: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' dopo il nome del parametro |  |
| `parse.end_of_line` | end of line | fine riga |  |
| `parse.enum_name` | an enum name | un nome di enum |  |
| `parse.expected` | Expected {1} but found {2} | Era previsto {1} ma è stato trovato {2} |  |
| `parse.field_name` | a field name | un nome di campo |  |
| `parse.fn_name` | a function name | un nome di funzione |  |
| `parse.global_name` | a global variable name | un nome di variabile globale |  |
| `parse.indent` | an indented block | un blocco rientrato |  |
| `parse.loop_var` | a loop variable name | un nome di variabile del ciclo |  |
| `parse.member_name` | a method or field name | un nome di metodo o di campo |  |
| `parse.module_name` | a module name | un nome di modulo |  |
| `parse.newline_after_colon` | a new line after ':' | una nuova riga dopo ':' |  |
| `parse.param_name` | a parameter name | un nome di parametro |  |
| `parse.pattern` | a pattern | un pattern |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | Il lato destro di \|> deve essere una chiamata di funzione |  |
| `parse.struct_name` | a struct name | un nome di struct |  |
| `parse.trait_name` | a trait name | un nome di trait |  |
| `parse.type_name` | a type name | un nome di tipo |  |
| `parse.type_param_name` | a type parameter name | un nome di parametro di tipo |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Il tipo «{1}» non esiste (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | un nome di variabile |  |
| `parse.variant_name` | a variant name | un nome di variante |  |
| `plat.closed` | The display connection was closed | La connessione al display è stata chiusa |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Connessione al display {1} non riuscita: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Nessuna finestra o area di disegno è ancora aperta (chiamare prima win_open o canvas_open) |  |
| `plat.no_display` | The DISPLAY variable is not set | La variabile DISPLAY non è impostata |  |
| `plat.no_window` | The window is not open | La finestra non è aperta |  |
| `plat.refused` | The display refused the connection: {1} | Il display ha rifiutato la connessione: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Invio al display non riuscito: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | avviso: impossibile aprire una finestra ({1}); si continua con un'area di disegno fuori schermo |  |
| `plat.x11_error` | X11 error code {1} | Errore X11 codice {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Blocco PNG troncato |  |
| `png.bad_color` | Unknown PNG color type | Tipo di colore PNG sconosciuto |  |
| `png.bad_data` | Invalid PNG data | Dati PNG non validi |  |
| `png.bad_filter` | Invalid PNG filter | Filtro PNG non valido |  |
| `png.not_png` | Not a PNG file | Non è un file PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | È supportato solo PNG a 8 bit non interlacciato |  |
| `png.short` | Image data is too short | I dati dell'immagine sono troppo corti |  |
| `rt.bad_conv` | invalid conversion | conversione non valida |  |
| `rt.bad_op` | invalid operator (internal error) | operatore non valido (errore interno) |  |
| `rt.bad_types` | incompatible types (internal error) | tipi incompatibili (errore interno) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | operatore unario non valido (errore interno) |  |
| `rt.div0` | division by zero | divisione per zero |  |
| `rt.expect_bool` | internal error: expected Bool | errore interno: previsto Bool |  |
| `rt.expect_int` | internal error: expected Int | errore interno: previsto Int |  |
| `rt.index` | Index {1} is out of range (length {2}) | L'indice {1} è fuori intervallo (lunghezza {2}) |  |
| `rt.len_str` | len only works on Str | len funziona solo con Str |  |
| `rt.no_key` | Key {1} is not in the Map | La chiave {1} non è nella Map |  |
| `rt.overflow` | integer overflow | overflow di intero |  |
| `rt.pop_empty` | pop is not possible on an empty list | pop non è possibile su una lista vuota |  |
| `rt.prefix` | runtime error [line {1}]: {2} | errore di esecuzione [riga {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | resto di una divisione per zero |  |
| `rt.stack` | Recursion is too deep (stack overflow) | La ricorsione è troppo profonda (overflow dello stack) |  |
| `rt.str_to_float` | The string cannot be converted to Float | La stringa non può essere convertita in Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | La stringa non può essere convertita in Int |  |
| `rt.undefined_fn` | undefined function | funzione non definita |  |
| `rt.undefined_var` | undefined variable | variabile non definita |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap su Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | unwrap non è possibile su None |  |
| `zlib.bad_block` | Invalid block type | Tipo di blocco non valido |  |
| `zlib.bad_distance` | Invalid distance | Distanza non valida |  |
| `zlib.bad_huffman` | Invalid Huffman code | Codice di Huffman non valido |  |
| `zlib.bad_length` | Invalid length | Lunghezza non valida |  |
| `zlib.distance_far` | Distance points before the start of the data | La distanza punta prima dell'inizio dei dati |  |
| `zlib.repeat` | Repeat code without a previous length | Codice di ripetizione senza lunghezza precedente |  |
| `zlib.stored_short` | Truncated stored block | Blocco memorizzato troncato |  |
| `zlib.truncated` | Compressed data is truncated | I dati compressi sono troncati |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | Compilatore GhOGhNOOS |  |
| `cmd.about` | About | Informazioni |  |
| `cmd.ast` | Show Syntax Tree | Mostra albero sintattico |  |
| `cmd.build` | Build Native Executable | Compila eseguibile nativo |  |
| `cmd.change_language` | Change Display Language | Cambia lingua di visualizzazione |  |
| `cmd.clear_terminal` | Clear Terminal | Cancella terminale |  |
| `cmd.close_editor` | Close Editor | Chiudi editor |  |
| `cmd.command_palette` | Command Palette... | Riquadro comandi... |  |
| `cmd.compile` | Compile | Compila |  |
| `cmd.copy` | Copy | Copia |  |
| `cmd.cut` | Cut | Taglia |  |
| `cmd.delete_line` | Delete Line | Elimina riga |  |
| `cmd.exit` | Exit | Esci |  |
| `cmd.explorer` | Explorer | Esplora risorse |  |
| `cmd.find` | Find | Trova |  |
| `cmd.go_to_line` | Go to Line... | Vai alla riga... |  |
| `cmd.install_extension` | Install VS Code Extension | Installa estensione VS Code |  |
| `cmd.language_guide` | Language Guide | Guida al linguaggio |  |
| `cmd.maximize` | Maximize Window | Ingrandisci finestra |  |
| `cmd.move_line_down` | Move Line Down | Sposta riga in basso |  |
| `cmd.move_line_up` | Move Line Up | Sposta riga in alto |  |
| `cmd.new_file` | New File | Nuovo file |  |
| `cmd.new_terminal` | New Terminal | Nuovo terminale |  |
| `cmd.open_folder` | Open Folder... | Apri cartella... |  |
| `cmd.paste` | Paste | Incolla |  |
| `cmd.quick_open` | Go to File... | Vai al file... |  |
| `cmd.redo` | Redo | Ripeti |  |
| `cmd.replace` | Replace | Sostituisci |  |
| `cmd.reset_zoom` | Reset Zoom | Reimposta zoom |  |
| `cmd.run` | Run Program | Esegui programma |  |
| `cmd.run_view` | Run and Build | Esegui e compila |  |
| `cmd.samples` | Sample Code | Codice di esempio |  |
| `cmd.save` | Save | Salva |  |
| `cmd.save_all` | Save All | Salva tutto |  |
| `cmd.search` | Search | Cerca |  |
| `cmd.select_all` | Select All | Seleziona tutto |  |
| `cmd.settings` | Open Settings File | Apri file delle impostazioni |  |
| `cmd.toggle_comment` | Toggle Line Comment | Attiva/disattiva commento riga |  |
| `cmd.toggle_minimap` | Toggle Minimap | Attiva/disattiva minimappa |  |
| `cmd.toggle_panel` | Toggle Panel | Attiva/disattiva pannello |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Attiva/disattiva barra laterale primaria |  |
| `cmd.tokens` | Show Tokens | Mostra token |  |
| `cmd.undo` | Undo | Annulla |  |
| `cmd.zoom_in` | Zoom In | Zoom avanti |  |
| `cmd.zoom_out` | Zoom Out | Zoom indietro |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Apri un file da Esplora risorse o premi Ctrl+N per crearne uno. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Comprimi cartelle in Esplora risorse |  |
| `explorer.refresh` | Refresh Explorer | Aggiorna Esplora risorse |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | Supporto per il linguaggio GhOGhNOOS: evidenziazione della sintassi, frammenti, parentesi e icone dei file. |  |
| `find.none` | No results | Nessun risultato |  |
| `find.of` | {i} of {n} | {i} di {n} |  |
| `find.placeholder` | Find | Trova |  |
| `find.replace_placeholder` | Replace | Sostituisci |  |
| `folder.placeholder` | Type a folder path and press Enter. | Digitare il percorso di una cartella e premere Invio. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Digitare un numero di riga compreso tra 1 e {n}. |  |
| `lang.placeholder` | Select Display Language | Seleziona lingua di visualizzazione |  |
| `menu.edit` | Edit | Modifica |  |
| `menu.file` | File | File |  |
| `menu.go` | Go | Vai |  |
| `menu.help` | Help | Guida |  |
| `menu.run` | Run | Esegui |  |
| `menu.selection` | Selection | Selezione |  |
| `menu.terminal` | Terminal | Terminale |  |
| `menu.view` | View | Visualizza |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS è un linguaggio di programmazione. Questo IDE è scritto interamente in GhOGhNOOS. |  |
| `msg.build_ok` | Executable created: {f} | Eseguibile creato: {f} |  |
| `msg.building` | Building native executable {f}... | Compilazione dell'eseguibile nativo {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | Compilazione completata correttamente. |  |
| `msg.compiling` | Compiling {f}... | Compilazione di {f}... |  |
| `msg.created` | Created {f} | Creato {f} |  |
| `msg.debug` | Debug ({m}): | Debug ({m}): |  |
| `msg.done` | Done. | Fatto. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | Installazione dell'estensione VS Code non riuscita. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | Estensione VS Code installata in {p}. Ricaricare VS Code per usarla. |  |
| `msg.folder_missing` | Folder not found: {f} | Cartella non trovata: {f} |  |
| `msg.language` | Display language: {l} | Lingua di visualizzazione: {l} |  |
| `msg.open_qq` | Open a .gh file first. | Aprire prima un file .gh. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | L'IDE GhOGhNOOS è pronto. |  |
| `msg.run_ok` | Program finished successfully. | Programma terminato correttamente. |  |
| `msg.running` | Running {f}: | Esecuzione di {f}: |  |
| `msg.save_failed` | Could not save {f} | Impossibile salvare {f} |  |
| `msg.saved` | Saved {f} | Salvato {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | I comandi vengono eseguiti nella cartella del progetto (limite di 10 secondi). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | I programmi si fermano automaticamente dopo 10 secondi. |  |
| `palette.placeholder` | Type the name of a command to run. | Digitare il nome di un comando da eseguire. |  |
| `panel.close` | Close Panel | Chiudi pannello |  |
| `panel.messages` | MESSAGES | MESSAGGI |  |
| `panel.output` | OUTPUT | OUTPUT |  |
| `panel.problems` | PROBLEMS | PROBLEMI |  |
| `panel.terminal` | TERMINAL | TERMINALE |  |
| `problems.none` | No problems have been detected in the workspace. | Non sono stati rilevati problemi nell'area di lavoro. |  |
| `quickopen.placeholder` | Search files by name | Cerca file per nome |  |
| `search.none` | No results found. | Nessun risultato trovato. |  |
| `search.placeholder` | Search | Cerca |  |
| `search.results` | Results: {n} (files: {f}) | Risultati: {n} (file: {f}) |  |
| `status.errors` | Errors in program | Errori nel programma |  |
| `status.ln_col` | Ln {l}, Col {c} | Riga {l}, col. {c} |  |
| `status.ready` | Ready | Pronto |  |
| `status.spaces` | Spaces: 4 | Spazi: 4 |  |
| `view.explorer` | EXPLORER | ESPLORA RISORSE |  |
| `view.nothing_built` | Nothing has been built yet. | Non è stato ancora compilato nulla. |  |
| `view.outputs` | BUILD OUTPUTS | OUTPUT DI COMPILAZIONE |  |
| `view.run` | RUN AND BUILD | ESEGUI E COMPILA |  |
| `view.search` | SEARCH | CERCA |  |
