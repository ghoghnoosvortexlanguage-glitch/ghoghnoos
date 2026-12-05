# GhOGhNOOS translation review — اردو (ur)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | اندرونی خرابی: غیر متعین لیبل |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | «{2}» کی دلیل {1} کو {3} ہونا چاہیے لیکن {4} ہے |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | فنکشن «{1}»: متوقع دلائل کی تعداد: {2}، دی گئی: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | {1} قدر کو {2} متغیر میں نہیں رکھا جا سکتا |  |
| `check.bad_target` | Invalid assignment target | تفویض کا ہدف غلط ہے |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | عامل کے دونوں اطراف کی قسمیں مختلف ہیں: {1} اور {2} (خودکار تبدیلی نہیں؛ int() یا float() استعمال کریں) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue صرف لوپ کے اندر جائز ہیں |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | بلٹ اِن فنکشن «{1}»: متوقع دلائل کی تعداد: {2}، دی گئی: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | قسم کا پیرامیٹر «{1}» دلائل سے معلوم نہیں ہو سکتا |  |
| `check.comparison` | comparison | موازنہ |  |
| `check.cond_bool` | The condition must be Bool, not {1} | شرط Bool ہونی چاہیے، {1} نہیں |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | اعلان شدہ قسم {1} قدر کی قسم {2} سے مطابقت نہیں رکھتی |  |
| `check.dup_arg` | Argument «{1}» is repeated | دلیل «{1}» دہرائی گئی ہے |  |
| `check.dup_field` | Field «{1}» is repeated | فیلڈ «{1}» دہرائی گئی ہے |  |
| `check.dup_fn` | Function «{1}» is defined more than once | فنکشن «{1}» ایک سے زیادہ بار متعین ہے |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | عالمی متغیر «{1}» ایک سے زیادہ بار متعین ہے |  |
| `check.dup_param` | Parameter «{1}» is repeated | پیرامیٹر «{1}» دہرایا گیا ہے |  |
| `check.dup_type` | Type «{1}» is defined more than once | قسم «{1}» ایک سے زیادہ بار متعین ہے |  |
| `check.dup_variant` | Variant «{1}» is repeated | ویریئنٹ «{1}» دہرایا گیا ہے |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | خالی فہرست کی کوئی قسم نہیں؛ قسم لکھیں، مثلاً let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | خالی Map کی کوئی قسم نہیں؛ قسم لکھیں، مثلاً {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float ایک Int/Float/Str دلیل لیتا ہے |  |
| `check.for_range` | The bounds of a for range must be Int | for حد کی سرحدیں Int ہونی چاہئیں |  |
| `check.for_type` | A for loop cannot iterate over type {1} | for لوپ قسم {1} پر نہیں چل سکتا |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | متغیر «{1}» ناقابل تبدیل ہے؛ اسے var سے متعین کریں |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | {2} کے لیے «{1}» کے نفاذ میں میتھڈ «{3}» نہیں |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | «{2}» کے نفاذ میں میتھڈ «{1}» trait کے دستخط سے مطابقت نہیں رکھتا |  |
| `check.index_type` | The index must be Int, not {1} | اشاریہ Int ہونا چاہیے، {1} نہیں |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int ایک Int/Float/Bool/Str دلیل لیتا ہے |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | پیرامیٹر «{1}» کی قسم معلوم نہیں؛ قسم لکھیں، مثلاً (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len صرف ایک Str دلیل لیتا ہے |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | لوپ کی شرط Bool ہونی چاہیے، {1} نہیں |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | Map کی کلید Int، Str یا Bool ہونی چاہیے، {1} نہیں |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | Map کی کلید {1} ہونی چاہیے، {2} نہیں |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match مکمل نہیں؛ یہ ویریئنٹ شامل نہیں: {1} |  |
| `check.match_type` | match is not possible on type {1} | قسم {1} پر match ممکن نہیں |  |
| `check.match_wild` | match on {1} needs a _ arm | {1} پر match کے لیے _ شاخ ضروری ہے |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | فنکشن «{1}» کو ہر راستے پر {2} قدر لوٹانی چاہیے |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | فہرست کے عناصر کی قسم ایک ہونی چاہیے: {1} اور {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» صرف قابل تبدیل متغیر (var) پر استعمال ہو سکتا ہے |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | struct «{1}» میں «{2}» نام کی فیلڈ نہیں |  |
| `check.no_fields` | Type {1} has no fields | قسم {1} کی کوئی فیلڈ نہیں |  |
| `check.no_method` | Type {1} has no method named «{2}» | قسم {1} میں «{2}» نام کا میتھڈ نہیں |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | enum «{1}» میں «{2}» نام کا ویریئنٹ نہیں |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | None کی قسم معلوم نہیں؛ قسم لکھیں، مثلاً {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» فنکشن نہیں ہے اور اسے بلایا نہیں جا سکتا |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | قسم {1} نے trait «{2}» نافذ نہیں کیا |  |
| `check.not_indexable` | Type {1} cannot be indexed | قسم {1} قابل اشاریہ نہیں |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | عامل {1} قسم {2} کے لیے متعین نہیں |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | نمونہ «{1}» قسم {2} سے مطابقت نہیں رکھتا |  |
| `check.print_unit` | A Unit value cannot be printed | Unit قدر پرنٹ نہیں کی جا سکتی |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | متغیر «{1}» اس دائرے میں پہلے سے متعین ہے |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | نام «{1}» بلٹ اِن فنکشن کے لیے مخصوص ہے |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Result کی مکمل قسم معلوم نہیں؛ قسم لکھیں، مثلاً {1} |  |
| `check.return_outside` | return is not allowed outside a function | فنکشن کے باہر return کی اجازت نہیں |  |
| `check.return_type` | The function must return {1} but returns {2} | فنکشن کو {1} لوٹانا چاہیے لیکن یہ {2} لوٹاتا ہے |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str بالکل ایک (غیر Unit) دلیل لیتا ہے |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? صرف ایسے فنکشن کے اندر جائز ہے جو Option یا Result لوٹاتا ہو |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | ? کی خرابی کی قسم ({1}) فنکشن کی خرابی کی قسم ({2}) سے مطابقت نہیں رکھتی |  |
| `check.try_type` | ? cannot be used on type {1} | قسم {1} پر ? استعمال نہیں ہو سکتا |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | قسم «{1}»: متوقع قسم پیرامیٹرز: {2}، دیے گئے: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | عامل کو قسم {1} پر استعمال نہیں کیا جا سکتا |  |
| `check.undefined_fn` | Function «{1}» is not defined | فنکشن «{1}» متعین نہیں |  |
| `check.undefined_var` | Variable «{1}» is not defined | متغیر «{1}» متعین نہیں |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Unit قدر کو متغیر میں نہیں رکھا جا سکتا |  |
| `check.unknown_trait` | Trait «{1}» is not defined | trait «{1}» متعین نہیں |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | ویریئنٹ «{1}»: متوقع قدروں کی تعداد: {2}، دی گئی: {3} |  |
| `err.prefix` | error [line {1}]: {2} | خرابی [لائن {1}]: {2} |  |
| `font.invalid` | Invalid font file | غلط فونٹ فائل |  |
| `font.missing_table` | The font has no {1} table | فونٹ میں {1} جدول نہیں |  |
| `font.no_cmap` | The font has no usable cmap | فونٹ میں قابل استعمال cmap نہیں |  |
| `font.read_failed` | Could not read font «{1}»: {2} | فونٹ «{1}» پڑھا نہیں جا سکا: {2} |  |
| `gen.bool_binary` | Bool binary operator | Bool دو رکنی عامل |  |
| `gen.break_outside` | break outside a loop | لوپ کے باہر break |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | بلٹ اِن فنکشن «{1}» (فی الحال صرف مترجم میں) |  |
| `gen.continue_outside` | continue outside a loop | لوپ کے باہر continue |  |
| `gen.float_fn` | the float function | float فنکشن |  |
| `gen.float_type` | the Float type | Float قسم |  |
| `gen.fn_missing` | function not found | فنکشن نہیں ملا |  |
| `gen.globals` | global variables (interpreter only for now) | عالمی متغیرات (فی الحال صرف مترجم میں) |  |
| `gen.int_binary` | Int binary operator | Int دو رکنی عامل |  |
| `gen.int_conv` | int() on Float and Str | Float اور Str پر int() |  |
| `gen.internal` | Internal code generator error: {1} | کوڈ جنریٹر کی اندرونی خرابی: {1} |  |
| `gen.len_non_str` | len on a non-Str value | غیر Str قدر پر len |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct، enum، match، فہرستیں اور Map (فی الحال صرف مترجم میں) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option، Result، بے نام فنکشن اور \|> (فی الحال صرف مترجم میں) |  |
| `gen.print_type` | printing this type | اس قسم کو پرنٹ کرنا |  |
| `gen.rt_div0` | runtime error: division by zero | رن ٹائم خرابی: صفر سے تقسیم |  |
| `gen.rt_oom` | runtime error: out of heap memory | رن ٹائم خرابی: heap میموری ختم ہو گئی |  |
| `gen.rt_overflow` | runtime error: integer overflow | رن ٹائم خرابی: صحیح عدد اوور فلو |  |
| `gen.str_order` | ordering comparison of strings | اسٹرنگز کا ترتیبی موازنہ |  |
| `gen.str_type` | str() on this type | اس قسم پر str() |  |
| `gen.unary` | unary operator | یک رکنی عامل |  |
| `gen.unit_op` | operator on Unit | Unit پر عامل |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} ابھی مقامی بیک اینڈ میں معاون نہیں (run کمانڈ استعمال کریں) |  |
| `gen.unsupported_word` | unsupported | غیر معاون |  |
| `gen.var_missing` | variable not found | متغیر نہیں ملا |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | نامعلوم ایسکیپ ترتیب: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | غلط اعشاری عدد |  |
| `lex.bad_hex` | Invalid hexadecimal number | غلط ہیکساڈیسیمل عدد |  |
| `lex.bang` | '!' alone is not allowed; use not or != | اکیلے '!' کی اجازت نہیں؛ not یا != استعمال کریں |  |
| `lex.dot` | A single '.' is not part of the language yet | اکیلا '.' ابھی زبان کا حصہ نہیں |  |
| `lex.extra_paren` | Unexpected closing parenthesis | غیر متوقع بند قوس |  |
| `lex.indent` | Indentation does not match any outer level | حاشیہ کسی بیرونی سطح سے مطابقت نہیں رکھتا |  |
| `lex.int_too_big` | Integer literal is too large | صحیح عدد بہت بڑا ہے |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | کوڈ میں فارسی/عربی ہندسوں کی اجازت نہیں؛ 0-9 استعمال کریں (اسٹرنگ کے اندر ٹھیک ہیں) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» کلیدی لفظ نہیں؛ ققنوس کا کوڈ انگریزی میں لکھا جاتا ہے: «{2}» استعمال کریں |  |
| `lex.tab` | Tabs are not allowed; use spaces | ٹیب کی اجازت نہیں؛ اسپیس استعمال کریں |  |
| `lex.unclosed_paren` | Unclosed parenthesis | کھلا قوس بند نہیں ہوا |  |
| `lex.unknown_char` | Unknown character: '{1}' | نامعلوم حرف: '{1}' |  |
| `lex.unterminated` | Unterminated string | اسٹرنگ بند نہیں ہوئی |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | بلٹ اِن فنکشن «{1}» نافذ نہیں |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | «{1}» چلانا ناکام: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | پروگرام {1} ملی سیکنڈ بعد روک دیا گیا (وقت کی حد پوری) |  |
| `main.built` | Built: {1} ({2} bytes) | بن گیا: {1} ({2} بائٹ) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | ماڈیول «{1}» نہیں ملا (فائل {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | ماڈیول «{1}» میں صرف اعلانات ہو سکتے ہیں (fn، struct، enum، global، import) |  |
| `main.no_file` | error: no file path was given | خرابی: فائل کا راستہ نہیں دیا گیا |  |
| `main.ok` | OK: no errors found | درست: کوئی خرابی نہیں ملی |  |
| `main.options` | Options: | اختیارات: |  |
| `main.perm_read` | Reading the permissions failed: {1} | اجازتیں پڑھنا ناکام: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | عمل درآمد کی اجازت مقرر کرنا ناکام: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | فائل «{1}» پڑھی نہیں جا سکتی: {2} |  |
| `main.thread` | Could not create a thread | تھریڈ نہیں بنایا جا سکا |  |
| `main.u_ast` | show the syntax tree | نحوی درخت دکھائیں |  |
| `main.u_build` | build a native executable (Linux x86-64) | مقامی قابل عمل فائل بنائیں (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | بلٹ اِن فنکشنز کی فہرست |  |
| `main.u_check` | check syntax and types only | صرف نحو اور قسم کی جانچ |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | خرابیاں error:LINE: پیغام کی شکل میں دکھائیں (ٹولز اور IDE کے لیے) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | پیغامات کی زبان: 30 زبان کوڈز میں سے ایک (طے شدہ: QQ_LANG یا fa) |  |
| `main.u_run` | type-check and run with the interpreter | قسم کی جانچ کریں اور مترجم سے چلائیں |  |
| `main.u_tokens` | show the tokens | ٹوکن دکھائیں |  |
| `main.u_version` | show the version | ورژن دکھائیں |  |
| `main.unknown_cmd` | Unknown command: {1} | نامعلوم کمانڈ: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | زبان «{1}» معاون نہیں؛ زبانیں: {2} |  |
| `main.usage` | Usage: | استعمال: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | «{1}» لکھنا ناکام: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | خرابی [لائن {1}]: غلط اظہار: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | پیرامیٹر کے نام کے بعد ':' |  |
| `parse.end_of_line` | end of line | لائن کا اختتام |  |
| `parse.enum_name` | an enum name | enum کا نام |  |
| `parse.expected` | Expected {1} but found {2} | {1} متوقع تھا لیکن {2} ملا |  |
| `parse.field_name` | a field name | فیلڈ کا نام |  |
| `parse.fn_name` | a function name | فنکشن کا نام |  |
| `parse.global_name` | a global variable name | عالمی متغیر کا نام |  |
| `parse.indent` | an indented block | حاشیہ دار بلاک |  |
| `parse.loop_var` | a loop variable name | لوپ متغیر کا نام |  |
| `parse.member_name` | a method or field name | میتھڈ یا فیلڈ کا نام |  |
| `parse.module_name` | a module name | ماڈیول کا نام |  |
| `parse.newline_after_colon` | a new line after ':' | ':' کے بعد نئی لائن |  |
| `parse.param_name` | a parameter name | پیرامیٹر کا نام |  |
| `parse.pattern` | a pattern | نمونہ |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | \|> کی دائیں جانب فنکشن کال ہونی چاہیے |  |
| `parse.struct_name` | a struct name | struct کا نام |  |
| `parse.trait_name` | a trait name | trait کا نام |  |
| `parse.type_name` | a type name | قسم کا نام |  |
| `parse.type_param_name` | a type parameter name | قسم پیرامیٹر کا نام |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | قسم «{1}» موجود نہیں (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | متغیر کا نام |  |
| `parse.variant_name` | a variant name | ویریئنٹ کا نام |  |
| `plat.closed` | The display connection was closed | ڈسپلے کا رابطہ بند ہو گیا |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | ڈسپلے {1} سے رابطہ ناکام: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | ابھی کوئی ونڈو یا کینوس کھلا نہیں (پہلے win_open یا canvas_open بلائیں) |  |
| `plat.no_display` | The DISPLAY variable is not set | DISPLAY متغیر مقرر نہیں |  |
| `plat.no_window` | The window is not open | ونڈو کھلی نہیں |  |
| `plat.refused` | The display refused the connection: {1} | ڈسپلے نے رابطہ مسترد کر دیا: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | ڈسپلے کو بھیجنا ناکام: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | انتباہ: ونڈو نہیں کھل سکی ({1})؛ آف اسکرین کینوس کے ساتھ جاری |  |
| `plat.x11_error` | X11 error code {1} | X11 خرابی کوڈ {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | ادھورا PNG حصہ |  |
| `png.bad_color` | Unknown PNG color type | نامعلوم PNG رنگ قسم |  |
| `png.bad_data` | Invalid PNG data | غلط PNG ڈیٹا |  |
| `png.bad_filter` | Invalid PNG filter | غلط PNG فلٹر |  |
| `png.not_png` | Not a PNG file | یہ PNG فائل نہیں |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | صرف 8 بٹ غیر انٹرلیسڈ PNG معاون ہے |  |
| `png.short` | Image data is too short | تصویر کا ڈیٹا بہت چھوٹا ہے |  |
| `rt.bad_conv` | invalid conversion | غلط تبدیلی |  |
| `rt.bad_op` | invalid operator (internal error) | غلط عامل (اندرونی خرابی) |  |
| `rt.bad_types` | incompatible types (internal error) | غیر ہم آہنگ قسمیں (اندرونی خرابی) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | غلط یک رکنی عامل (اندرونی خرابی) |  |
| `rt.div0` | division by zero | صفر سے تقسیم |  |
| `rt.expect_bool` | internal error: expected Bool | اندرونی خرابی: Bool متوقع تھا |  |
| `rt.expect_int` | internal error: expected Int | اندرونی خرابی: Int متوقع تھا |  |
| `rt.index` | Index {1} is out of range (length {2}) | اشاریہ {1} حد سے باہر ہے (لمبائی {2}) |  |
| `rt.len_str` | len only works on Str | len صرف Str پر کام کرتا ہے |  |
| `rt.no_key` | Key {1} is not in the Map | کلید {1} Map میں نہیں |  |
| `rt.overflow` | integer overflow | صحیح عدد اوور فلو |  |
| `rt.pop_empty` | pop is not possible on an empty list | خالی فہرست پر pop ممکن نہیں |  |
| `rt.prefix` | runtime error [line {1}]: {2} | رن ٹائم خرابی [لائن {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | صفر سے تقسیم کا باقی |  |
| `rt.stack` | Recursion is too deep (stack overflow) | تکرار بہت گہری ہے (اسٹیک اوور فلو) |  |
| `rt.str_to_float` | The string cannot be converted to Float | اسٹرنگ کو Float میں تبدیل نہیں کیا جا سکتا |  |
| `rt.str_to_int` | The string cannot be converted to Int | اسٹرنگ کو Int میں تبدیل نہیں کیا جا سکتا |  |
| `rt.undefined_fn` | undefined function | غیر متعین فنکشن |  |
| `rt.undefined_var` | undefined variable | غیر متعین متغیر |  |
| `rt.unwrap_err` | unwrap on Err: {1} | Err پر unwrap: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | None پر unwrap ممکن نہیں |  |
| `zlib.bad_block` | Invalid block type | غلط بلاک قسم |  |
| `zlib.bad_distance` | Invalid distance | غلط فاصلہ |  |
| `zlib.bad_huffman` | Invalid Huffman code | غلط ہف مین کوڈ |  |
| `zlib.bad_length` | Invalid length | غلط لمبائی |  |
| `zlib.distance_far` | Distance points before the start of the data | فاصلہ ڈیٹا کے آغاز سے پہلے کی طرف اشارہ کرتا ہے |  |
| `zlib.repeat` | Repeat code without a previous length | پچھلی لمبائی کے بغیر تکرار کوڈ |  |
| `zlib.stored_short` | Truncated stored block | ادھورا محفوظ بلاک |  |
| `zlib.truncated` | Compressed data is truncated | کمپریسڈ ڈیٹا ادھورا ہے |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | ققنوس کمپائلر |  |
| `cmd.about` | About | تعارف |  |
| `cmd.ast` | Show Syntax Tree | نحوی درخت دکھائیں |  |
| `cmd.build` | Build Native Executable | مقامی قابل عمل فائل بنائیں |  |
| `cmd.change_language` | Change Display Language | ڈسپلے زبان تبدیل کریں |  |
| `cmd.clear_terminal` | Clear Terminal | ٹرمینل صاف کریں |  |
| `cmd.close_editor` | Close Editor | ایڈیٹر بند کریں |  |
| `cmd.command_palette` | Command Palette... | کمانڈ پیلیٹ... |  |
| `cmd.compile` | Compile | کمپائل کریں |  |
| `cmd.copy` | Copy | کاپی کریں |  |
| `cmd.cut` | Cut | کاٹیں |  |
| `cmd.delete_line` | Delete Line | لائن حذف کریں |  |
| `cmd.exit` | Exit | باہر نکلیں |  |
| `cmd.explorer` | Explorer | ایکسپلورر |  |
| `cmd.find` | Find | تلاش کریں |  |
| `cmd.go_to_line` | Go to Line... | لائن پر جائیں... |  |
| `cmd.install_extension` | Install VS Code Extension | VS Code ایکسٹینشن انسٹال کریں |  |
| `cmd.language_guide` | Language Guide | زبان کی رہنمائی |  |
| `cmd.maximize` | Maximize Window | ونڈو بڑی کریں |  |
| `cmd.move_line_down` | Move Line Down | لائن نیچے منتقل کریں |  |
| `cmd.move_line_up` | Move Line Up | لائن اوپر منتقل کریں |  |
| `cmd.new_file` | New File | نئی فائل |  |
| `cmd.new_terminal` | New Terminal | نیا ٹرمینل |  |
| `cmd.open_folder` | Open Folder... | فولڈر کھولیں... |  |
| `cmd.paste` | Paste | چسپاں کریں |  |
| `cmd.quick_open` | Go to File... | فائل پر جائیں... |  |
| `cmd.redo` | Redo | دوبارہ کریں |  |
| `cmd.replace` | Replace | تبدیل کریں |  |
| `cmd.reset_zoom` | Reset Zoom | زوم ری سیٹ کریں |  |
| `cmd.run` | Run Program | پروگرام چلائیں |  |
| `cmd.run_view` | Run and Build | چلائیں اور بنائیں |  |
| `cmd.samples` | Sample Code | نمونہ کوڈ |  |
| `cmd.save` | Save | محفوظ کریں |  |
| `cmd.save_all` | Save All | سب محفوظ کریں |  |
| `cmd.search` | Search | تلاش |  |
| `cmd.select_all` | Select All | سب منتخب کریں |  |
| `cmd.settings` | Open Settings File | ترتیبات کی فائل کھولیں |  |
| `cmd.toggle_comment` | Toggle Line Comment | لائن تبصرہ ٹوگل کریں |  |
| `cmd.toggle_minimap` | Toggle Minimap | منی میپ دکھائیں/چھپائیں |  |
| `cmd.toggle_panel` | Toggle Panel | پینل دکھائیں/چھپائیں |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | سائیڈ بار دکھائیں/چھپائیں |  |
| `cmd.tokens` | Show Tokens | ٹوکن دکھائیں |  |
| `cmd.undo` | Undo | واپس کریں |  |
| `cmd.zoom_in` | Zoom In | بڑا کریں |  |
| `cmd.zoom_out` | Zoom Out | چھوٹا کریں |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | ایکسپلورر سے فائل کھولیں یا نئی فائل کے لیے Ctrl+N دبائیں۔ |  |
| `explorer.collapse` | Collapse Folders in Explorer | ایکسپلورر میں فولڈر بند کریں |  |
| `explorer.refresh` | Refresh Explorer | ایکسپلورر تازہ کریں |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | ققنوس زبان کی معاونت: کوڈ کی رنگت، ٹکڑے، قوسین اور فائل آئیکن۔ |  |
| `find.none` | No results | کوئی نتیجہ نہیں |  |
| `find.of` | {i} of {n} | {n} میں سے {i} |  |
| `find.placeholder` | Find | تلاش |  |
| `find.replace_placeholder` | Replace | تبدیلی |  |
| `folder.placeholder` | Type a folder path and press Enter. | فولڈر کا راستہ لکھیں اور Enter دبائیں۔ |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | 1 اور {n} کے درمیان لائن نمبر لکھیں۔ |  |
| `lang.placeholder` | Select Display Language | ڈسپلے زبان منتخب کریں |  |
| `menu.edit` | Edit | ترمیم |  |
| `menu.file` | File | فائل |  |
| `menu.go` | Go | جائیں |  |
| `menu.help` | Help | مدد |  |
| `menu.run` | Run | چلائیں |  |
| `menu.selection` | Selection | انتخاب |  |
| `menu.terminal` | Terminal | ٹرمینل |  |
| `menu.view` | View | منظر |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | ققنوس ایک پروگرامنگ زبان ہے۔ یہ IDE مکمل طور پر ققنوس میں لکھا گیا ہے۔ |  |
| `msg.build_ok` | Executable created: {f} | قابل عمل فائل بن گئی: {f} |  |
| `msg.building` | Building native executable {f}... | مقامی قابل عمل فائل {f} بن رہی ہے... |  |
| `msg.compile_ok` | Compilation finished successfully. | کمپائل کامیابی سے مکمل ہوا۔ |  |
| `msg.compiling` | Compiling {f}... | {f} کمپائل ہو رہا ہے... |  |
| `msg.created` | Created {f} | بنایا گیا: {f} |  |
| `msg.debug` | Debug ({m}): | ڈیبگ ({m}): |  |
| `msg.done` | Done. | مکمل۔ |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | VS Code ایکسٹینشن انسٹال نہیں ہو سکی۔ |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | VS Code ایکسٹینشن {p} میں انسٹال ہو گئی۔ استعمال کے لیے VS Code دوبارہ لوڈ کریں۔ |  |
| `msg.folder_missing` | Folder not found: {f} | فولڈر نہیں ملا: {f} |  |
| `msg.language` | Display language: {l} | ڈسپلے زبان: {l} |  |
| `msg.open_qq` | Open a .gh file first. | پہلے ایک .gh فائل کھولیں۔ |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | ققنوس IDE تیار ہے۔ |  |
| `msg.run_ok` | Program finished successfully. | پروگرام کامیابی سے مکمل ہوا۔ |  |
| `msg.running` | Running {f}: | {f} چل رہا ہے: |  |
| `msg.save_failed` | Could not save {f} | {f} محفوظ نہیں ہو سکا |  |
| `msg.saved` | Saved {f} | محفوظ ہو گیا: {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | کمانڈز پروجیکٹ فولڈر میں چلتی ہیں (10 سیکنڈ حد)۔ |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | پروگرام 10 سیکنڈ بعد خود بخود رک جاتے ہیں۔ |  |
| `palette.placeholder` | Type the name of a command to run. | چلانے کے لیے کمانڈ کا نام لکھیں۔ |  |
| `panel.close` | Close Panel | پینل بند کریں |  |
| `panel.messages` | MESSAGES | پیغامات |  |
| `panel.output` | OUTPUT | آؤٹ پٹ |  |
| `panel.problems` | PROBLEMS | مسائل |  |
| `panel.terminal` | TERMINAL | ٹرمینل |  |
| `problems.none` | No problems have been detected in the workspace. | ورک اسپیس میں کوئی مسئلہ نہیں ملا۔ |  |
| `quickopen.placeholder` | Search files by name | نام سے فائلیں تلاش کریں |  |
| `search.none` | No results found. | کوئی نتیجہ نہیں ملا۔ |  |
| `search.placeholder` | Search | تلاش |  |
| `search.results` | Results: {n} (files: {f}) | نتائج: {n} (فائلیں: {f}) |  |
| `status.errors` | Errors in program | پروگرام میں خرابیاں |  |
| `status.ln_col` | Ln {l}, Col {c} | لائن {l}، کالم {c} |  |
| `status.ready` | Ready | تیار |  |
| `status.spaces` | Spaces: 4 | اسپیس: 4 |  |
| `view.explorer` | EXPLORER | ایکسپلورر |  |
| `view.nothing_built` | Nothing has been built yet. | ابھی تک کچھ نہیں بنایا گیا۔ |  |
| `view.outputs` | BUILD OUTPUTS | بلڈ آؤٹ پٹ |  |
| `view.run` | RUN AND BUILD | چلائیں اور بنائیں |  |
| `view.search` | SEARCH | تلاش |  |
