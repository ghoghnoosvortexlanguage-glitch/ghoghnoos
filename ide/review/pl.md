# GhOGhNOOS translation review — Polski (pl)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | błąd wewnętrzny: niezdefiniowana etykieta |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | Argument {1} funkcji «{2}» musi być typu {3}, a jest {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Funkcja «{1}»: oczekiwana liczba argumentów: {2}, podana: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Nie można zapisać wartości {1} w zmiennej {2} |  |
| `check.bad_target` | Invalid assignment target | Nieprawidłowy cel przypisania |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Typy operandów się różnią: {1} i {2} (brak automatycznej konwersji; użyj int() lub float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue są dozwolone tylko wewnątrz pętli |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Funkcja wbudowana «{1}»: oczekiwana liczba argumentów: {2}, podana: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | Nie można wywnioskować parametru typu «{1}» z argumentów |  |
| `check.comparison` | comparison | porównanie |  |
| `check.cond_bool` | The condition must be Bool, not {1} | Warunek musi być typu Bool, a nie {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Zadeklarowany typ {1} nie pasuje do typu wartości {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | Argument «{1}» się powtarza |  |
| `check.dup_field` | Field «{1}» is repeated | Pole «{1}» się powtarza |  |
| `check.dup_fn` | Function «{1}» is defined more than once | Funkcja «{1}» jest zdefiniowana więcej niż raz |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | Zmienna globalna «{1}» jest zdefiniowana więcej niż raz |  |
| `check.dup_param` | Parameter «{1}» is repeated | Parametr «{1}» się powtarza |  |
| `check.dup_type` | Type «{1}» is defined more than once | Typ «{1}» jest zdefiniowany więcej niż raz |  |
| `check.dup_variant` | Variant «{1}» is repeated | Wariant «{1}» się powtarza |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | Pusta lista nie ma typu; podaj go, np. let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Pusta Map nie ma typu; podaj go, np. {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float przyjmuje jeden argument Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | Granice zakresu for muszą być typu Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | Pętla for nie może przechodzić po typie {1} |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | Zmienna «{1}» jest niezmienna; zadeklaruj ją za pomocą var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | W implementacji «{1}» dla {2} brakuje metody «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | Metoda «{1}» w implementacji «{2}» nie pasuje do sygnatury trait |  |
| `check.index_type` | The index must be Int, not {1} | Indeks musi być typu Int, a nie {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int przyjmuje jeden argument Int/Float/Bool/Str |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | Typ parametru «{1}» jest nieznany; podaj go, np. (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len przyjmuje dokładnie jeden argument Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | Warunek pętli musi być typu Bool, a nie {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | Klucz Map musi być typu Int, Str lub Bool, a nie {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | Klucz Map musi być typu {1}, a nie {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match nie jest wyczerpujący; nieobsłużone warianty: {1} |  |
| `check.match_type` | match is not possible on type {1} | match nie jest możliwy dla typu {1} |  |
| `check.match_wild` | match on {1} needs a _ arm | match na {1} wymaga gałęzi _ |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | Funkcja «{1}» musi zwracać wartość {2} w każdej ścieżce |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | Elementy listy muszą mieć ten sam typ: {1} i {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» można użyć tylko na zmiennej modyfikowalnej (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | Struct «{1}» nie ma pola o nazwie «{2}» |  |
| `check.no_fields` | Type {1} has no fields | Typ {1} nie ma pól |  |
| `check.no_method` | Type {1} has no method named «{2}» | Typ {1} nie ma metody o nazwie «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | Enum «{1}» nie ma wariantu o nazwie «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | Typ None jest nieznany; podaj go, np. {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» nie jest funkcją i nie można jej wywołać |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | Typ {1} nie implementuje trait «{2}» |  |
| `check.not_indexable` | Type {1} cannot be indexed | Typu {1} nie można indeksować |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | Operator {1} nie jest zdefiniowany dla typu {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | Wzorzec «{1}» nie pasuje do typu {2} |  |
| `check.print_unit` | A Unit value cannot be printed | Nie można wypisać wartości Unit |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | Zmienna «{1}» jest już zdefiniowana w tym zakresie |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | Nazwa «{1}» jest zarezerwowana dla funkcji wbudowanej |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Pełny typ Result jest nieznany; podaj go, np. {1} |  |
| `check.return_outside` | return is not allowed outside a function | return jest niedozwolone poza funkcją |  |
| `check.return_type` | The function must return {1} but returns {2} | Funkcja musi zwracać {1}, ale zwraca {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str przyjmuje dokładnie jeden argument (nie Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? jest dozwolony tylko w funkcji zwracającej Option lub Result |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | Typ błędu ? ({1}) nie pasuje do typu błędu funkcji ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | Nie można użyć ? na typie {1} |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | Typ «{1}»: oczekiwana liczba parametrów typu: {2}, podana: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | Operatora nie można użyć z typem {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | Funkcja «{1}» nie jest zdefiniowana |  |
| `check.undefined_var` | Variable «{1}» is not defined | Zmienna «{1}» nie jest zdefiniowana |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Wartości Unit nie można zapisać w zmiennej |  |
| `check.unknown_trait` | Trait «{1}» is not defined | Trait «{1}» nie jest zdefiniowany |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | Wariant «{1}»: oczekiwana liczba wartości: {2}, podana: {3} |  |
| `err.prefix` | error [line {1}]: {2} | błąd [wiersz {1}]: {2} |  |
| `font.invalid` | Invalid font file | Nieprawidłowy plik czcionki |  |
| `font.missing_table` | The font has no {1} table | Czcionka nie ma tabeli {1} |  |
| `font.no_cmap` | The font has no usable cmap | Czcionka nie ma użytecznej tabeli cmap |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Nie można odczytać czcionki «{1}»: {2} |  |
| `gen.bool_binary` | Bool binary operator | dwuargumentowy operator Bool |  |
| `gen.break_outside` | break outside a loop | break poza pętlą |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | funkcja wbudowana «{1}» (na razie tylko w interpreterze) |  |
| `gen.continue_outside` | continue outside a loop | continue poza pętlą |  |
| `gen.float_fn` | the float function | funkcja float |  |
| `gen.float_type` | the Float type | typ Float |  |
| `gen.fn_missing` | function not found | nie znaleziono funkcji |  |
| `gen.globals` | global variables (interpreter only for now) | zmienne globalne (na razie tylko w interpreterze) |  |
| `gen.int_binary` | Int binary operator | dwuargumentowy operator Int |  |
| `gen.int_conv` | int() on Float and Str | int() na Float i Str |  |
| `gen.internal` | Internal code generator error: {1} | Błąd wewnętrzny generatora kodu: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len na wartości innej niż Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, listy i Map (na razie tylko w interpreterze) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, funkcje anonimowe i \|> (na razie tylko w interpreterze) |  |
| `gen.print_type` | printing this type | wypisywanie tego typu |  |
| `gen.rt_div0` | runtime error: division by zero | błąd wykonania: dzielenie przez zero |  |
| `gen.rt_oom` | runtime error: out of heap memory | błąd wykonania: zabrakło pamięci heap |  |
| `gen.rt_overflow` | runtime error: integer overflow | błąd wykonania: przepełnienie liczby całkowitej |  |
| `gen.str_order` | ordering comparison of strings | porównanie kolejności ciągów |  |
| `gen.str_type` | str() on this type | str() na tym typie |  |
| `gen.unary` | unary operator | operator jednoargumentowy |  |
| `gen.unit_op` | operator on Unit | operator na Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} nie jest jeszcze obsługiwane przez natywny backend (użyj polecenia run) |  |
| `gen.unsupported_word` | unsupported | nieobsługiwane |  |
| `gen.var_missing` | variable not found | nie znaleziono zmiennej |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Nieznana sekwencja ucieczki: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Nieprawidłowa liczba zmiennoprzecinkowa |  |
| `lex.bad_hex` | Invalid hexadecimal number | Nieprawidłowa liczba szesnastkowa |  |
| `lex.bang` | '!' alone is not allowed; use not or != | Samodzielny '!' jest niedozwolony; użyj not lub != |  |
| `lex.dot` | A single '.' is not part of the language yet | Pojedyncza '.' nie należy jeszcze do języka |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Nieoczekiwany nawias zamykający |  |
| `lex.indent` | Indentation does not match any outer level | Wcięcie nie pasuje do żadnego zewnętrznego poziomu |  |
| `lex.int_too_big` | Integer literal is too large | Literał całkowity jest za duży |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Cyfry perskie/arabskie są niedozwolone w kodzie; użyj 0-9 (dozwolone w ciągach) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» nie jest słowem kluczowym; kod GhOGhNOOS pisze się po angielsku: użyj «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Tabulatory są niedozwolone; użyj spacji |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Niezamknięty nawias |  |
| `lex.unknown_char` | Unknown character: '{1}' | Nieznany znak: '{1}' |  |
| `lex.unterminated` | Unterminated string | Niezamknięty ciąg znaków |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | Funkcja wbudowana «{1}» nie jest zaimplementowana |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Nie udało się uruchomić «{1}»: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Program zatrzymano po {1} ms (osiągnięto limit czasu) |  |
| `main.built` | Built: {1} ({2} bytes) | Zbudowano: {1} ({2} bajtów) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | Nie znaleziono modułu «{1}» (plik {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | Moduł «{1}» może zawierać tylko deklaracje (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | błąd: nie podano ścieżki pliku |  |
| `main.ok` | OK: no errors found | OK: nie znaleziono błędów |  |
| `main.options` | Options: | Opcje: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Nie udało się odczytać uprawnień: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Nie udało się ustawić uprawnienia do wykonywania: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Nie można odczytać pliku «{1}»: {2} |  |
| `main.thread` | Could not create a thread | Nie można utworzyć wątku |  |
| `main.u_ast` | show the syntax tree | pokaż drzewo składni |  |
| `main.u_build` | build a native executable (Linux x86-64) | zbuduj natywny plik wykonywalny (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | wypisz funkcje wbudowane |  |
| `main.u_check` | check syntax and types only | sprawdź tylko składnię i typy |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | wypisuj błędy jako error:LINE: komunikat (dla narzędzi i IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | język komunikatów: jeden z 30 kodów języków (domyślnie: QQ_LANG lub fa) |  |
| `main.u_run` | type-check and run with the interpreter | sprawdź typy i uruchom w interpreterze |  |
| `main.u_tokens` | show the tokens | pokaż tokeny |  |
| `main.u_version` | show the version | pokaż wersję |  |
| `main.unknown_cmd` | Unknown command: {1} | Nieznane polecenie: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | Język «{1}» nie jest obsługiwany; języki: {2} |  |
| `main.usage` | Usage: | Użycie: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | Nie udało się zapisać «{1}»: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | błąd [wiersz {1}]: nieprawidłowe wyrażenie: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' po nazwie parametru |  |
| `parse.end_of_line` | end of line | koniec wiersza |  |
| `parse.enum_name` | an enum name | nazwa enum |  |
| `parse.expected` | Expected {1} but found {2} | Oczekiwano {1}, ale znaleziono {2} |  |
| `parse.field_name` | a field name | nazwa pola |  |
| `parse.fn_name` | a function name | nazwa funkcji |  |
| `parse.global_name` | a global variable name | nazwa zmiennej globalnej |  |
| `parse.indent` | an indented block | blok z wcięciem |  |
| `parse.loop_var` | a loop variable name | nazwa zmiennej pętli |  |
| `parse.member_name` | a method or field name | nazwa metody lub pola |  |
| `parse.module_name` | a module name | nazwa modułu |  |
| `parse.newline_after_colon` | a new line after ':' | nowy wiersz po ':' |  |
| `parse.param_name` | a parameter name | nazwa parametru |  |
| `parse.pattern` | a pattern | wzorzec |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | Prawa strona \|> musi być wywołaniem funkcji |  |
| `parse.struct_name` | a struct name | nazwa struct |  |
| `parse.trait_name` | a trait name | nazwa trait |  |
| `parse.type_name` | a type name | nazwa typu |  |
| `parse.type_param_name` | a type parameter name | nazwa parametru typu |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Typ «{1}» nie istnieje (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | nazwa zmiennej |  |
| `parse.variant_name` | a variant name | nazwa wariantu |  |
| `plat.closed` | The display connection was closed | Połączenie z ekranem zostało zamknięte |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Nie udało się połączyć z ekranem {1}: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Nie otwarto jeszcze okna ani płótna (najpierw wywołaj win_open lub canvas_open) |  |
| `plat.no_display` | The DISPLAY variable is not set | Zmienna DISPLAY nie jest ustawiona |  |
| `plat.no_window` | The window is not open | Okno nie jest otwarte |  |
| `plat.refused` | The display refused the connection: {1} | Ekran odrzucił połączenie: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Nie udało się wysłać do ekranu: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | ostrzeżenie: nie udało się otworzyć okna ({1}); kontynuacja z płótnem poza ekranem |  |
| `plat.x11_error` | X11 error code {1} | Kod błędu X11 {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Obcięty fragment PNG |  |
| `png.bad_color` | Unknown PNG color type | Nieznany typ koloru PNG |  |
| `png.bad_data` | Invalid PNG data | Nieprawidłowe dane PNG |  |
| `png.bad_filter` | Invalid PNG filter | Nieprawidłowy filtr PNG |  |
| `png.not_png` | Not a PNG file | To nie jest plik PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Obsługiwany jest tylko 8-bitowy PNG bez przeplotu |  |
| `png.short` | Image data is too short | Dane obrazu są za krótkie |  |
| `rt.bad_conv` | invalid conversion | nieprawidłowa konwersja |  |
| `rt.bad_op` | invalid operator (internal error) | nieprawidłowy operator (błąd wewnętrzny) |  |
| `rt.bad_types` | incompatible types (internal error) | niezgodne typy (błąd wewnętrzny) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | nieprawidłowy operator jednoargumentowy (błąd wewnętrzny) |  |
| `rt.div0` | division by zero | dzielenie przez zero |  |
| `rt.expect_bool` | internal error: expected Bool | błąd wewnętrzny: oczekiwano Bool |  |
| `rt.expect_int` | internal error: expected Int | błąd wewnętrzny: oczekiwano Int |  |
| `rt.index` | Index {1} is out of range (length {2}) | Indeks {1} jest poza zakresem (długość {2}) |  |
| `rt.len_str` | len only works on Str | len działa tylko na Str |  |
| `rt.no_key` | Key {1} is not in the Map | Klucza {1} nie ma w Map |  |
| `rt.overflow` | integer overflow | przepełnienie liczby całkowitej |  |
| `rt.pop_empty` | pop is not possible on an empty list | pop nie jest możliwy na pustej liście |  |
| `rt.prefix` | runtime error [line {1}]: {2} | błąd wykonania [wiersz {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | reszta z dzielenia przez zero |  |
| `rt.stack` | Recursion is too deep (stack overflow) | Rekurencja jest zbyt głęboka (przepełnienie stosu) |  |
| `rt.str_to_float` | The string cannot be converted to Float | Nie można przekonwertować ciągu na Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | Nie można przekonwertować ciągu na Int |  |
| `rt.undefined_fn` | undefined function | niezdefiniowana funkcja |  |
| `rt.undefined_var` | undefined variable | niezdefiniowana zmienna |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap na Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | unwrap nie jest możliwy na None |  |
| `zlib.bad_block` | Invalid block type | Nieprawidłowy typ bloku |  |
| `zlib.bad_distance` | Invalid distance | Nieprawidłowa odległość |  |
| `zlib.bad_huffman` | Invalid Huffman code | Nieprawidłowy kod Huffmana |  |
| `zlib.bad_length` | Invalid length | Nieprawidłowa długość |  |
| `zlib.distance_far` | Distance points before the start of the data | Odległość wskazuje przed początek danych |  |
| `zlib.repeat` | Repeat code without a previous length | Kod powtórzenia bez poprzedniej długości |  |
| `zlib.stored_short` | Truncated stored block | Obcięty blok przechowywany |  |
| `zlib.truncated` | Compressed data is truncated | Skompresowane dane są obcięte |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | Kompilator GhOGhNOOS |  |
| `cmd.about` | About | Informacje |  |
| `cmd.ast` | Show Syntax Tree | Pokaż drzewo składni |  |
| `cmd.build` | Build Native Executable | Zbuduj natywny plik wykonywalny |  |
| `cmd.change_language` | Change Display Language | Zmień język wyświetlania |  |
| `cmd.clear_terminal` | Clear Terminal | Wyczyść terminal |  |
| `cmd.close_editor` | Close Editor | Zamknij edytor |  |
| `cmd.command_palette` | Command Palette... | Paleta poleceń... |  |
| `cmd.compile` | Compile | Kompiluj |  |
| `cmd.copy` | Copy | Kopiuj |  |
| `cmd.cut` | Cut | Wytnij |  |
| `cmd.delete_line` | Delete Line | Usuń wiersz |  |
| `cmd.exit` | Exit | Zakończ |  |
| `cmd.explorer` | Explorer | Eksplorator |  |
| `cmd.find` | Find | Znajdź |  |
| `cmd.go_to_line` | Go to Line... | Przejdź do wiersza... |  |
| `cmd.install_extension` | Install VS Code Extension | Zainstaluj rozszerzenie VS Code |  |
| `cmd.language_guide` | Language Guide | Przewodnik po języku |  |
| `cmd.maximize` | Maximize Window | Maksymalizuj okno |  |
| `cmd.move_line_down` | Move Line Down | Przenieś wiersz w dół |  |
| `cmd.move_line_up` | Move Line Up | Przenieś wiersz w górę |  |
| `cmd.new_file` | New File | Nowy plik |  |
| `cmd.new_terminal` | New Terminal | Nowy terminal |  |
| `cmd.open_folder` | Open Folder... | Otwórz folder... |  |
| `cmd.paste` | Paste | Wklej |  |
| `cmd.quick_open` | Go to File... | Przejdź do pliku... |  |
| `cmd.redo` | Redo | Ponów |  |
| `cmd.replace` | Replace | Zamień |  |
| `cmd.reset_zoom` | Reset Zoom | Resetuj powiększenie |  |
| `cmd.run` | Run Program | Uruchom program |  |
| `cmd.run_view` | Run and Build | Uruchom i zbuduj |  |
| `cmd.samples` | Sample Code | Przykładowy kod |  |
| `cmd.save` | Save | Zapisz |  |
| `cmd.save_all` | Save All | Zapisz wszystko |  |
| `cmd.search` | Search | Wyszukaj |  |
| `cmd.select_all` | Select All | Zaznacz wszystko |  |
| `cmd.settings` | Open Settings File | Otwórz plik ustawień |  |
| `cmd.toggle_comment` | Toggle Line Comment | Przełącz komentarz wiersza |  |
| `cmd.toggle_minimap` | Toggle Minimap | Przełącz minimapę |  |
| `cmd.toggle_panel` | Toggle Panel | Przełącz panel |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Przełącz podstawowy pasek boczny |  |
| `cmd.tokens` | Show Tokens | Pokaż tokeny |  |
| `cmd.undo` | Undo | Cofnij |  |
| `cmd.zoom_in` | Zoom In | Powiększ |  |
| `cmd.zoom_out` | Zoom Out | Pomniejsz |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Otwórz plik z eksploratora lub naciśnij Ctrl+N, aby utworzyć nowy. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Zwiń foldery w eksploratorze |  |
| `explorer.refresh` | Refresh Explorer | Odśwież eksplorator |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | Obsługa języka GhOGhNOOS: wyróżnianie składni, fragmenty kodu, nawiasy i ikony plików. |  |
| `find.none` | No results | Brak wyników |  |
| `find.of` | {i} of {n} | {i} z {n} |  |
| `find.placeholder` | Find | Znajdź |  |
| `find.replace_placeholder` | Replace | Zamień |  |
| `folder.placeholder` | Type a folder path and press Enter. | Wpisz ścieżkę folderu i naciśnij Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Wpisz numer wiersza od 1 do {n}. |  |
| `lang.placeholder` | Select Display Language | Wybierz język wyświetlania |  |
| `menu.edit` | Edit | Edycja |  |
| `menu.file` | File | Plik |  |
| `menu.go` | Go | Przejdź |  |
| `menu.help` | Help | Pomoc |  |
| `menu.run` | Run | Uruchom |  |
| `menu.selection` | Selection | Zaznaczenie |  |
| `menu.terminal` | Terminal | Terminal |  |
| `menu.view` | View | Widok |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS to język programowania. To środowisko zostało w całości napisane w GhOGhNOOS. |  |
| `msg.build_ok` | Executable created: {f} | Utworzono plik wykonywalny: {f} |  |
| `msg.building` | Building native executable {f}... | Budowanie natywnego pliku wykonywalnego {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | Kompilacja zakończona pomyślnie. |  |
| `msg.compiling` | Compiling {f}... | Kompilowanie {f}... |  |
| `msg.created` | Created {f} | Utworzono {f} |  |
| `msg.debug` | Debug ({m}): | Debugowanie ({m}): |  |
| `msg.done` | Done. | Gotowe. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | Nie udało się zainstalować rozszerzenia VS Code. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | Rozszerzenie VS Code zainstalowano w {p}. Załaduj ponownie VS Code, aby go użyć. |  |
| `msg.folder_missing` | Folder not found: {f} | Nie znaleziono folderu: {f} |  |
| `msg.language` | Display language: {l} | Język wyświetlania: {l} |  |
| `msg.open_qq` | Open a .qq file first. | Najpierw otwórz plik .qq. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | Środowisko GhOGhNOOS jest gotowe. |  |
| `msg.run_ok` | Program finished successfully. | Program zakończył się pomyślnie. |  |
| `msg.running` | Running {f}: | Uruchamianie {f}: |  |
| `msg.save_failed` | Could not save {f} | Nie można zapisać {f} |  |
| `msg.saved` | Saved {f} | Zapisano {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Polecenia są uruchamiane w folderze projektu (limit 10 sekund). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Programy zatrzymują się automatycznie po 10 sekundach. |  |
| `palette.placeholder` | Type the name of a command to run. | Wpisz nazwę polecenia do uruchomienia. |  |
| `panel.close` | Close Panel | Zamknij panel |  |
| `panel.messages` | MESSAGES | KOMUNIKATY |  |
| `panel.output` | OUTPUT | DANE WYJŚCIOWE |  |
| `panel.problems` | PROBLEMS | PROBLEMY |  |
| `panel.terminal` | TERMINAL | TERMINAL |  |
| `problems.none` | No problems have been detected in the workspace. | W obszarze roboczym nie wykryto problemów. |  |
| `quickopen.placeholder` | Search files by name | Wyszukaj pliki według nazwy |  |
| `search.none` | No results found. | Nie znaleziono wyników. |  |
| `search.placeholder` | Search | Wyszukaj |  |
| `search.results` | Results: {n} (files: {f}) | Wyniki: {n} (pliki: {f}) |  |
| `status.errors` | Errors in program | Błędy w programie |  |
| `status.ln_col` | Ln {l}, Col {c} | Wiersz {l}, kolumna {c} |  |
| `status.ready` | Ready | Gotowe |  |
| `status.spaces` | Spaces: 4 | Spacje: 4 |  |
| `view.explorer` | EXPLORER | EKSPLORATOR |  |
| `view.nothing_built` | Nothing has been built yet. | Nic jeszcze nie zbudowano. |  |
| `view.outputs` | BUILD OUTPUTS | WYNIKI BUDOWANIA |  |
| `view.run` | RUN AND BUILD | URUCHOM I ZBUDUJ |  |
| `view.search` | SEARCH | WYSZUKAJ |  |
