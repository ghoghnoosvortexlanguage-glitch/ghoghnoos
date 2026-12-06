# GhOGhNOOS translation review — Русский (ru)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | внутренняя ошибка: неопределённая метка |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | Аргумент {1} функции «{2}» должен иметь тип {3}, а имеет тип {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Функция «{1}»: ожидается аргументов: {2}, передано: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Нельзя сохранить значение {1} в переменной {2} |  |
| `check.bad_target` | Invalid assignment target | Недопустимая цель присваивания |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Типы операндов различаются: {1} и {2} (автоматического преобразования нет; используйте int() или float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue допускаются только внутри цикла |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Встроенная функция «{1}»: ожидается аргументов: {2}, передано: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | Параметр типа «{1}» нельзя вывести из аргументов |  |
| `check.comparison` | comparison | сравнение |  |
| `check.cond_bool` | The condition must be Bool, not {1} | Условие должно иметь тип Bool, а не {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Объявленный тип {1} не совпадает с типом значения {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | Аргумент «{1}» повторяется |  |
| `check.dup_field` | Field «{1}» is repeated | Поле «{1}» повторяется |  |
| `check.dup_fn` | Function «{1}» is defined more than once | Функция «{1}» определена более одного раза |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | Глобальная переменная «{1}» определена более одного раза |  |
| `check.dup_param` | Parameter «{1}» is repeated | Параметр «{1}» повторяется |  |
| `check.dup_type` | Type «{1}» is defined more than once | Тип «{1}» определён более одного раза |  |
| `check.dup_variant` | Variant «{1}» is repeated | Вариант «{1}» повторяется |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | У пустого списка нет типа; укажите его, например let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | У пустой Map нет типа; укажите его, например {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float принимает один аргумент Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | Границы диапазона for должны иметь тип Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | Цикл for не может перебирать тип {1} |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | Переменная «{1}» неизменяемая; объявите её с помощью var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | В реализации «{1}» для {2} нет метода «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | Метод «{1}» в реализации «{2}» не соответствует сигнатуре trait |  |
| `check.index_type` | The index must be Int, not {1} | Индекс должен иметь тип Int, а не {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int принимает один аргумент Int/Float/Bool/Str |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | Тип параметра «{1}» неизвестен; укажите его, например (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len принимает ровно один аргумент Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | Условие цикла должно иметь тип Bool, а не {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | Ключ Map должен иметь тип Int, Str или Bool, а не {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | Ключ Map должен иметь тип {1}, а не {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match неполный; не охвачены варианты: {1} |  |
| `check.match_type` | match is not possible on type {1} | match невозможен для типа {1} |  |
| `check.match_wild` | match on {1} needs a _ arm | match по {1} требует ветки _ |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | Функция «{1}» должна возвращать значение {2} на всех путях |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | Элементы списка должны иметь один тип: {1} и {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» можно использовать только с изменяемой переменной (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | В struct «{1}» нет поля «{2}» |  |
| `check.no_fields` | Type {1} has no fields | У типа {1} нет полей |  |
| `check.no_method` | Type {1} has no method named «{2}» | У типа {1} нет метода «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | В enum «{1}» нет варианта «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | Тип None неизвестен; укажите его, например {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» не является функцией, и её нельзя вызвать |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | Тип {1} не реализует trait «{2}» |  |
| `check.not_indexable` | Type {1} cannot be indexed | Тип {1} не поддерживает индексацию |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | Оператор {1} не определён для типа {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | Шаблон «{1}» не подходит к типу {2} |  |
| `check.print_unit` | A Unit value cannot be printed | Значение Unit нельзя вывести |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | Переменная «{1}» уже определена в этой области |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | Имя «{1}» зарезервировано для встроенной функции |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Полный тип Result неизвестен; укажите его, например {1} |  |
| `check.return_outside` | return is not allowed outside a function | return нельзя использовать вне функции |  |
| `check.return_type` | The function must return {1} but returns {2} | Функция должна возвращать {1}, но возвращает {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str принимает ровно один аргумент (не Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? допускается только в функции, возвращающей Option или Result |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | Тип ошибки ? ({1}) не совпадает с типом ошибки функции ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | ? нельзя применить к типу {1} |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | Тип «{1}»: ожидается параметров типа: {2}, передано: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | Оператор нельзя применить к типу {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | Функция «{1}» не определена |  |
| `check.undefined_var` | Variable «{1}» is not defined | Переменная «{1}» не определена |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Значение Unit нельзя сохранить в переменной |  |
| `check.unknown_trait` | Trait «{1}» is not defined | trait «{1}» не определён |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | Вариант «{1}»: ожидается значений: {2}, передано: {3} |  |
| `err.prefix` | error [line {1}]: {2} | ошибка [строка {1}]: {2} |  |
| `font.invalid` | Invalid font file | Недопустимый файл шрифта |  |
| `font.missing_table` | The font has no {1} table | В шрифте нет таблицы {1} |  |
| `font.no_cmap` | The font has no usable cmap | В шрифте нет подходящей cmap |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Не удалось прочитать шрифт «{1}»: {2} |  |
| `gen.bool_binary` | Bool binary operator | бинарный оператор Bool |  |
| `gen.break_outside` | break outside a loop | break вне цикла |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | встроенная функция «{1}» (пока только в интерпретаторе) |  |
| `gen.continue_outside` | continue outside a loop | continue вне цикла |  |
| `gen.float_fn` | the float function | функция float |  |
| `gen.float_type` | the Float type | тип Float |  |
| `gen.fn_missing` | function not found | функция не найдена |  |
| `gen.globals` | global variables (interpreter only for now) | глобальные переменные (пока только в интерпретаторе) |  |
| `gen.int_binary` | Int binary operator | бинарный оператор Int |  |
| `gen.int_conv` | int() on Float and Str | int() для Float и Str |  |
| `gen.internal` | Internal code generator error: {1} | Внутренняя ошибка генератора кода: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len для значения не типа Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, списки и Map (пока только в интерпретаторе) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, анонимные функции и \|> (пока только в интерпретаторе) |  |
| `gen.print_type` | printing this type | вывод этого типа |  |
| `gen.rt_div0` | runtime error: division by zero | ошибка выполнения: деление на ноль |  |
| `gen.rt_oom` | runtime error: out of heap memory | ошибка выполнения: закончилась память heap |  |
| `gen.rt_overflow` | runtime error: integer overflow | ошибка выполнения: целочисленное переполнение |  |
| `gen.str_order` | ordering comparison of strings | сравнение строк по порядку |  |
| `gen.str_type` | str() on this type | str() для этого типа |  |
| `gen.unary` | unary operator | унарный оператор |  |
| `gen.unit_op` | operator on Unit | оператор над Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} пока не поддерживается нативным бэкендом (используйте команду run) |  |
| `gen.unsupported_word` | unsupported | не поддерживается |  |
| `gen.var_missing` | variable not found | переменная не найдена |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Неизвестная escape-последовательность: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Недопустимое число с плавающей точкой |  |
| `lex.bad_hex` | Invalid hexadecimal number | Недопустимое шестнадцатеричное число |  |
| `lex.bang` | '!' alone is not allowed; use not or != | Одиночный '!' не допускается; используйте not или != |  |
| `lex.dot` | A single '.' is not part of the language yet | Одиночная '.' пока не входит в язык |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Неожиданная закрывающая скобка |  |
| `lex.indent` | Indentation does not match any outer level | Отступ не совпадает ни с одним внешним уровнем |  |
| `lex.int_too_big` | Integer literal is too large | Целочисленный литерал слишком велик |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Персидские/арабские цифры в коде не допускаются; используйте 0-9 (внутри строк можно) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» не является ключевым словом; код GhOGhNOOS пишется на английском: используйте «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Табуляция не допускается; используйте пробелы |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Незакрытая скобка |  |
| `lex.unknown_char` | Unknown character: '{1}' | Неизвестный символ: '{1}' |  |
| `lex.unterminated` | Unterminated string | Незакрытая строка |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | Встроенная функция «{1}» не реализована |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Не удалось запустить «{1}»: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Программа остановлена через {1} мс (достигнут лимит времени) |  |
| `main.built` | Built: {1} ({2} bytes) | Собрано: {1} ({2} байт) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | Модуль «{1}» не найден (файл {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | Модуль «{1}» может содержать только объявления (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | ошибка: не указан путь к файлу |  |
| `main.ok` | OK: no errors found | OK: ошибок не найдено |  |
| `main.options` | Options: | Параметры: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Не удалось прочитать права доступа: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Не удалось установить право на выполнение: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Не удаётся прочитать файл «{1}»: {2} |  |
| `main.thread` | Could not create a thread | Не удалось создать поток |  |
| `main.u_ast` | show the syntax tree | показать синтаксическое дерево |  |
| `main.u_build` | build a native executable (Linux x86-64) | собрать исполняемый файл (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | перечислить встроенные функции |  |
| `main.u_check` | check syntax and types only | проверить только синтаксис и типы |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | выводить ошибки в виде error:LINE: сообщение (для инструментов и IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: GH_LANG or fa) | язык сообщений: один из 30 кодов языков (по умолчанию: GH_LANG или fa) |  |
| `main.u_run` | type-check and run with the interpreter | проверить типы и запустить интерпретатором |  |
| `main.u_tokens` | show the tokens | показать токены |  |
| `main.u_version` | show the version | показать версию |  |
| `main.unknown_cmd` | Unknown command: {1} | Неизвестная команда: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | Язык «{1}» не поддерживается; языки: {2} |  |
| `main.usage` | Usage: | Использование: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | Не удалось записать «{1}»: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | ошибка [строка {1}]: недопустимое выражение: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' после имени параметра |  |
| `parse.end_of_line` | end of line | конец строки |  |
| `parse.enum_name` | an enum name | имя enum |  |
| `parse.expected` | Expected {1} but found {2} | Ожидалось {1}, но найдено {2} |  |
| `parse.field_name` | a field name | имя поля |  |
| `parse.fn_name` | a function name | имя функции |  |
| `parse.global_name` | a global variable name | имя глобальной переменной |  |
| `parse.indent` | an indented block | блок с отступом |  |
| `parse.loop_var` | a loop variable name | имя переменной цикла |  |
| `parse.member_name` | a method or field name | имя метода или поля |  |
| `parse.module_name` | a module name | имя модуля |  |
| `parse.newline_after_colon` | a new line after ':' | новая строка после ':' |  |
| `parse.param_name` | a parameter name | имя параметра |  |
| `parse.pattern` | a pattern | шаблон |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | Справа от \|> должен быть вызов функции |  |
| `parse.struct_name` | a struct name | имя struct |  |
| `parse.trait_name` | a trait name | имя trait |  |
| `parse.type_name` | a type name | имя типа |  |
| `parse.type_param_name` | a type parameter name | имя параметра типа |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Тип «{1}» не существует (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | имя переменной |  |
| `parse.variant_name` | a variant name | имя варианта |  |
| `plat.closed` | The display connection was closed | Соединение с дисплеем закрыто |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Не удалось подключиться к дисплею {1}: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Окно или холст ещё не открыты (сначала вызовите win_open или canvas_open) |  |
| `plat.no_display` | The DISPLAY variable is not set | Переменная DISPLAY не задана |  |
| `plat.no_window` | The window is not open | Окно не открыто |  |
| `plat.refused` | The display refused the connection: {1} | Дисплей отклонил подключение: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Не удалось отправить данные на дисплей: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | предупреждение: не удалось открыть окно ({1}); работа продолжается с внеэкранным холстом |  |
| `plat.x11_error` | X11 error code {1} | Ошибка X11 с кодом {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Обрезанный фрагмент PNG |  |
| `png.bad_color` | Unknown PNG color type | Неизвестный тип цвета PNG |  |
| `png.bad_data` | Invalid PNG data | Недопустимые данные PNG |  |
| `png.bad_filter` | Invalid PNG filter | Недопустимый фильтр PNG |  |
| `png.not_png` | Not a PNG file | Это не файл PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Поддерживается только 8-битный PNG без чересстрочности |  |
| `png.short` | Image data is too short | Данные изображения слишком короткие |  |
| `rt.bad_conv` | invalid conversion | недопустимое преобразование |  |
| `rt.bad_op` | invalid operator (internal error) | недопустимый оператор (внутренняя ошибка) |  |
| `rt.bad_types` | incompatible types (internal error) | несовместимые типы (внутренняя ошибка) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | недопустимый унарный оператор (внутренняя ошибка) |  |
| `rt.div0` | division by zero | деление на ноль |  |
| `rt.expect_bool` | internal error: expected Bool | внутренняя ошибка: ожидался Bool |  |
| `rt.expect_int` | internal error: expected Int | внутренняя ошибка: ожидался Int |  |
| `rt.index` | Index {1} is out of range (length {2}) | Индекс {1} вне диапазона (длина {2}) |  |
| `rt.len_str` | len only works on Str | len работает только со Str |  |
| `rt.no_key` | Key {1} is not in the Map | Ключа {1} нет в Map |  |
| `rt.overflow` | integer overflow | целочисленное переполнение |  |
| `rt.pop_empty` | pop is not possible on an empty list | pop невозможен для пустого списка |  |
| `rt.prefix` | runtime error [line {1}]: {2} | ошибка выполнения [строка {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | остаток от деления на ноль |  |
| `rt.stack` | Recursion is too deep (stack overflow) | Слишком глубокая рекурсия (переполнение стека) |  |
| `rt.str_to_float` | The string cannot be converted to Float | Строку нельзя преобразовать в Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | Строку нельзя преобразовать в Int |  |
| `rt.undefined_fn` | undefined function | неопределённая функция |  |
| `rt.undefined_var` | undefined variable | неопределённая переменная |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap для Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | unwrap невозможен для None |  |
| `zlib.bad_block` | Invalid block type | Недопустимый тип блока |  |
| `zlib.bad_distance` | Invalid distance | Недопустимое расстояние |  |
| `zlib.bad_huffman` | Invalid Huffman code | Недопустимый код Хаффмана |  |
| `zlib.bad_length` | Invalid length | Недопустимая длина |  |
| `zlib.distance_far` | Distance points before the start of the data | Расстояние указывает до начала данных |  |
| `zlib.repeat` | Repeat code without a previous length | Код повтора без предыдущей длины |  |
| `zlib.stored_short` | Truncated stored block | Обрезанный сохранённый блок |  |
| `zlib.truncated` | Compressed data is truncated | Сжатые данные обрезаны |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | Компилятор GhOGhNOOS |  |
| `cmd.about` | About | О программе |  |
| `cmd.ast` | Show Syntax Tree | Показать синтаксическое дерево |  |
| `cmd.build` | Build Native Executable | Собрать исполняемый файл |  |
| `cmd.change_language` | Change Display Language | Изменить язык интерфейса |  |
| `cmd.clear_terminal` | Clear Terminal | Очистить терминал |  |
| `cmd.close_editor` | Close Editor | Закрыть редактор |  |
| `cmd.command_palette` | Command Palette... | Палитра команд... |  |
| `cmd.compile` | Compile | Компилировать |  |
| `cmd.copy` | Copy | Копировать |  |
| `cmd.cut` | Cut | Вырезать |  |
| `cmd.delete_line` | Delete Line | Удалить строку |  |
| `cmd.exit` | Exit | Выход |  |
| `cmd.explorer` | Explorer | Проводник |  |
| `cmd.find` | Find | Найти |  |
| `cmd.go_to_line` | Go to Line... | Перейти к строке... |  |
| `cmd.install_extension` | Install VS Code Extension | Установить расширение VS Code |  |
| `cmd.language_guide` | Language Guide | Руководство по языку |  |
| `cmd.maximize` | Maximize Window | Развернуть окно |  |
| `cmd.move_line_down` | Move Line Down | Переместить строку вниз |  |
| `cmd.move_line_up` | Move Line Up | Переместить строку вверх |  |
| `cmd.new_file` | New File | Новый файл |  |
| `cmd.new_terminal` | New Terminal | Новый терминал |  |
| `cmd.open_folder` | Open Folder... | Открыть папку... |  |
| `cmd.paste` | Paste | Вставить |  |
| `cmd.quick_open` | Go to File... | Перейти к файлу... |  |
| `cmd.redo` | Redo | Повторить |  |
| `cmd.replace` | Replace | Заменить |  |
| `cmd.reset_zoom` | Reset Zoom | Сбросить масштаб |  |
| `cmd.run` | Run Program | Запустить программу |  |
| `cmd.run_view` | Run and Build | Запуск и сборка |  |
| `cmd.samples` | Sample Code | Примеры кода |  |
| `cmd.save` | Save | Сохранить |  |
| `cmd.save_all` | Save All | Сохранить все |  |
| `cmd.search` | Search | Поиск |  |
| `cmd.select_all` | Select All | Выделить все |  |
| `cmd.settings` | Open Settings File | Открыть файл настроек |  |
| `cmd.toggle_comment` | Toggle Line Comment | Закомментировать/раскомментировать строку |  |
| `cmd.toggle_minimap` | Toggle Minimap | Показать/скрыть мини-карту |  |
| `cmd.toggle_panel` | Toggle Panel | Показать/скрыть панель |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Показать/скрыть основную боковую панель |  |
| `cmd.tokens` | Show Tokens | Показать токены |  |
| `cmd.undo` | Undo | Отменить |  |
| `cmd.zoom_in` | Zoom In | Увеличить |  |
| `cmd.zoom_out` | Zoom Out | Уменьшить |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Откройте файл в проводнике или нажмите Ctrl+N, чтобы создать новый. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Свернуть папки в проводнике |  |
| `explorer.refresh` | Refresh Explorer | Обновить проводник |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | Поддержка языка GhOGhNOOS: подсветка синтаксиса, фрагменты кода, скобки и значки файлов. |  |
| `find.none` | No results | Нет результатов |  |
| `find.of` | {i} of {n} | {i} из {n} |  |
| `find.placeholder` | Find | Найти |  |
| `find.replace_placeholder` | Replace | Заменить |  |
| `folder.placeholder` | Type a folder path and press Enter. | Введите путь к папке и нажмите Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Введите номер строки от 1 до {n}. |  |
| `lang.placeholder` | Select Display Language | Выберите язык интерфейса |  |
| `menu.edit` | Edit | Правка |  |
| `menu.file` | File | Файл |  |
| `menu.go` | Go | Переход |  |
| `menu.help` | Help | Справка |  |
| `menu.run` | Run | Запуск |  |
| `menu.selection` | Selection | Выделение |  |
| `menu.terminal` | Terminal | Терминал |  |
| `menu.view` | View | Вид |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS — язык программирования. Эта среда полностью написана на GhOGhNOOS. |  |
| `msg.build_ok` | Executable created: {f} | Исполняемый файл создан: {f} |  |
| `msg.building` | Building native executable {f}... | Сборка исполняемого файла {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | Компиляция успешно завершена. |  |
| `msg.compiling` | Compiling {f}... | Компиляция {f}... |  |
| `msg.created` | Created {f} | Создано: {f} |  |
| `msg.debug` | Debug ({m}): | Отладка ({m}): |  |
| `msg.done` | Done. | Готово. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | Не удалось установить расширение VS Code. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | Расширение VS Code установлено в {p}. Перезагрузите VS Code, чтобы использовать его. |  |
| `msg.folder_missing` | Folder not found: {f} | Папка не найдена: {f} |  |
| `msg.language` | Display language: {l} | Язык интерфейса: {l} |  |
| `msg.open_qq` | Open a .gh file first. | Сначала откройте файл .gh. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | Среда GhOGhNOOS готова. |  |
| `msg.run_ok` | Program finished successfully. | Программа успешно завершена. |  |
| `msg.running` | Running {f}: | Выполнение {f}: |  |
| `msg.save_failed` | Could not save {f} | Не удалось сохранить {f} |  |
| `msg.saved` | Saved {f} | Сохранено: {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Команды выполняются в папке проекта (ограничение 10 секунд). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Программы автоматически останавливаются через 10 секунд. |  |
| `palette.placeholder` | Type the name of a command to run. | Введите имя команды для выполнения. |  |
| `panel.close` | Close Panel | Закрыть панель |  |
| `panel.messages` | MESSAGES | СООБЩЕНИЯ |  |
| `panel.output` | OUTPUT | ВЫХОДНЫЕ ДАННЫЕ |  |
| `panel.problems` | PROBLEMS | ПРОБЛЕМЫ |  |
| `panel.terminal` | TERMINAL | ТЕРМИНАЛ |  |
| `problems.none` | No problems have been detected in the workspace. | Проблемы в рабочей области не обнаружены. |  |
| `quickopen.placeholder` | Search files by name | Поиск файлов по имени |  |
| `search.none` | No results found. | Результаты не найдены. |  |
| `search.placeholder` | Search | Поиск |  |
| `search.results` | Results: {n} (files: {f}) | Результатов: {n} (файлов: {f}) |  |
| `status.errors` | Errors in program | Ошибки в программе |  |
| `status.ln_col` | Ln {l}, Col {c} | Стр. {l}, столб. {c} |  |
| `status.ready` | Ready | Готово |  |
| `status.spaces` | Spaces: 4 | Пробелов: 4 |  |
| `view.explorer` | EXPLORER | ПРОВОДНИК |  |
| `view.nothing_built` | Nothing has been built yet. | Пока ничего не собрано. |  |
| `view.outputs` | BUILD OUTPUTS | РЕЗУЛЬТАТЫ СБОРКИ |  |
| `view.run` | RUN AND BUILD | ЗАПУСК И СБОРКА |  |
| `view.search` | SEARCH | ПОИСК |  |
