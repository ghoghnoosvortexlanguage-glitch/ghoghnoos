# GhOGhNOOS translation review — Українська (uk)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | внутрішня помилка: невизначена мітка |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | Аргумент {1} функції «{2}» має бути {3}, а є {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Функція «{1}»: очікувана кількість аргументів: {2}, передано: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Не можна зберегти значення {1} у змінній {2} |  |
| `check.bad_target` | Invalid assignment target | Недійсна ціль присвоєння |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Типи операндів різні: {1} і {2} (автоматичного перетворення немає; використовуйте int() або float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue дозволені лише всередині циклу |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Вбудована функція «{1}»: очікувана кількість аргументів: {2}, передано: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | Параметр типу «{1}» не можна вивести з аргументів |  |
| `check.comparison` | comparison | порівняння |  |
| `check.cond_bool` | The condition must be Bool, not {1} | Умова має бути типу Bool, а не {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Оголошений тип {1} не відповідає типу значення {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | Аргумент «{1}» повторюється |  |
| `check.dup_field` | Field «{1}» is repeated | Поле «{1}» повторюється |  |
| `check.dup_fn` | Function «{1}» is defined more than once | Функцію «{1}» визначено більше одного разу |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | Глобальну змінну «{1}» визначено більше одного разу |  |
| `check.dup_param` | Parameter «{1}» is repeated | Параметр «{1}» повторюється |  |
| `check.dup_type` | Type «{1}» is defined more than once | Тип «{1}» визначено більше одного разу |  |
| `check.dup_variant` | Variant «{1}» is repeated | Варіант «{1}» повторюється |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | Порожній список не має типу; вкажіть його, наприклад let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Порожня Map не має типу; вкажіть його, наприклад {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float приймає один аргумент Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | Межі діапазону for мають бути типу Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | Цикл for не може перебирати тип {1} |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | Змінна «{1}» незмінна; оголосіть її через var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | У реалізації «{1}» для {2} немає методу «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | Метод «{1}» у реалізації «{2}» не відповідає сигнатурі trait |  |
| `check.index_type` | The index must be Int, not {1} | Індекс має бути типу Int, а не {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int приймає один аргумент Int/Float/Bool/Str |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | Тип параметра «{1}» невідомий; вкажіть його, наприклад (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len приймає рівно один аргумент Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | Умова циклу має бути типу Bool, а не {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | Ключ Map має бути типу Int, Str або Bool, а не {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | Ключ Map має бути типу {1}, а не {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match неповний; не охоплено варіанти: {1} |  |
| `check.match_type` | match is not possible on type {1} | match неможливий для типу {1} |  |
| `check.match_wild` | match on {1} needs a _ arm | match за {1} потребує гілки _ |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | Функція «{1}» має повертати значення {2} на всіх шляхах |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | Елементи списку мають бути одного типу: {1} і {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» можна використовувати лише зі змінною, що змінюється (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | У struct «{1}» немає поля «{2}» |  |
| `check.no_fields` | Type {1} has no fields | Тип {1} не має полів |  |
| `check.no_method` | Type {1} has no method named «{2}» | Тип {1} не має методу «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | В enum «{1}» немає варіанта «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | Тип None невідомий; вкажіть його, наприклад {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» не є функцією, і її не можна викликати |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | Тип {1} не реалізує trait «{2}» |  |
| `check.not_indexable` | Type {1} cannot be indexed | Тип {1} не підтримує індексацію |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | Оператор {1} не визначено для типу {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | Шаблон «{1}» не відповідає типу {2} |  |
| `check.print_unit` | A Unit value cannot be printed | Значення Unit не можна вивести |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | Змінну «{1}» вже визначено в цій області |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | Назву «{1}» зарезервовано для вбудованої функції |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Повний тип Result невідомий; вкажіть його, наприклад {1} |  |
| `check.return_outside` | return is not allowed outside a function | return не дозволено поза функцією |  |
| `check.return_type` | The function must return {1} but returns {2} | Функція має повертати {1}, але повертає {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str приймає рівно один аргумент (не Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? дозволено лише у функції, що повертає Option або Result |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | Тип помилки ? ({1}) не відповідає типу помилки функції ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | ? не можна застосувати до типу {1} |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | Тип «{1}»: очікувана кількість параметрів типу: {2}, передано: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | Оператор не можна застосувати до типу {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | Функцію «{1}» не визначено |  |
| `check.undefined_var` | Variable «{1}» is not defined | Змінну «{1}» не визначено |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Значення Unit не можна зберегти у змінній |  |
| `check.unknown_trait` | Trait «{1}» is not defined | trait «{1}» не визначено |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | Варіант «{1}»: очікувана кількість значень: {2}, передано: {3} |  |
| `err.prefix` | error [line {1}]: {2} | помилка [рядок {1}]: {2} |  |
| `font.invalid` | Invalid font file | Недійсний файл шрифту |  |
| `font.missing_table` | The font has no {1} table | У шрифті немає таблиці {1} |  |
| `font.no_cmap` | The font has no usable cmap | У шрифті немає придатної cmap |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Не вдалося прочитати шрифт «{1}»: {2} |  |
| `gen.bool_binary` | Bool binary operator | бінарний оператор Bool |  |
| `gen.break_outside` | break outside a loop | break поза циклом |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | вбудована функція «{1}» (поки лише в інтерпретаторі) |  |
| `gen.continue_outside` | continue outside a loop | continue поза циклом |  |
| `gen.float_fn` | the float function | функція float |  |
| `gen.float_type` | the Float type | тип Float |  |
| `gen.fn_missing` | function not found | функцію не знайдено |  |
| `gen.globals` | global variables (interpreter only for now) | глобальні змінні (поки лише в інтерпретаторі) |  |
| `gen.int_binary` | Int binary operator | бінарний оператор Int |  |
| `gen.int_conv` | int() on Float and Str | int() для Float і Str |  |
| `gen.internal` | Internal code generator error: {1} | Внутрішня помилка генератора коду: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len для значення не типу Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, списки та Map (поки лише в інтерпретаторі) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, анонімні функції та \|> (поки лише в інтерпретаторі) |  |
| `gen.print_type` | printing this type | виведення цього типу |  |
| `gen.rt_div0` | runtime error: division by zero | помилка виконання: ділення на нуль |  |
| `gen.rt_oom` | runtime error: out of heap memory | помилка виконання: закінчилася пам'ять heap |  |
| `gen.rt_overflow` | runtime error: integer overflow | помилка виконання: переповнення цілого числа |  |
| `gen.str_order` | ordering comparison of strings | порівняння рядків за порядком |  |
| `gen.str_type` | str() on this type | str() для цього типу |  |
| `gen.unary` | unary operator | унарний оператор |  |
| `gen.unit_op` | operator on Unit | оператор над Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} ще не підтримується нативним бекендом (використовуйте команду run) |  |
| `gen.unsupported_word` | unsupported | не підтримується |  |
| `gen.var_missing` | variable not found | змінну не знайдено |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Невідома escape-послідовність: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Недійсне число з рухомою комою |  |
| `lex.bad_hex` | Invalid hexadecimal number | Недійсне шістнадцяткове число |  |
| `lex.bang` | '!' alone is not allowed; use not or != | Окремий '!' не дозволений; використовуйте not або != |  |
| `lex.dot` | A single '.' is not part of the language yet | Окрема '.' ще не є частиною мови |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Неочікувана закривна дужка |  |
| `lex.indent` | Indentation does not match any outer level | Відступ не відповідає жодному зовнішньому рівню |  |
| `lex.int_too_big` | Integer literal is too large | Цілочисловий літерал завеликий |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Перські/арабські цифри в коді не дозволені; використовуйте 0-9 (у рядках можна) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» не є ключовим словом; код GhOGhNOOS пишеться англійською: використовуйте «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Табуляція не дозволена; використовуйте пробіли |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Незакрита дужка |  |
| `lex.unknown_char` | Unknown character: '{1}' | Невідомий символ: '{1}' |  |
| `lex.unterminated` | Unterminated string | Незакритий рядок |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | Вбудовану функцію «{1}» не реалізовано |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Не вдалося запустити «{1}»: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Програму зупинено через {1} мс (досягнуто ліміту часу) |  |
| `main.built` | Built: {1} ({2} bytes) | Зібрано: {1} ({2} байтів) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | Модуль «{1}» не знайдено (файл {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | Модуль «{1}» може містити лише оголошення (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | помилка: не вказано шлях до файлу |  |
| `main.ok` | OK: no errors found | OK: помилок не знайдено |  |
| `main.options` | Options: | Параметри: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Не вдалося прочитати дозволи: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Не вдалося встановити дозвіл на виконання: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Не вдається прочитати файл «{1}»: {2} |  |
| `main.thread` | Could not create a thread | Не вдалося створити потік |  |
| `main.u_ast` | show the syntax tree | показати синтаксичне дерево |  |
| `main.u_build` | build a native executable (Linux x86-64) | зібрати виконуваний файл (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | перелічити вбудовані функції |  |
| `main.u_check` | check syntax and types only | перевірити лише синтаксис і типи |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | виводити помилки у вигляді error:LINE: повідомлення (для інструментів та IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | мова повідомлень: один із 30 кодів мов (за замовчуванням: QQ_LANG або fa) |  |
| `main.u_run` | type-check and run with the interpreter | перевірити типи й запустити інтерпретатором |  |
| `main.u_tokens` | show the tokens | показати токени |  |
| `main.u_version` | show the version | показати версію |  |
| `main.unknown_cmd` | Unknown command: {1} | Невідома команда: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | Мова «{1}» не підтримується; мови: {2} |  |
| `main.usage` | Usage: | Використання: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | Не вдалося записати «{1}»: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | помилка [рядок {1}]: недійсний вираз: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' після назви параметра |  |
| `parse.end_of_line` | end of line | кінець рядка |  |
| `parse.enum_name` | an enum name | назва enum |  |
| `parse.expected` | Expected {1} but found {2} | Очікувалося {1}, але знайдено {2} |  |
| `parse.field_name` | a field name | назва поля |  |
| `parse.fn_name` | a function name | назва функції |  |
| `parse.global_name` | a global variable name | назва глобальної змінної |  |
| `parse.indent` | an indented block | блок із відступом |  |
| `parse.loop_var` | a loop variable name | назва змінної циклу |  |
| `parse.member_name` | a method or field name | назва методу або поля |  |
| `parse.module_name` | a module name | назва модуля |  |
| `parse.newline_after_colon` | a new line after ':' | новий рядок після ':' |  |
| `parse.param_name` | a parameter name | назва параметра |  |
| `parse.pattern` | a pattern | шаблон |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | Праворуч від \|> має бути виклик функції |  |
| `parse.struct_name` | a struct name | назва struct |  |
| `parse.trait_name` | a trait name | назва trait |  |
| `parse.type_name` | a type name | назва типу |  |
| `parse.type_param_name` | a type parameter name | назва параметра типу |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Тип «{1}» не існує (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | назва змінної |  |
| `parse.variant_name` | a variant name | назва варіанта |  |
| `plat.closed` | The display connection was closed | З'єднання з дисплеєм закрито |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Не вдалося під'єднатися до дисплея {1}: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Вікно чи полотно ще не відкрито (спочатку викличте win_open або canvas_open) |  |
| `plat.no_display` | The DISPLAY variable is not set | Змінну DISPLAY не задано |  |
| `plat.no_window` | The window is not open | Вікно не відкрито |  |
| `plat.refused` | The display refused the connection: {1} | Дисплей відхилив з'єднання: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Не вдалося надіслати на дисплей: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | попередження: не вдалося відкрити вікно ({1}); продовження з позаекранним полотном |  |
| `plat.x11_error` | X11 error code {1} | Код помилки X11 {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Обрізаний фрагмент PNG |  |
| `png.bad_color` | Unknown PNG color type | Невідомий тип кольору PNG |  |
| `png.bad_data` | Invalid PNG data | Недійсні дані PNG |  |
| `png.bad_filter` | Invalid PNG filter | Недійсний фільтр PNG |  |
| `png.not_png` | Not a PNG file | Це не файл PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Підтримується лише 8-бітний PNG без черезрядковості |  |
| `png.short` | Image data is too short | Дані зображення закороткі |  |
| `rt.bad_conv` | invalid conversion | недійсне перетворення |  |
| `rt.bad_op` | invalid operator (internal error) | недійсний оператор (внутрішня помилка) |  |
| `rt.bad_types` | incompatible types (internal error) | несумісні типи (внутрішня помилка) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | недійсний унарний оператор (внутрішня помилка) |  |
| `rt.div0` | division by zero | ділення на нуль |  |
| `rt.expect_bool` | internal error: expected Bool | внутрішня помилка: очікувався Bool |  |
| `rt.expect_int` | internal error: expected Int | внутрішня помилка: очікувався Int |  |
| `rt.index` | Index {1} is out of range (length {2}) | Індекс {1} поза межами (довжина {2}) |  |
| `rt.len_str` | len only works on Str | len працює лише зі Str |  |
| `rt.no_key` | Key {1} is not in the Map | Ключа {1} немає в Map |  |
| `rt.overflow` | integer overflow | переповнення цілого числа |  |
| `rt.pop_empty` | pop is not possible on an empty list | pop неможливий для порожнього списку |  |
| `rt.prefix` | runtime error [line {1}]: {2} | помилка виконання [рядок {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | остача від ділення на нуль |  |
| `rt.stack` | Recursion is too deep (stack overflow) | Рекурсія занадто глибока (переповнення стека) |  |
| `rt.str_to_float` | The string cannot be converted to Float | Рядок не можна перетворити на Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | Рядок не можна перетворити на Int |  |
| `rt.undefined_fn` | undefined function | невизначена функція |  |
| `rt.undefined_var` | undefined variable | невизначена змінна |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap для Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | unwrap неможливий для None |  |
| `zlib.bad_block` | Invalid block type | Недійсний тип блоку |  |
| `zlib.bad_distance` | Invalid distance | Недійсна відстань |  |
| `zlib.bad_huffman` | Invalid Huffman code | Недійсний код Хаффмана |  |
| `zlib.bad_length` | Invalid length | Недійсна довжина |  |
| `zlib.distance_far` | Distance points before the start of the data | Відстань указує до початку даних |  |
| `zlib.repeat` | Repeat code without a previous length | Код повтору без попередньої довжини |  |
| `zlib.stored_short` | Truncated stored block | Обрізаний збережений блок |  |
| `zlib.truncated` | Compressed data is truncated | Стиснені дані обрізано |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | Компілятор GhOGhNOOS |  |
| `cmd.about` | About | Про програму |  |
| `cmd.ast` | Show Syntax Tree | Показати синтаксичне дерево |  |
| `cmd.build` | Build Native Executable | Зібрати виконуваний файл |  |
| `cmd.change_language` | Change Display Language | Змінити мову інтерфейсу |  |
| `cmd.clear_terminal` | Clear Terminal | Очистити термінал |  |
| `cmd.close_editor` | Close Editor | Закрити редактор |  |
| `cmd.command_palette` | Command Palette... | Палітра команд... |  |
| `cmd.compile` | Compile | Компілювати |  |
| `cmd.copy` | Copy | Копіювати |  |
| `cmd.cut` | Cut | Вирізати |  |
| `cmd.delete_line` | Delete Line | Видалити рядок |  |
| `cmd.exit` | Exit | Вихід |  |
| `cmd.explorer` | Explorer | Провідник |  |
| `cmd.find` | Find | Знайти |  |
| `cmd.go_to_line` | Go to Line... | Перейти до рядка... |  |
| `cmd.install_extension` | Install VS Code Extension | Встановити розширення VS Code |  |
| `cmd.language_guide` | Language Guide | Посібник з мови |  |
| `cmd.maximize` | Maximize Window | Розгорнути вікно |  |
| `cmd.move_line_down` | Move Line Down | Перемістити рядок вниз |  |
| `cmd.move_line_up` | Move Line Up | Перемістити рядок вгору |  |
| `cmd.new_file` | New File | Новий файл |  |
| `cmd.new_terminal` | New Terminal | Новий термінал |  |
| `cmd.open_folder` | Open Folder... | Відкрити папку... |  |
| `cmd.paste` | Paste | Вставити |  |
| `cmd.quick_open` | Go to File... | Перейти до файлу... |  |
| `cmd.redo` | Redo | Повторити |  |
| `cmd.replace` | Replace | Замінити |  |
| `cmd.reset_zoom` | Reset Zoom | Скинути масштаб |  |
| `cmd.run` | Run Program | Запустити програму |  |
| `cmd.run_view` | Run and Build | Запуск і збирання |  |
| `cmd.samples` | Sample Code | Приклади коду |  |
| `cmd.save` | Save | Зберегти |  |
| `cmd.save_all` | Save All | Зберегти все |  |
| `cmd.search` | Search | Пошук |  |
| `cmd.select_all` | Select All | Виділити все |  |
| `cmd.settings` | Open Settings File | Відкрити файл налаштувань |  |
| `cmd.toggle_comment` | Toggle Line Comment | Перемкнути коментар рядка |  |
| `cmd.toggle_minimap` | Toggle Minimap | Показати/сховати мінікарту |  |
| `cmd.toggle_panel` | Toggle Panel | Показати/сховати панель |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Показати/сховати основну бічну панель |  |
| `cmd.tokens` | Show Tokens | Показати токени |  |
| `cmd.undo` | Undo | Скасувати |  |
| `cmd.zoom_in` | Zoom In | Збільшити |  |
| `cmd.zoom_out` | Zoom Out | Зменшити |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Відкрийте файл у провіднику або натисніть Ctrl+N, щоб створити новий. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Згорнути папки в провіднику |  |
| `explorer.refresh` | Refresh Explorer | Оновити провідник |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | Підтримка мови GhOGhNOOS: підсвічування синтаксису, фрагменти коду, дужки та значки файлів. |  |
| `find.none` | No results | Немає результатів |  |
| `find.of` | {i} of {n} | {i} з {n} |  |
| `find.placeholder` | Find | Знайти |  |
| `find.replace_placeholder` | Replace | Замінити |  |
| `folder.placeholder` | Type a folder path and press Enter. | Введіть шлях до папки й натисніть Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Введіть номер рядка від 1 до {n}. |  |
| `lang.placeholder` | Select Display Language | Виберіть мову інтерфейсу |  |
| `menu.edit` | Edit | Редагування |  |
| `menu.file` | File | Файл |  |
| `menu.go` | Go | Перехід |  |
| `menu.help` | Help | Довідка |  |
| `menu.run` | Run | Запуск |  |
| `menu.selection` | Selection | Виділення |  |
| `menu.terminal` | Terminal | Термінал |  |
| `menu.view` | View | Вигляд |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS — мова програмування. Це середовище повністю написане на GhOGhNOOS. |  |
| `msg.build_ok` | Executable created: {f} | Виконуваний файл створено: {f} |  |
| `msg.building` | Building native executable {f}... | Збирання виконуваного файлу {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | Компіляцію успішно завершено. |  |
| `msg.compiling` | Compiling {f}... | Компіляція {f}... |  |
| `msg.created` | Created {f} | Створено {f} |  |
| `msg.debug` | Debug ({m}): | Налагодження ({m}): |  |
| `msg.done` | Done. | Готово. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | Не вдалося встановити розширення VS Code. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | Розширення VS Code встановлено в {p}. Перезавантажте VS Code, щоб ним користуватися. |  |
| `msg.folder_missing` | Folder not found: {f} | Папку не знайдено: {f} |  |
| `msg.language` | Display language: {l} | Мова інтерфейсу: {l} |  |
| `msg.open_qq` | Open a .gh file first. | Спочатку відкрийте файл .gh. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | Середовище GhOGhNOOS готове. |  |
| `msg.run_ok` | Program finished successfully. | Програму успішно завершено. |  |
| `msg.running` | Running {f}: | Виконання {f}: |  |
| `msg.save_failed` | Could not save {f} | Не вдалося зберегти {f} |  |
| `msg.saved` | Saved {f} | Збережено {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Команди виконуються в папці проєкту (обмеження 10 секунд). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Програми автоматично зупиняються через 10 секунд. |  |
| `palette.placeholder` | Type the name of a command to run. | Введіть назву команди для виконання. |  |
| `panel.close` | Close Panel | Закрити панель |  |
| `panel.messages` | MESSAGES | ПОВІДОМЛЕННЯ |  |
| `panel.output` | OUTPUT | ВИВІД |  |
| `panel.problems` | PROBLEMS | ПРОБЛЕМИ |  |
| `panel.terminal` | TERMINAL | ТЕРМІНАЛ |  |
| `problems.none` | No problems have been detected in the workspace. | У робочій області проблем не виявлено. |  |
| `quickopen.placeholder` | Search files by name | Пошук файлів за назвою |  |
| `search.none` | No results found. | Результатів не знайдено. |  |
| `search.placeholder` | Search | Пошук |  |
| `search.results` | Results: {n} (files: {f}) | Результатів: {n} (файлів: {f}) |  |
| `status.errors` | Errors in program | Помилки в програмі |  |
| `status.ln_col` | Ln {l}, Col {c} | Рядок {l}, стовпець {c} |  |
| `status.ready` | Ready | Готово |  |
| `status.spaces` | Spaces: 4 | Пробіли: 4 |  |
| `view.explorer` | EXPLORER | ПРОВІДНИК |  |
| `view.nothing_built` | Nothing has been built yet. | Ще нічого не зібрано. |  |
| `view.outputs` | BUILD OUTPUTS | РЕЗУЛЬТАТИ ЗБИРАННЯ |  |
| `view.run` | RUN AND BUILD | ЗАПУСК І ЗБИРАННЯ |  |
| `view.search` | SEARCH | ПОШУК |  |
