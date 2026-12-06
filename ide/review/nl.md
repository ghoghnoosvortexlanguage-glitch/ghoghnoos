# GhOGhNOOS translation review — Nederlands (nl)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | interne fout: niet-gedefinieerd label |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | Argument {1} van «{2}» moet {3} zijn maar is {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Functie «{1}»: verwacht aantal argumenten: {2}, gegeven: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Kan een {1}-waarde niet opslaan in een {2}-variabele |  |
| `check.bad_target` | Invalid assignment target | Ongeldig toewijzingsdoel |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | De operandtypen verschillen: {1} en {2} (er is geen automatische conversie; gebruik int() of float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue zijn alleen toegestaan binnen een lus |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Ingebouwde functie «{1}»: verwacht aantal argumenten: {2}, gegeven: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | Typeparameter «{1}» kan niet uit de argumenten worden afgeleid |  |
| `check.comparison` | comparison | vergelijking |  |
| `check.cond_bool` | The condition must be Bool, not {1} | De voorwaarde moet Bool zijn, niet {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Het gedeclareerde type {1} komt niet overeen met het waardetype {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | Argument «{1}» komt dubbel voor |  |
| `check.dup_field` | Field «{1}» is repeated | Veld «{1}» komt dubbel voor |  |
| `check.dup_fn` | Function «{1}» is defined more than once | Functie «{1}» is meer dan eens gedefinieerd |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | Globale variabele «{1}» is meer dan eens gedefinieerd |  |
| `check.dup_param` | Parameter «{1}» is repeated | Parameter «{1}» komt dubbel voor |  |
| `check.dup_type` | Type «{1}» is defined more than once | Type «{1}» is meer dan eens gedefinieerd |  |
| `check.dup_variant` | Variant «{1}» is repeated | Variant «{1}» komt dubbel voor |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | Een lege lijst heeft geen type; schrijf het, bijv. let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Een lege Map heeft geen type; schrijf het, bijv. {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float neemt één Int/Float/Str-argument |  |
| `check.for_range` | The bounds of a for range must be Int | De grenzen van een for-bereik moeten Int zijn |  |
| `check.for_type` | A for loop cannot iterate over type {1} | Een for-lus kan type {1} niet doorlopen |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | Variabele «{1}» is onveranderlijk; declareer haar met var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | De implementatie van «{1}» voor {2} mist methode «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | Methode «{1}» in de implementatie van «{2}» past niet bij de trait-signatuur |  |
| `check.index_type` | The index must be Int, not {1} | De index moet Int zijn, niet {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int neemt één Int/Float/Bool/Str-argument |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | Het type van parameter «{1}» is onbekend; schrijf het, bijv. (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len neemt precies één Str-argument |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | De lusvoorwaarde moet Bool zijn, niet {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | Een Map-sleutel moet Int, Str of Bool zijn, niet {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | De Map-sleutel moet {1} zijn, niet {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match is niet volledig; deze varianten ontbreken: {1} |  |
| `check.match_type` | match is not possible on type {1} | match is niet mogelijk op type {1} |  |
| `check.match_wild` | match on {1} needs a _ arm | match op {1} heeft een _-tak nodig |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | Functie «{1}» moet op elk pad een {2}-waarde teruggeven |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | Lijstelementen moeten hetzelfde type hebben: {1} en {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» kan alleen op een wijzigbare variabele (var) worden gebruikt |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | Struct «{1}» heeft geen veld met de naam «{2}» |  |
| `check.no_fields` | Type {1} has no fields | Type {1} heeft geen velden |  |
| `check.no_method` | Type {1} has no method named «{2}» | Type {1} heeft geen methode met de naam «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | Enum «{1}» heeft geen variant met de naam «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | Het type van None is onbekend; schrijf het, bijv. {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» is geen functie en kan niet worden aangeroepen |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | Type {1} implementeert trait «{2}» niet |  |
| `check.not_indexable` | Type {1} cannot be indexed | Type {1} kan niet worden geïndexeerd |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | Operator {1} is niet gedefinieerd voor type {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | Patroon «{1}» past niet bij type {2} |  |
| `check.print_unit` | A Unit value cannot be printed | Een Unit-waarde kan niet worden afgedrukt |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | Variabele «{1}» is al gedefinieerd in dit bereik |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | De naam «{1}» is gereserveerd voor een ingebouwde functie |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Het volledige Result-type is onbekend; schrijf het, bijv. {1} |  |
| `check.return_outside` | return is not allowed outside a function | return is niet toegestaan buiten een functie |  |
| `check.return_type` | The function must return {1} but returns {2} | De functie moet {1} teruggeven maar geeft {2} terug |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str neemt precies één argument (geen Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? is alleen toegestaan in een functie die Option of Result teruggeeft |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | Het fouttype van ? ({1}) komt niet overeen met dat van de functie ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | ? kan niet op type {1} worden gebruikt |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | Type «{1}»: verwacht aantal typeparameters: {2}, gegeven: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | De operator kan niet op type {1} worden gebruikt |  |
| `check.undefined_fn` | Function «{1}» is not defined | Functie «{1}» is niet gedefinieerd |  |
| `check.undefined_var` | Variable «{1}» is not defined | Variabele «{1}» is niet gedefinieerd |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Een Unit-waarde kan niet in een variabele worden opgeslagen |  |
| `check.unknown_trait` | Trait «{1}» is not defined | Trait «{1}» is niet gedefinieerd |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | Variant «{1}»: verwacht aantal waarden: {2}, gegeven: {3} |  |
| `err.prefix` | error [line {1}]: {2} | fout [regel {1}]: {2} |  |
| `font.invalid` | Invalid font file | Ongeldig lettertypebestand |  |
| `font.missing_table` | The font has no {1} table | Het lettertype heeft geen {1}-tabel |  |
| `font.no_cmap` | The font has no usable cmap | Het lettertype heeft geen bruikbare cmap |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Kan lettertype «{1}» niet lezen: {2} |  |
| `gen.bool_binary` | Bool binary operator | binaire Bool-operator |  |
| `gen.break_outside` | break outside a loop | break buiten een lus |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | ingebouwde functie «{1}» (voorlopig alleen in de interpreter) |  |
| `gen.continue_outside` | continue outside a loop | continue buiten een lus |  |
| `gen.float_fn` | the float function | de functie float |  |
| `gen.float_type` | the Float type | het type Float |  |
| `gen.fn_missing` | function not found | functie niet gevonden |  |
| `gen.globals` | global variables (interpreter only for now) | globale variabelen (voorlopig alleen in de interpreter) |  |
| `gen.int_binary` | Int binary operator | binaire Int-operator |  |
| `gen.int_conv` | int() on Float and Str | int() op Float en Str |  |
| `gen.internal` | Internal code generator error: {1} | Interne fout in de codegenerator: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len op een waarde die geen Str is |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, lijsten en Map (voorlopig alleen in de interpreter) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, anonieme functies en \|> (voorlopig alleen in de interpreter) |  |
| `gen.print_type` | printing this type | het afdrukken van dit type |  |
| `gen.rt_div0` | runtime error: division by zero | uitvoeringsfout: deling door nul |  |
| `gen.rt_oom` | runtime error: out of heap memory | uitvoeringsfout: heap-geheugen is op |  |
| `gen.rt_overflow` | runtime error: integer overflow | uitvoeringsfout: overloop van geheel getal |  |
| `gen.str_order` | ordering comparison of strings | volgordevergelijking van tekenreeksen |  |
| `gen.str_type` | str() on this type | str() op dit type |  |
| `gen.unary` | unary operator | unaire operator |  |
| `gen.unit_op` | operator on Unit | operator op Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} wordt nog niet ondersteund door de native backend (gebruik de opdracht run) |  |
| `gen.unsupported_word` | unsupported | niet ondersteund |  |
| `gen.var_missing` | variable not found | variabele niet gevonden |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Onbekende escapereeks: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Ongeldig drijvendekommagetal |  |
| `lex.bad_hex` | Invalid hexadecimal number | Ongeldig hexadecimaal getal |  |
| `lex.bang` | '!' alone is not allowed; use not or != | '!' alleen is niet toegestaan; gebruik not of != |  |
| `lex.dot` | A single '.' is not part of the language yet | Een losse '.' hoort nog niet bij de taal |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Onverwacht sluithaakje |  |
| `lex.indent` | Indentation does not match any outer level | De inspringing komt met geen enkel buitenniveau overeen |  |
| `lex.int_too_big` | Integer literal is too large | De gehele-getalconstante is te groot |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Perzische/Arabische cijfers zijn niet toegestaan in code; gebruik 0-9 (toegestaan in tekenreeksen) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» is geen trefwoord; GhOGhNOOS-code wordt in het Engels geschreven: gebruik «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Tabs zijn niet toegestaan; gebruik spaties |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Niet-gesloten haakje |  |
| `lex.unknown_char` | Unknown character: '{1}' | Onbekend teken: '{1}' |  |
| `lex.unterminated` | Unterminated string | Niet-afgesloten tekenreeks |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | Ingebouwde functie «{1}» is niet geïmplementeerd |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Uitvoeren van «{1}» is mislukt: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Het programma is na {1} ms gestopt (tijdslimiet bereikt) |  |
| `main.built` | Built: {1} ({2} bytes) | Gebouwd: {1} ({2} bytes) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | Module «{1}» niet gevonden (bestand {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | Module «{1}» mag alleen declaraties bevatten (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | fout: geen bestandspad opgegeven |  |
| `main.ok` | OK: no errors found | OK: geen fouten gevonden |  |
| `main.options` | Options: | Opties: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Lezen van de machtigingen is mislukt: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Instellen van de uitvoermachtiging is mislukt: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Kan bestand «{1}» niet lezen: {2} |  |
| `main.thread` | Could not create a thread | Kan geen thread maken |  |
| `main.u_ast` | show the syntax tree | de syntaxisboom tonen |  |
| `main.u_build` | build a native executable (Linux x86-64) | een native uitvoerbaar bestand bouwen (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | de ingebouwde functies weergeven |  |
| `main.u_check` | check syntax and types only | alleen syntaxis en typen controleren |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | fouten tonen als error:LINE: melding (voor hulpmiddelen en de IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: GH_LANG or fa) | taal van de meldingen: een van de 30 taalcodes (standaard: GH_LANG of fa) |  |
| `main.u_run` | type-check and run with the interpreter | typen controleren en uitvoeren met de interpreter |  |
| `main.u_tokens` | show the tokens | de tokens tonen |  |
| `main.u_version` | show the version | de versie tonen |  |
| `main.unknown_cmd` | Unknown command: {1} | Onbekende opdracht: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | Taal «{1}» wordt niet ondersteund; talen: {2} |  |
| `main.usage` | Usage: | Gebruik: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | Schrijven van «{1}» is mislukt: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | fout [regel {1}]: ongeldige expressie: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' na de parameternaam |  |
| `parse.end_of_line` | end of line | einde van de regel |  |
| `parse.enum_name` | an enum name | een enum-naam |  |
| `parse.expected` | Expected {1} but found {2} | {1} verwacht maar {2} gevonden |  |
| `parse.field_name` | a field name | een veldnaam |  |
| `parse.fn_name` | a function name | een functienaam |  |
| `parse.global_name` | a global variable name | een naam voor een globale variabele |  |
| `parse.indent` | an indented block | een ingesprongen blok |  |
| `parse.loop_var` | a loop variable name | een naam voor de lusvariabele |  |
| `parse.member_name` | a method or field name | een methode- of veldnaam |  |
| `parse.module_name` | a module name | een modulenaam |  |
| `parse.newline_after_colon` | a new line after ':' | een nieuwe regel na ':' |  |
| `parse.param_name` | a parameter name | een parameternaam |  |
| `parse.pattern` | a pattern | een patroon |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | De rechterkant van \|> moet een functieaanroep zijn |  |
| `parse.struct_name` | a struct name | een struct-naam |  |
| `parse.trait_name` | a trait name | een traitnaam |  |
| `parse.type_name` | a type name | een typenaam |  |
| `parse.type_param_name` | a type parameter name | een typeparameternaam |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Type «{1}» bestaat niet (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | een variabelenaam |  |
| `parse.variant_name` | a variant name | een variantnaam |  |
| `plat.closed` | The display connection was closed | De verbinding met het beeldscherm is gesloten |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Verbinden met beeldscherm {1} is mislukt: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Er is nog geen venster of canvas geopend (roep eerst win_open of canvas_open aan) |  |
| `plat.no_display` | The DISPLAY variable is not set | De variabele DISPLAY is niet ingesteld |  |
| `plat.no_window` | The window is not open | Het venster is niet geopend |  |
| `plat.refused` | The display refused the connection: {1} | Het beeldscherm heeft de verbinding geweigerd: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Verzenden naar het beeldscherm is mislukt: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | waarschuwing: kan geen venster openen ({1}); doorgaan met een canvas buiten beeld |  |
| `plat.x11_error` | X11 error code {1} | X11-foutcode {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Afgekapt PNG-blok |  |
| `png.bad_color` | Unknown PNG color type | Onbekend PNG-kleurtype |  |
| `png.bad_data` | Invalid PNG data | Ongeldige PNG-gegevens |  |
| `png.bad_filter` | Invalid PNG filter | Ongeldig PNG-filter |  |
| `png.not_png` | Not a PNG file | Geen PNG-bestand |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Alleen 8-bits PNG zonder interlacing wordt ondersteund |  |
| `png.short` | Image data is too short | De afbeeldingsgegevens zijn te kort |  |
| `rt.bad_conv` | invalid conversion | ongeldige conversie |  |
| `rt.bad_op` | invalid operator (internal error) | ongeldige operator (interne fout) |  |
| `rt.bad_types` | incompatible types (internal error) | incompatibele typen (interne fout) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | ongeldige unaire operator (interne fout) |  |
| `rt.div0` | division by zero | deling door nul |  |
| `rt.expect_bool` | internal error: expected Bool | interne fout: Bool verwacht |  |
| `rt.expect_int` | internal error: expected Int | interne fout: Int verwacht |  |
| `rt.index` | Index {1} is out of range (length {2}) | Index {1} valt buiten het bereik (lengte {2}) |  |
| `rt.len_str` | len only works on Str | len werkt alleen op Str |  |
| `rt.no_key` | Key {1} is not in the Map | Sleutel {1} staat niet in de Map |  |
| `rt.overflow` | integer overflow | overloop van geheel getal |  |
| `rt.pop_empty` | pop is not possible on an empty list | pop is niet mogelijk op een lege lijst |  |
| `rt.prefix` | runtime error [line {1}]: {2} | uitvoeringsfout [regel {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | rest van deling door nul |  |
| `rt.stack` | Recursion is too deep (stack overflow) | De recursie is te diep (stack-overloop) |  |
| `rt.str_to_float` | The string cannot be converted to Float | De tekenreeks kan niet naar Float worden omgezet |  |
| `rt.str_to_int` | The string cannot be converted to Int | De tekenreeks kan niet naar Int worden omgezet |  |
| `rt.undefined_fn` | undefined function | niet-gedefinieerde functie |  |
| `rt.undefined_var` | undefined variable | niet-gedefinieerde variabele |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap op Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | unwrap is niet mogelijk op None |  |
| `zlib.bad_block` | Invalid block type | Ongeldig bloktype |  |
| `zlib.bad_distance` | Invalid distance | Ongeldige afstand |  |
| `zlib.bad_huffman` | Invalid Huffman code | Ongeldige Huffman-code |  |
| `zlib.bad_length` | Invalid length | Ongeldige lengte |  |
| `zlib.distance_far` | Distance points before the start of the data | De afstand wijst naar vóór het begin van de gegevens |  |
| `zlib.repeat` | Repeat code without a previous length | Herhaalcode zonder vorige lengte |  |
| `zlib.stored_short` | Truncated stored block | Afgekapt opgeslagen blok |  |
| `zlib.truncated` | Compressed data is truncated | De gecomprimeerde gegevens zijn afgekapt |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | GhOGhNOOS-compiler |  |
| `cmd.about` | About | Info |  |
| `cmd.ast` | Show Syntax Tree | Syntaxisboom weergeven |  |
| `cmd.build` | Build Native Executable | Native uitvoerbaar bestand bouwen |  |
| `cmd.change_language` | Change Display Language | Weergavetaal wijzigen |  |
| `cmd.clear_terminal` | Clear Terminal | Terminal wissen |  |
| `cmd.close_editor` | Close Editor | Editor sluiten |  |
| `cmd.command_palette` | Command Palette... | Opdrachtpalet... |  |
| `cmd.compile` | Compile | Compileren |  |
| `cmd.copy` | Copy | Kopiëren |  |
| `cmd.cut` | Cut | Knippen |  |
| `cmd.delete_line` | Delete Line | Regel verwijderen |  |
| `cmd.exit` | Exit | Afsluiten |  |
| `cmd.explorer` | Explorer | Verkenner |  |
| `cmd.find` | Find | Zoeken |  |
| `cmd.go_to_line` | Go to Line... | Ga naar regel... |  |
| `cmd.install_extension` | Install VS Code Extension | VS Code-extensie installeren |  |
| `cmd.language_guide` | Language Guide | Taalgids |  |
| `cmd.maximize` | Maximize Window | Venster maximaliseren |  |
| `cmd.move_line_down` | Move Line Down | Regel omlaag verplaatsen |  |
| `cmd.move_line_up` | Move Line Up | Regel omhoog verplaatsen |  |
| `cmd.new_file` | New File | Nieuw bestand |  |
| `cmd.new_terminal` | New Terminal | Nieuwe terminal |  |
| `cmd.open_folder` | Open Folder... | Map openen... |  |
| `cmd.paste` | Paste | Plakken |  |
| `cmd.quick_open` | Go to File... | Ga naar bestand... |  |
| `cmd.redo` | Redo | Opnieuw |  |
| `cmd.replace` | Replace | Vervangen |  |
| `cmd.reset_zoom` | Reset Zoom | Zoom opnieuw instellen |  |
| `cmd.run` | Run Program | Programma uitvoeren |  |
| `cmd.run_view` | Run and Build | Uitvoeren en bouwen |  |
| `cmd.samples` | Sample Code | Voorbeeldcode |  |
| `cmd.save` | Save | Opslaan |  |
| `cmd.save_all` | Save All | Alles opslaan |  |
| `cmd.search` | Search | Zoeken |  |
| `cmd.select_all` | Select All | Alles selecteren |  |
| `cmd.settings` | Open Settings File | Instellingenbestand openen |  |
| `cmd.toggle_comment` | Toggle Line Comment | Regelcommentaar in-/uitschakelen |  |
| `cmd.toggle_minimap` | Toggle Minimap | Minimap in-/uitschakelen |  |
| `cmd.toggle_panel` | Toggle Panel | Paneel in-/uitschakelen |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Primaire zijbalk in-/uitschakelen |  |
| `cmd.tokens` | Show Tokens | Tokens weergeven |  |
| `cmd.undo` | Undo | Ongedaan maken |  |
| `cmd.zoom_in` | Zoom In | Inzoomen |  |
| `cmd.zoom_out` | Zoom Out | Uitzoomen |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Open een bestand vanuit de verkenner of druk op Ctrl+N om er een te maken. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Mappen in verkenner samenvouwen |  |
| `explorer.refresh` | Refresh Explorer | Verkenner vernieuwen |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | Ondersteuning voor de taal GhOGhNOOS: syntaxismarkering, fragmenten, haakjes en bestandspictogrammen. |  |
| `find.none` | No results | Geen resultaten |  |
| `find.of` | {i} of {n} | {i} van {n} |  |
| `find.placeholder` | Find | Zoeken |  |
| `find.replace_placeholder` | Replace | Vervangen |  |
| `folder.placeholder` | Type a folder path and press Enter. | Typ een mappad en druk op Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Typ een regelnummer tussen 1 en {n}. |  |
| `lang.placeholder` | Select Display Language | Weergavetaal selecteren |  |
| `menu.edit` | Edit | Bewerken |  |
| `menu.file` | File | Bestand |  |
| `menu.go` | Go | Ga naar |  |
| `menu.help` | Help | Help |  |
| `menu.run` | Run | Uitvoeren |  |
| `menu.selection` | Selection | Selectie |  |
| `menu.terminal` | Terminal | Terminal |  |
| `menu.view` | View | Beeld |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS is een programmeertaal. Deze IDE is volledig in GhOGhNOOS geschreven. |  |
| `msg.build_ok` | Executable created: {f} | Uitvoerbaar bestand gemaakt: {f} |  |
| `msg.building` | Building native executable {f}... | Native uitvoerbaar bestand {f} wordt gebouwd... |  |
| `msg.compile_ok` | Compilation finished successfully. | Compilatie geslaagd. |  |
| `msg.compiling` | Compiling {f}... | {f} wordt gecompileerd... |  |
| `msg.created` | Created {f} | {f} gemaakt |  |
| `msg.debug` | Debug ({m}): | Foutopsporing ({m}): |  |
| `msg.done` | Done. | Klaar. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | Installeren van de VS Code-extensie is mislukt. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | VS Code-extensie geïnstalleerd in {p}. Laad VS Code opnieuw om deze te gebruiken. |  |
| `msg.folder_missing` | Folder not found: {f} | Map niet gevonden: {f} |  |
| `msg.language` | Display language: {l} | Weergavetaal: {l} |  |
| `msg.open_qq` | Open a .gh file first. | Open eerst een .gh-bestand. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | GhOGhNOOS IDE is gereed. |  |
| `msg.run_ok` | Program finished successfully. | Programma is geslaagd beëindigd. |  |
| `msg.running` | Running {f}: | {f} wordt uitgevoerd: |  |
| `msg.save_failed` | Could not save {f} | Kan {f} niet opslaan |  |
| `msg.saved` | Saved {f} | {f} opgeslagen |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Opdrachten worden uitgevoerd in de projectmap (limiet van 10 seconden). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Programma's stoppen automatisch na 10 seconden. |  |
| `palette.placeholder` | Type the name of a command to run. | Typ de naam van een opdracht om uit te voeren. |  |
| `panel.close` | Close Panel | Paneel sluiten |  |
| `panel.messages` | MESSAGES | BERICHTEN |  |
| `panel.output` | OUTPUT | UITVOER |  |
| `panel.problems` | PROBLEMS | PROBLEMEN |  |
| `panel.terminal` | TERMINAL | TERMINAL |  |
| `problems.none` | No problems have been detected in the workspace. | Er zijn geen problemen gevonden in de werkruimte. |  |
| `quickopen.placeholder` | Search files by name | Bestanden zoeken op naam |  |
| `search.none` | No results found. | Geen resultaten gevonden. |  |
| `search.placeholder` | Search | Zoeken |  |
| `search.results` | Results: {n} (files: {f}) | Resultaten: {n} (bestanden: {f}) |  |
| `status.errors` | Errors in program | Fouten in programma |  |
| `status.ln_col` | Ln {l}, Col {c} | Regel {l}, kol {c} |  |
| `status.ready` | Ready | Gereed |  |
| `status.spaces` | Spaces: 4 | Spaties: 4 |  |
| `view.explorer` | EXPLORER | VERKENNER |  |
| `view.nothing_built` | Nothing has been built yet. | Er is nog niets gebouwd. |  |
| `view.outputs` | BUILD OUTPUTS | BUILDUITVOER |  |
| `view.run` | RUN AND BUILD | UITVOEREN EN BOUWEN |  |
| `view.search` | SEARCH | ZOEKEN |  |
