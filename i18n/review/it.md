# Qoqnoos translation review — Italiano (it)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (150)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | errore interno: etichetta non definita |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | L'argomento {1} di «{2}» deve essere {3} ma è {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Funzione «{1}»: numero di argomenti previsto: {2}, fornito: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Impossibile memorizzare un valore {1} in una variabile {2} |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | I tipi degli operandi sono diversi: {1} e {2} (non esiste conversione automatica; usare int() o float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue sono consentiti solo all'interno di un ciclo |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Funzione predefinita «{1}»: numero di argomenti previsto: {2}, fornito: {3} |  |
| `check.comparison` | comparison | confronto |  |
| `check.cond_bool` | The condition must be Bool, not {1} | La condizione deve essere Bool, non {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Il tipo dichiarato {1} non corrisponde al tipo del valore {2} |  |
| `check.dup_fn` | Function «{1}» is defined more than once | La funzione «{1}» è definita più di una volta |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | La variabile globale «{1}» è definita più di una volta |  |
| `check.dup_param` | Parameter «{1}» is repeated | Il parametro «{1}» è ripetuto |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float accetta un argomento Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | I limiti di un intervallo for devono essere Int |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | La variabile «{1}» è immutabile; dichiararla con var |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int accetta un argomento Int/Float/Bool/Str |  |
| `check.len_arg` | len takes exactly one Str argument | len accetta esattamente un argomento Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | La condizione del ciclo deve essere Bool, non {1} |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | La funzione «{1}» deve restituire un valore {2} in tutti i percorsi |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | L'operatore {1} non è definito per il tipo {2} |  |
| `check.print_unit` | A Unit value cannot be printed | Un valore Unit non può essere stampato |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | La variabile «{1}» è già definita in questo ambito |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | Il nome «{1}» è riservato a una funzione predefinita |  |
| `check.return_outside` | return is not allowed outside a function | return non è consentito fuori da una funzione |  |
| `check.return_type` | The function must return {1} but returns {2} | La funzione deve restituire {1} ma restituisce {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str accetta esattamente un argomento (non Unit) |  |
| `check.unary_type` | The operator cannot be used on type {1} | L'operatore non può essere usato con il tipo {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | La funzione «{1}» non è definita |  |
| `check.undefined_var` | Variable «{1}» is not defined | La variabile «{1}» non è definita |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Un valore Unit non può essere memorizzato in una variabile |  |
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
| `lex.persian_kw` | «{1}» is not a keyword; Qoqnoos code is written in English: use «{2}» | «{1}» non è una parola chiave; il codice Qoqnoos si scrive in inglese: usare «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Le tabulazioni non sono consentite; usare gli spazi |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Parentesi non chiusa |  |
| `lex.unknown_char` | Unknown character: '{1}' | Carattere sconosciuto: '{1}' |  |
| `lex.unterminated` | Unterminated string | Stringa non terminata |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | La funzione predefinita «{1}» non è implementata |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Esecuzione di «{1}» non riuscita: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Il programma è stato fermato dopo {1} ms (limite di tempo raggiunto) |  |
| `main.built` | Built: {1} ({2} bytes) | Compilato: {1} ({2} byte) |  |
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
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | lingua dei messaggi: uno dei 30 codici di lingua (predefinito: QQ_LANG o fa) |  |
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
| `parse.expected` | Expected {1} but found {2} | Era previsto {1} ma è stato trovato {2} |  |
| `parse.fn_name` | a function name | un nome di funzione |  |
| `parse.global_name` | a global variable name | un nome di variabile globale |  |
| `parse.indent` | an indented block | un blocco rientrato |  |
| `parse.loop_var` | a loop variable name | un nome di variabile del ciclo |  |
| `parse.newline_after_colon` | a new line after ':' | una nuova riga dopo ':' |  |
| `parse.param_name` | a parameter name | un nome di parametro |  |
| `parse.type_name` | a type name | un nome di tipo |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Il tipo «{1}» non esiste (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | un nome di variabile |  |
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
| `rt.len_str` | len only works on Str | len funziona solo con Str |  |
| `rt.overflow` | integer overflow | overflow di intero |  |
| `rt.prefix` | runtime error [line {1}]: {2} | errore di esecuzione [riga {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | resto di una divisione per zero |  |
| `rt.stack` | Recursion is too deep (stack overflow) | La ricorsione è troppo profonda (overflow dello stack) |  |
| `rt.str_to_float` | The string cannot be converted to Float | La stringa non può essere convertita in Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | La stringa non può essere convertita in Int |  |
| `rt.undefined_fn` | undefined function | funzione non definita |  |
| `rt.undefined_var` | undefined variable | variabile non definita |  |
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
| `app.title` | Qoqnoos Compiler | Compilatore Qoqnoos |  |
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
| `ext.description` | Qoqnoos language support: syntax highlighting, snippets, brackets and file icons. | Supporto per il linguaggio Qoqnoos: evidenziazione della sintassi, frammenti, parentesi e icone dei file. |  |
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
| `msg.about` | Qoqnoos is a programming language. This IDE is written entirely in Qoqnoos. | Qoqnoos è un linguaggio di programmazione. Questo IDE è scritto interamente in Qoqnoos. |  |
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
| `msg.open_qq` | Open a .qq file first. | Aprire prima un file .qq. |  |
| `msg.ready` | Qoqnoos IDE is ready. | L'IDE Qoqnoos è pronto. |  |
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
