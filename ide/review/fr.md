# GhOGhNOOS translation review — Français (fr)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | erreur interne : étiquette non définie |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | L'argument {1} de «{2}» doit être {3} mais est {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Fonction «{1}» : nombre d'arguments attendu : {2}, fourni : {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Impossible de stocker une valeur {1} dans une variable {2} |  |
| `check.bad_target` | Invalid assignment target | Cible d'affectation non valide |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Les types des opérandes diffèrent : {1} et {2} (aucune conversion automatique ; utilisez int() ou float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue ne sont autorisés que dans une boucle |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Fonction intégrée «{1}» : nombre d'arguments attendu : {2}, fourni : {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | Impossible de déduire le paramètre de type «{1}» à partir des arguments |  |
| `check.comparison` | comparison | comparaison |  |
| `check.cond_bool` | The condition must be Bool, not {1} | La condition doit être Bool, pas {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Le type déclaré {1} ne correspond pas au type de la valeur {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | L'argument «{1}» est répété |  |
| `check.dup_field` | Field «{1}» is repeated | Le champ «{1}» est répété |  |
| `check.dup_fn` | Function «{1}» is defined more than once | La fonction «{1}» est définie plusieurs fois |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | La variable globale «{1}» est définie plusieurs fois |  |
| `check.dup_param` | Parameter «{1}» is repeated | Le paramètre «{1}» est répété |  |
| `check.dup_type` | Type «{1}» is defined more than once | Le type «{1}» est défini plusieurs fois |  |
| `check.dup_variant` | Variant «{1}» is repeated | La variante «{1}» est répétée |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | Une liste vide n'a pas de type ; indiquez-le, par ex. let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Un Map vide n'a pas de type ; indiquez-le, par ex. {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float prend un argument Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | Les bornes d'une plage for doivent être Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | Une boucle for ne peut pas parcourir le type {1} |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | La variable «{1}» est immuable ; déclarez-la avec var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | Il manque la méthode «{3}» à l'implémentation de «{1}» pour {2} |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | La méthode «{1}» de l'implémentation de «{2}» ne correspond pas à la signature du trait |  |
| `check.index_type` | The index must be Int, not {1} | L'indice doit être Int, pas {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int prend un argument Int/Float/Bool/Str |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | Le type du paramètre «{1}» est inconnu ; indiquez-le, par ex. (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len prend exactement un argument Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | La condition de la boucle doit être Bool, pas {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | La clé d'un Map doit être Int, Str ou Bool, pas {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | La clé du Map doit être {1}, pas {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | Le match n'est pas exhaustif ; variantes non couvertes : {1} |  |
| `check.match_type` | match is not possible on type {1} | match n'est pas possible sur le type {1} |  |
| `check.match_wild` | match on {1} needs a _ arm | Un match sur {1} nécessite une branche _ |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | La fonction «{1}» doit renvoyer une valeur {2} sur tous les chemins |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | Les éléments de la liste doivent avoir le même type : {1} et {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» ne peut être utilisé que sur une variable mutable (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | Le struct «{1}» n'a pas de champ nommé «{2}» |  |
| `check.no_fields` | Type {1} has no fields | Le type {1} n'a pas de champs |  |
| `check.no_method` | Type {1} has no method named «{2}» | Le type {1} n'a pas de méthode nommée «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | L'enum «{1}» n'a pas de variante nommée «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | Le type de None est inconnu ; indiquez-le, par ex. {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» n'est pas une fonction et ne peut pas être appelé |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | Le type {1} n'implémente pas le trait «{2}» |  |
| `check.not_indexable` | Type {1} cannot be indexed | Le type {1} ne peut pas être indexé |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | L'opérateur {1} n'est pas défini pour le type {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | Le motif «{1}» ne correspond pas au type {2} |  |
| `check.print_unit` | A Unit value cannot be printed | Une valeur Unit ne peut pas être affichée |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | La variable «{1}» est déjà définie dans cette portée |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | Le nom «{1}» est réservé à une fonction intégrée |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Le type complet de Result est inconnu ; indiquez-le, par ex. {1} |  |
| `check.return_outside` | return is not allowed outside a function | return n'est pas autorisé hors d'une fonction |  |
| `check.return_type` | The function must return {1} but returns {2} | La fonction doit renvoyer {1} mais renvoie {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str prend exactement un argument (non Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? n'est autorisé que dans une fonction qui renvoie Option ou Result |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | Le type d'erreur de ? ({1}) ne correspond pas à celui de la fonction ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | ? ne peut pas être utilisé avec le type {1} |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | Type «{1}» : nombre de paramètres de type attendu : {2}, fourni : {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | L'opérateur ne peut pas être utilisé avec le type {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | La fonction «{1}» n'est pas définie |  |
| `check.undefined_var` | Variable «{1}» is not defined | La variable «{1}» n'est pas définie |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Une valeur Unit ne peut pas être stockée dans une variable |  |
| `check.unknown_trait` | Trait «{1}» is not defined | Le trait «{1}» n'est pas défini |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | Variante «{1}» : nombre de valeurs attendu : {2}, fourni : {3} |  |
| `err.prefix` | error [line {1}]: {2} | erreur [ligne {1}] : {2} |  |
| `font.invalid` | Invalid font file | Fichier de police non valide |  |
| `font.missing_table` | The font has no {1} table | La police n'a pas de table {1} |  |
| `font.no_cmap` | The font has no usable cmap | La police n'a pas de cmap utilisable |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Impossible de lire la police «{1}» : {2} |  |
| `gen.bool_binary` | Bool binary operator | opérateur binaire Bool |  |
| `gen.break_outside` | break outside a loop | break hors d'une boucle |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | la fonction intégrée «{1}» (interpréteur uniquement pour l'instant) |  |
| `gen.continue_outside` | continue outside a loop | continue hors d'une boucle |  |
| `gen.float_fn` | the float function | la fonction float |  |
| `gen.float_type` | the Float type | le type Float |  |
| `gen.fn_missing` | function not found | fonction introuvable |  |
| `gen.globals` | global variables (interpreter only for now) | les variables globales (interpréteur uniquement pour l'instant) |  |
| `gen.int_binary` | Int binary operator | opérateur binaire Int |  |
| `gen.int_conv` | int() on Float and Str | int() sur Float et Str |  |
| `gen.internal` | Internal code generator error: {1} | Erreur interne du générateur de code : {1} |  |
| `gen.len_non_str` | len on a non-Str value | len sur une valeur non Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, listes et Map (interpréteur uniquement pour l'instant) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, fonctions anonymes et \|> (interpréteur uniquement pour l'instant) |  |
| `gen.print_type` | printing this type | l'affichage de ce type |  |
| `gen.rt_div0` | runtime error: division by zero | erreur d'exécution : division par zéro |  |
| `gen.rt_oom` | runtime error: out of heap memory | erreur d'exécution : mémoire heap épuisée |  |
| `gen.rt_overflow` | runtime error: integer overflow | erreur d'exécution : dépassement d'entier |  |
| `gen.str_order` | ordering comparison of strings | comparaison d'ordre des chaînes |  |
| `gen.str_type` | str() on this type | str() sur ce type |  |
| `gen.unary` | unary operator | opérateur unaire |  |
| `gen.unit_op` | operator on Unit | opérateur sur Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1} : {2} n'est pas encore pris en charge par le backend natif (utilisez la commande run) |  |
| `gen.unsupported_word` | unsupported | non pris en charge |  |
| `gen.var_missing` | variable not found | variable introuvable |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Séquence d'échappement inconnue : \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Nombre à virgule flottante non valide |  |
| `lex.bad_hex` | Invalid hexadecimal number | Nombre hexadécimal non valide |  |
| `lex.bang` | '!' alone is not allowed; use not or != | '!' seul n'est pas autorisé ; utilisez not ou != |  |
| `lex.dot` | A single '.' is not part of the language yet | Un '.' isolé ne fait pas encore partie du langage |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Parenthèse fermante inattendue |  |
| `lex.indent` | Indentation does not match any outer level | L'indentation ne correspond à aucun niveau englobant |  |
| `lex.int_too_big` | Integer literal is too large | Le littéral entier est trop grand |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Les chiffres persans/arabes ne sont pas autorisés dans le code ; utilisez 0-9 (autorisés dans les chaînes) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» n'est pas un mot-clé ; le code GhOGhNOOS s'écrit en anglais : utilisez «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Les tabulations ne sont pas autorisées ; utilisez des espaces |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Parenthèse non fermée |  |
| `lex.unknown_char` | Unknown character: '{1}' | Caractère inconnu : '{1}' |  |
| `lex.unterminated` | Unterminated string | Chaîne non terminée |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | La fonction intégrée «{1}» n'est pas implémentée |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | L'exécution de «{1}» a échoué : {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Le programme a été arrêté après {1} ms (délai atteint) |  |
| `main.built` | Built: {1} ({2} bytes) | Généré : {1} ({2} octets) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | Module «{1}» introuvable (fichier {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | Le module «{1}» ne peut contenir que des déclarations (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | erreur : aucun chemin de fichier fourni |  |
| `main.ok` | OK: no errors found | OK : aucune erreur trouvée |  |
| `main.options` | Options: | Options : |  |
| `main.perm_read` | Reading the permissions failed: {1} | La lecture des autorisations a échoué : {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | La définition de l'autorisation d'exécution a échoué : {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Impossible de lire le fichier «{1}» : {2} |  |
| `main.thread` | Could not create a thread | Impossible de créer un thread |  |
| `main.u_ast` | show the syntax tree | afficher l'arbre syntaxique |  |
| `main.u_build` | build a native executable (Linux x86-64) | générer un exécutable natif (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | lister les fonctions intégrées |  |
| `main.u_check` | check syntax and types only | vérifier uniquement la syntaxe et les types |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | afficher les erreurs sous la forme error:LINE: message (pour les outils et l'IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: GH_LANG or fa) | langue des messages : l'un des 30 codes de langue (par défaut : GH_LANG ou fa) |  |
| `main.u_run` | type-check and run with the interpreter | vérifier les types et exécuter avec l'interpréteur |  |
| `main.u_tokens` | show the tokens | afficher les jetons |  |
| `main.u_version` | show the version | afficher la version |  |
| `main.unknown_cmd` | Unknown command: {1} | Commande inconnue : {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | La langue «{1}» n'est pas prise en charge ; langues : {2} |  |
| `main.usage` | Usage: | Utilisation : |  |
| `main.write_failed` | Writing «{1}» failed: {2} | L'écriture de «{1}» a échoué : {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | erreur [ligne {1}] : expression non valide : {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' après le nom du paramètre |  |
| `parse.end_of_line` | end of line | fin de ligne |  |
| `parse.enum_name` | an enum name | un nom d'enum |  |
| `parse.expected` | Expected {1} but found {2} | {1} attendu, mais {2} trouvé |  |
| `parse.field_name` | a field name | un nom de champ |  |
| `parse.fn_name` | a function name | un nom de fonction |  |
| `parse.global_name` | a global variable name | un nom de variable globale |  |
| `parse.indent` | an indented block | un bloc indenté |  |
| `parse.loop_var` | a loop variable name | un nom de variable de boucle |  |
| `parse.member_name` | a method or field name | un nom de méthode ou de champ |  |
| `parse.module_name` | a module name | un nom de module |  |
| `parse.newline_after_colon` | a new line after ':' | une nouvelle ligne après ':' |  |
| `parse.param_name` | a parameter name | un nom de paramètre |  |
| `parse.pattern` | a pattern | un motif |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | Le côté droit de \|> doit être un appel de fonction |  |
| `parse.struct_name` | a struct name | un nom de struct |  |
| `parse.trait_name` | a trait name | un nom de trait |  |
| `parse.type_name` | a type name | un nom de type |  |
| `parse.type_param_name` | a type parameter name | un nom de paramètre de type |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Le type «{1}» n'existe pas (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | un nom de variable |  |
| `parse.variant_name` | a variant name | un nom de variante |  |
| `plat.closed` | The display connection was closed | La connexion à l'affichage a été fermée |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | La connexion à l'affichage {1} a échoué : {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Aucune fenêtre ni aucun canevas n'est encore ouvert (appelez d'abord win_open ou canvas_open) |  |
| `plat.no_display` | The DISPLAY variable is not set | La variable DISPLAY n'est pas définie |  |
| `plat.no_window` | The window is not open | La fenêtre n'est pas ouverte |  |
| `plat.refused` | The display refused the connection: {1} | L'affichage a refusé la connexion : {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | L'envoi à l'affichage a échoué : {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | avertissement : impossible d'ouvrir une fenêtre ({1}) ; poursuite avec un canevas hors écran |  |
| `plat.x11_error` | X11 error code {1} | Erreur X11 code {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Bloc PNG tronqué |  |
| `png.bad_color` | Unknown PNG color type | Type de couleur PNG inconnu |  |
| `png.bad_data` | Invalid PNG data | Données PNG non valides |  |
| `png.bad_filter` | Invalid PNG filter | Filtre PNG non valide |  |
| `png.not_png` | Not a PNG file | Ce n'est pas un fichier PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Seul le PNG 8 bits non entrelacé est pris en charge |  |
| `png.short` | Image data is too short | Les données de l'image sont trop courtes |  |
| `rt.bad_conv` | invalid conversion | conversion non valide |  |
| `rt.bad_op` | invalid operator (internal error) | opérateur non valide (erreur interne) |  |
| `rt.bad_types` | incompatible types (internal error) | types incompatibles (erreur interne) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | opérateur unaire non valide (erreur interne) |  |
| `rt.div0` | division by zero | division par zéro |  |
| `rt.expect_bool` | internal error: expected Bool | erreur interne : Bool attendu |  |
| `rt.expect_int` | internal error: expected Int | erreur interne : Int attendu |  |
| `rt.index` | Index {1} is out of range (length {2}) | L'indice {1} est hors limites (longueur {2}) |  |
| `rt.len_str` | len only works on Str | len ne fonctionne que sur Str |  |
| `rt.no_key` | Key {1} is not in the Map | La clé {1} n'est pas dans le Map |  |
| `rt.overflow` | integer overflow | dépassement d'entier |  |
| `rt.pop_empty` | pop is not possible on an empty list | pop n'est pas possible sur une liste vide |  |
| `rt.prefix` | runtime error [line {1}]: {2} | erreur d'exécution [ligne {1}] : {2} |  |
| `rt.rem0` | remainder of division by zero | reste d'une division par zéro |  |
| `rt.stack` | Recursion is too deep (stack overflow) | La récursion est trop profonde (dépassement de pile) |  |
| `rt.str_to_float` | The string cannot be converted to Float | La chaîne ne peut pas être convertie en Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | La chaîne ne peut pas être convertie en Int |  |
| `rt.undefined_fn` | undefined function | fonction non définie |  |
| `rt.undefined_var` | undefined variable | variable non définie |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap sur Err : {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | unwrap n'est pas possible sur None |  |
| `zlib.bad_block` | Invalid block type | Type de bloc non valide |  |
| `zlib.bad_distance` | Invalid distance | Distance non valide |  |
| `zlib.bad_huffman` | Invalid Huffman code | Code de Huffman non valide |  |
| `zlib.bad_length` | Invalid length | Longueur non valide |  |
| `zlib.distance_far` | Distance points before the start of the data | La distance pointe avant le début des données |  |
| `zlib.repeat` | Repeat code without a previous length | Code de répétition sans longueur précédente |  |
| `zlib.stored_short` | Truncated stored block | Bloc stocké tronqué |  |
| `zlib.truncated` | Compressed data is truncated | Les données compressées sont tronquées |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | Compilateur GhOGhNOOS |  |
| `cmd.about` | About | À propos |  |
| `cmd.ast` | Show Syntax Tree | Afficher l'arbre syntaxique |  |
| `cmd.build` | Build Native Executable | Générer un exécutable natif |  |
| `cmd.change_language` | Change Display Language | Changer la langue d'affichage |  |
| `cmd.clear_terminal` | Clear Terminal | Effacer le terminal |  |
| `cmd.close_editor` | Close Editor | Fermer l'éditeur |  |
| `cmd.command_palette` | Command Palette... | Palette de commandes... |  |
| `cmd.compile` | Compile | Compiler |  |
| `cmd.copy` | Copy | Copier |  |
| `cmd.cut` | Cut | Couper |  |
| `cmd.delete_line` | Delete Line | Supprimer la ligne |  |
| `cmd.exit` | Exit | Quitter |  |
| `cmd.explorer` | Explorer | Explorateur |  |
| `cmd.find` | Find | Rechercher |  |
| `cmd.go_to_line` | Go to Line... | Atteindre la ligne... |  |
| `cmd.install_extension` | Install VS Code Extension | Installer l'extension VS Code |  |
| `cmd.language_guide` | Language Guide | Guide du langage |  |
| `cmd.maximize` | Maximize Window | Agrandir la fenêtre |  |
| `cmd.move_line_down` | Move Line Down | Déplacer la ligne vers le bas |  |
| `cmd.move_line_up` | Move Line Up | Déplacer la ligne vers le haut |  |
| `cmd.new_file` | New File | Nouveau fichier |  |
| `cmd.new_terminal` | New Terminal | Nouveau terminal |  |
| `cmd.open_folder` | Open Folder... | Ouvrir le dossier... |  |
| `cmd.paste` | Paste | Coller |  |
| `cmd.quick_open` | Go to File... | Atteindre le fichier... |  |
| `cmd.redo` | Redo | Rétablir |  |
| `cmd.replace` | Replace | Remplacer |  |
| `cmd.reset_zoom` | Reset Zoom | Réinitialiser le zoom |  |
| `cmd.run` | Run Program | Exécuter le programme |  |
| `cmd.run_view` | Run and Build | Exécuter et compiler |  |
| `cmd.samples` | Sample Code | Exemples de code |  |
| `cmd.save` | Save | Enregistrer |  |
| `cmd.save_all` | Save All | Enregistrer tout |  |
| `cmd.search` | Search | Rechercher |  |
| `cmd.select_all` | Select All | Tout sélectionner |  |
| `cmd.settings` | Open Settings File | Ouvrir le fichier de paramètres |  |
| `cmd.toggle_comment` | Toggle Line Comment | Activer/désactiver le commentaire de ligne |  |
| `cmd.toggle_minimap` | Toggle Minimap | Afficher/masquer la minimap |  |
| `cmd.toggle_panel` | Toggle Panel | Afficher/masquer le panneau |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Afficher/masquer la barre latérale principale |  |
| `cmd.tokens` | Show Tokens | Afficher les jetons |  |
| `cmd.undo` | Undo | Annuler |  |
| `cmd.zoom_in` | Zoom In | Zoom avant |  |
| `cmd.zoom_out` | Zoom Out | Zoom arrière |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Ouvrez un fichier depuis l'explorateur ou appuyez sur Ctrl+N pour en créer un. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Réduire les dossiers dans l'explorateur |  |
| `explorer.refresh` | Refresh Explorer | Actualiser l'explorateur |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | Prise en charge du langage GhOGhNOOS : coloration syntaxique, extraits, crochets et icônes de fichiers. |  |
| `find.none` | No results | Aucun résultat |  |
| `find.of` | {i} of {n} | {i} sur {n} |  |
| `find.placeholder` | Find | Rechercher |  |
| `find.replace_placeholder` | Replace | Remplacer |  |
| `folder.placeholder` | Type a folder path and press Enter. | Tapez le chemin d'un dossier et appuyez sur Entrée. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Tapez un numéro de ligne entre 1 et {n}. |  |
| `lang.placeholder` | Select Display Language | Sélectionner la langue d'affichage |  |
| `menu.edit` | Edit | Modifier |  |
| `menu.file` | File | Fichier |  |
| `menu.go` | Go | Atteindre |  |
| `menu.help` | Help | Aide |  |
| `menu.run` | Run | Exécuter |  |
| `menu.selection` | Selection | Sélection |  |
| `menu.terminal` | Terminal | Terminal |  |
| `menu.view` | View | Affichage |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS est un langage de programmation. Cet IDE est entièrement écrit en GhOGhNOOS. |  |
| `msg.build_ok` | Executable created: {f} | Exécutable créé : {f} |  |
| `msg.building` | Building native executable {f}... | Génération de l'exécutable natif {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | Compilation terminée avec succès. |  |
| `msg.compiling` | Compiling {f}... | Compilation de {f}... |  |
| `msg.created` | Created {f} | {f} créé |  |
| `msg.debug` | Debug ({m}): | Débogage ({m}) : |  |
| `msg.done` | Done. | Terminé. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | L'installation de l'extension VS Code a échoué. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | Extension VS Code installée dans {p}. Rechargez VS Code pour l'utiliser. |  |
| `msg.folder_missing` | Folder not found: {f} | Dossier introuvable : {f} |  |
| `msg.language` | Display language: {l} | Langue d'affichage : {l} |  |
| `msg.open_qq` | Open a .gh file first. | Ouvrez d'abord un fichier .gh. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | L'IDE GhOGhNOOS est prêt. |  |
| `msg.run_ok` | Program finished successfully. | Le programme s'est terminé avec succès. |  |
| `msg.running` | Running {f}: | Exécution de {f} : |  |
| `msg.save_failed` | Could not save {f} | Impossible d'enregistrer {f} |  |
| `msg.saved` | Saved {f} | {f} enregistré |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Les commandes s'exécutent dans le dossier du projet (limite de 10 secondes). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Les programmes s'arrêtent automatiquement après 10 secondes. |  |
| `palette.placeholder` | Type the name of a command to run. | Tapez le nom d'une commande à exécuter. |  |
| `panel.close` | Close Panel | Fermer le panneau |  |
| `panel.messages` | MESSAGES | MESSAGES |  |
| `panel.output` | OUTPUT | SORTIE |  |
| `panel.problems` | PROBLEMS | PROBLÈMES |  |
| `panel.terminal` | TERMINAL | TERMINAL |  |
| `problems.none` | No problems have been detected in the workspace. | Aucun problème détecté dans l'espace de travail. |  |
| `quickopen.placeholder` | Search files by name | Rechercher des fichiers par nom |  |
| `search.none` | No results found. | Aucun résultat trouvé. |  |
| `search.placeholder` | Search | Rechercher |  |
| `search.results` | Results: {n} (files: {f}) | Résultats : {n} (fichiers : {f}) |  |
| `status.errors` | Errors in program | Erreurs dans le programme |  |
| `status.ln_col` | Ln {l}, Col {c} | Ligne {l}, col. {c} |  |
| `status.ready` | Ready | Prêt |  |
| `status.spaces` | Spaces: 4 | Espaces : 4 |  |
| `view.explorer` | EXPLORER | EXPLORATEUR |  |
| `view.nothing_built` | Nothing has been built yet. | Rien n'a encore été compilé. |  |
| `view.outputs` | BUILD OUTPUTS | SORTIES DE COMPILATION |  |
| `view.run` | RUN AND BUILD | EXÉCUTER ET COMPILER |  |
| `view.search` | SEARCH | RECHERCHER |  |
