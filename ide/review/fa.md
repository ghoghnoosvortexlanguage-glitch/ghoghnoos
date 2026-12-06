# GhOGhNOOS translation review — فارسی (fa)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | خطای داخلی: برچسب بدون تعریف |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | آرگومان {1} تابع «{2}» باید {3} باشد ولی {4} است |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | تابع «{1}» {2} آرگومان می‌خواهد ولی {3} داده شد |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | نمی‌توان مقدار {1} را در متغیر {2} گذاشت |  |
| `check.bad_target` | Invalid assignment target | مقصد انتساب نامعتبر است |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | نوع دو طرف عملگر یکی نیست: {1} و {2} (تبدیل خودکار وجود ندارد؛ از int() یا float() استفاده کنید) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue فقط داخل حلقه مجاز است |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | تابع داخلی «{1}» {2} آرگومان می‌خواهد ولی {3} داده شد |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | نوع پارامتر «{1}» از آرگومان‌ها معلوم نمی‌شود |  |
| `check.comparison` | comparison | مقایسه |  |
| `check.cond_bool` | The condition must be Bool, not {1} | شرط باید Bool باشد، نه {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | نوع اعلام‌شده {1} با نوع مقدار {2} نمی‌خواند |  |
| `check.dup_arg` | Argument «{1}» is repeated | آرگومان «{1}» تکراری است |  |
| `check.dup_field` | Field «{1}» is repeated | فیلد «{1}» تکراری است |  |
| `check.dup_fn` | Function «{1}» is defined more than once | تابع «{1}» دوباره تعریف شده است |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | متغیر سراسری «{1}» دوباره تعریف شده است |  |
| `check.dup_param` | Parameter «{1}» is repeated | پارامتر «{1}» تکراری است |  |
| `check.dup_type` | Type «{1}» is defined more than once | نوع «{1}» دوباره تعریف شده است |  |
| `check.dup_variant` | Variant «{1}» is repeated | حالت «{1}» تکراری است |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | فهرست خالی نوع ندارد؛ نوعش را بنویسید، مثلاً let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Map خالی نوع ندارد؛ نوعش را بنویسید، مثلاً {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float یک آرگومان Int/Float/Str می‌گیرد |  |
| `check.for_range` | The bounds of a for range must be Int | ابتدا و انتهای بازه‌ی for باید Int باشند |  |
| `check.for_type` | A for loop cannot iterate over type {1} | حلقه‌ی for روی نوع {1} ممکن نیست |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | متغیر «{1}» تغییرناپذیر است؛ با var تعریفش کنید |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | پیاده‌سازی «{1}» برای {2} متد «{3}» را ندارد |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | متد «{1}» در پیاده‌سازی «{2}» با امضای رابط نمی‌خواند |  |
| `check.index_type` | The index must be Int, not {1} | اندیس باید Int باشد، نه {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int یک آرگومان Int/Float/Bool/Str می‌گیرد |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | نوع پارامتر «{1}» معلوم نیست؛ نوعش را بنویسید، مثلاً (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len فقط یک آرگومان Str می‌گیرد |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | شرط حلقه باید Bool باشد، نه {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | کلید Map باید Int، Str یا Bool باشد، نه {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | کلید Map باید {1} باشد، نه {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match کامل نیست؛ این حالت‌ها پوشش داده نشده‌اند: {1} |  |
| `check.match_type` | match is not possible on type {1} | match روی نوع {1} ممکن نیست |  |
| `check.match_wild` | match on {1} needs a _ arm | match روی {1} به شاخه‌ی _ نیاز دارد |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | تابع «{1}» باید در همه‌ی مسیرها مقدار {2} برگرداند |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | عضوهای فهرست باید هم‌نوع باشند: {1} و {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» را فقط روی متغیر تغییرپذیر (var) می‌توان انجام داد |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | ساختار «{1}» فیلدی به نام «{2}» ندارد |  |
| `check.no_fields` | Type {1} has no fields | نوع {1} فیلد ندارد |  |
| `check.no_method` | Type {1} has no method named «{2}» | نوع {1} متدی به نام «{2}» ندارد |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | شمارش «{1}» حالتی به نام «{2}» ندارد |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | نوع None معلوم نیست؛ نوعش را بنویسید، مثلاً {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» تابع نیست و نمی‌توان صدایش زد |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | نوع {1} رابط «{2}» را پیاده نکرده است |  |
| `check.not_indexable` | Type {1} cannot be indexed | نوع {1} اندیس‌پذیر نیست |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | عملگر {1} روی نوع {2} تعریف نشده است |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | الگوی «{1}» با نوع {2} نمی‌خواند |  |
| `check.print_unit` | A Unit value cannot be printed | نمی‌توان مقدار Unit را چاپ کرد |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | متغیر «{1}» در همین محدوده قبلاً تعریف شده است |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | نام «{1}» برای تابع داخلی رزرو شده است |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | نوع کامل Result معلوم نیست؛ نوعش را بنویسید، مثلاً {1} |  |
| `check.return_outside` | return is not allowed outside a function | return خارج از تابع مجاز نیست |  |
| `check.return_type` | The function must return {1} but returns {2} | تابع باید {1} برگرداند ولی {2} برگردانده شد |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str دقیقاً یک آرگومان (غیر Unit) می‌گیرد |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? فقط درون تابعی مجاز است که Option یا Result برمی‌گرداند |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | نوع خطای ? ({1}) با نوع خطای تابع ({2}) نمی‌خواند |  |
| `check.try_type` | ? cannot be used on type {1} | ? روی نوع {1} ممکن نیست |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | نوع «{1}»: تعداد پارامترهای نوع لازم {2}، داده‌شده {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | عملگر روی نوع {1} قابل استفاده نیست |  |
| `check.undefined_fn` | Function «{1}» is not defined | تابع «{1}» تعریف نشده است |  |
| `check.undefined_var` | Variable «{1}» is not defined | متغیر «{1}» تعریف نشده است |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | مقدار Unit را نمی‌توان در متغیر گذاشت |  |
| `check.unknown_trait` | Trait «{1}» is not defined | رابط «{1}» تعریف نشده است |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | حالت «{1}»: تعداد مقدارهای لازم {2}، داده‌شده {3} |  |
| `err.prefix` | error [line {1}]: {2} | خطا [خط {1}]: {2} |  |
| `font.invalid` | Invalid font file | فایل فونت نامعتبر |  |
| `font.missing_table` | The font has no {1} table | جدول {1} در فونت نیست |  |
| `font.no_cmap` | The font has no usable cmap | cmap مناسب در فونت نیست |  |
| `font.read_failed` | Could not read font «{1}»: {2} | فونت «{1}» خوانده نشد: {2} |  |
| `gen.bool_binary` | Bool binary operator | عملگر دودویی Bool |  |
| `gen.break_outside` | break outside a loop | break خارج از حلقه |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | تابع داخلی «{1}» (فعلاً فقط در مفسر) |  |
| `gen.continue_outside` | continue outside a loop | continue خارج از حلقه |  |
| `gen.float_fn` | the float function | تابع float |  |
| `gen.float_type` | the Float type | نوع Float |  |
| `gen.fn_missing` | function not found | تابع پیدا نشد |  |
| `gen.globals` | global variables (interpreter only for now) | متغیر سراسری (فعلاً فقط در مفسر) |  |
| `gen.int_binary` | Int binary operator | عملگر دودویی Int |  |
| `gen.int_conv` | int() on Float and Str | int() روی Float و Str |  |
| `gen.internal` | Internal code generator error: {1} | خطای داخلی کدساز: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len روی غیر Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct، enum، match، فهرست و Map (فعلاً فقط در مفسر) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option، Result، تابع بی‌نام و \|> (فعلاً فقط در مفسر) |  |
| `gen.print_type` | printing this type | چاپ این نوع |  |
| `gen.rt_div0` | runtime error: division by zero | خطای زمان اجرا: تقسیم بر صفر |  |
| `gen.rt_oom` | runtime error: out of heap memory | خطای زمان اجرا: حافظه‌ی heap تمام شد |  |
| `gen.rt_overflow` | runtime error: integer overflow | خطای زمان اجرا: سرریز عدد صحیح |  |
| `gen.str_order` | ordering comparison of strings | مقایسه‌ی ترتیبی رشته‌ها |  |
| `gen.str_type` | str() on this type | str() روی این نوع |  |
| `gen.unary` | unary operator | عملگر یکانی |  |
| `gen.unit_op` | operator on Unit | عملگر روی Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} هنوز در backend بومی پشتیبانی نمی‌شود (با دستور run اجرا کنید) |  |
| `gen.unsupported_word` | unsupported | پشتیبانی‌نشده |  |
| `gen.var_missing` | variable not found | متغیر پیدا نشد |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | escape ناشناخته: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | عدد اعشاری نامعتبر |  |
| `lex.bad_hex` | Invalid hexadecimal number | عدد شانزده‌شانزدهی نامعتبر |  |
| `lex.bang` | '!' alone is not allowed; use not or != | نویسه '!' به‌تنهایی مجاز نیست؛ از not یا != استفاده کنید |  |
| `lex.dot` | A single '.' is not part of the language yet | نقطه‌ی تکی هنوز در زبان تعریف نشده است |  |
| `lex.extra_paren` | Unexpected closing parenthesis | پرانتز بسته اضافی |  |
| `lex.indent` | Indentation does not match any outer level | تورفتگی ناسازگار با سطوح قبلی |  |
| `lex.int_too_big` | Integer literal is too large | عدد صحیح خیلی بزرگ است |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | رقم فارسی/عربی در کد مجاز نیست؛ از رقم لاتین (0-9) استفاده کنید (درون رشته مجاز است) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | کلمه‌ی کلیدی «{1}» در زبان نیست؛ کد غغنوس انگلیسی است: از «{2}» استفاده کنید |  |
| `lex.tab` | Tabs are not allowed; use spaces | استفاده از Tab مجاز نیست؛ از فاصله استفاده کنید |  |
| `lex.unclosed_paren` | Unclosed parenthesis | پرانتز باز بسته نشده است |  |
| `lex.unknown_char` | Unknown character: '{1}' | نویسه‌ی ناشناخته: '{1}' |  |
| `lex.unterminated` | Unterminated string | رشته بسته نشده است |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | تابع داخلی «{1}» پیاده نشده است |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | اجرای «{1}» ناموفق بود: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | برنامه بعد از {1} میلی‌ثانیه متوقف شد (مهلت تمام شد) |  |
| `main.built` | Built: {1} ({2} bytes) | ساخته شد: {1} ({2} بایت) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | ماژول «{1}» پیدا نشد (فایل {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | ماژول «{1}» فقط می‌تواند تعریف داشته باشد (fn، struct، enum، global، import) |  |
| `main.no_file` | error: no file path was given | خطا: مسیر فایل داده نشده است |  |
| `main.ok` | OK: no errors found | درست است: خطایی پیدا نشد |  |
| `main.options` | Options: | گزینه‌ها: |  |
| `main.perm_read` | Reading the permissions failed: {1} | خواندن مجوزها ناموفق بود: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | تنظیم مجوز اجرا ناموفق بود: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | نمی‌توان فایل «{1}» را خواند: {2} |  |
| `main.thread` | Could not create a thread | ساخت ریسه ناموفق بود |  |
| `main.u_ast` | show the syntax tree | نمایش درخت نحو |  |
| `main.u_build` | build a native executable (Linux x86-64) | ساخت فایل اجرایی بومی (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | فهرست توابع داخلی |  |
| `main.u_check` | check syntax and types only | فقط بررسی نحو و نوع |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | خطاها به شکل error:LINE: پیام (برای ابزارها و محیط) |  |
| `main.u_lang` | message language: one of 30 language codes (default: GH_LANG or fa) | زبان پیام‌ها: یکی از ۳۰ کد زبان (پیش‌فرض: GH_LANG یا fa) |  |
| `main.u_run` | type-check and run with the interpreter | بررسی نوع و اجرا با مفسر |  |
| `main.u_tokens` | show the tokens | نمایش توکن‌ها |  |
| `main.u_version` | show the version | نمایش نسخه |  |
| `main.unknown_cmd` | Unknown command: {1} | دستور ناشناخته: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | زبان «{1}» پشتیبانی نمی‌شود؛ زبان‌ها: {2} |  |
| `main.usage` | Usage: | استفاده: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | نوشتن «{1}» ناموفق بود: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | خطا [خط {1}]: عبارت نامعتبر: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' بعد از نام پارامتر |  |
| `parse.end_of_line` | end of line | پایان خط |  |
| `parse.enum_name` | an enum name | نام شمارش |  |
| `parse.expected` | Expected {1} but found {2} | انتظار {1} بود ولی {2} دیده شد |  |
| `parse.field_name` | a field name | نام فیلد |  |
| `parse.fn_name` | a function name | نام تابع |  |
| `parse.global_name` | a global variable name | نام متغیر سراسری |  |
| `parse.indent` | an indented block | تورفتگی |  |
| `parse.loop_var` | a loop variable name | نام متغیر حلقه |  |
| `parse.member_name` | a method or field name | نام متد یا فیلد |  |
| `parse.module_name` | a module name | نام ماژول |  |
| `parse.newline_after_colon` | a new line after ':' | خط جدید بعد از ':' |  |
| `parse.param_name` | a parameter name | نام پارامتر |  |
| `parse.pattern` | a pattern | الگو |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | سمت راست \|> باید فراخوانی تابع باشد |  |
| `parse.struct_name` | a struct name | نام ساختار |  |
| `parse.trait_name` | a trait name | نام رابط |  |
| `parse.type_name` | a type name | نام نوع |  |
| `parse.type_param_name` | a type parameter name | نام پارامتر نوع |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | نوع «{1}» وجود ندارد (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | نام متغیر |  |
| `parse.variant_name` | a variant name | نام حالت |  |
| `plat.closed` | The display connection was closed | اتصال نمایشگر بسته شد |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | اتصال به نمایشگر {1} ناموفق: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | هنوز پنجره یا بومی باز نشده است (اول win_open یا canvas_open) |  |
| `plat.no_display` | The DISPLAY variable is not set | متغیر DISPLAY تنظیم نشده است |  |
| `plat.no_window` | The window is not open | پنجره باز نیست |  |
| `plat.refused` | The display refused the connection: {1} | نمایشگر اتصال را نپذیرفت: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | ارسال به نمایشگر ناموفق: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | هشدار: پنجره باز نشد ({1}); بوم بدون پنجره ادامه می‌دهد |  |
| `plat.x11_error` | X11 error code {1} | خطای X11 کد {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | قطعه‌ی PNG ناقص |  |
| `png.bad_color` | Unknown PNG color type | نوع رنگ PNG ناشناخته |  |
| `png.bad_data` | Invalid PNG data | داده‌ی PNG نامعتبر |  |
| `png.bad_filter` | Invalid PNG filter | فیلتر PNG نامعتبر |  |
| `png.not_png` | Not a PNG file | فایل PNG نیست |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | فقط PNG هشت‌بیتی بدون interlace پشتیبانی می‌شود |  |
| `png.short` | Image data is too short | داده‌ی تصویر کوتاه است |  |
| `rt.bad_conv` | invalid conversion | تبدیل نامعتبر |  |
| `rt.bad_op` | invalid operator (internal error) | عملگر نامعتبر (خطای داخلی) |  |
| `rt.bad_types` | incompatible types (internal error) | نوع‌های ناسازگار (خطای داخلی) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | عملگر یکانی نامعتبر (خطای داخلی) |  |
| `rt.div0` | division by zero | تقسیم بر صفر |  |
| `rt.expect_bool` | internal error: expected Bool | خطای داخلی: انتظار Bool |  |
| `rt.expect_int` | internal error: expected Int | خطای داخلی: انتظار Int |  |
| `rt.index` | Index {1} is out of range (length {2}) | اندیس {1} بیرون از محدوده است (طول {2}) |  |
| `rt.len_str` | len only works on Str | len فقط روی Str |  |
| `rt.no_key` | Key {1} is not in the Map | کلید {1} در Map نیست |  |
| `rt.overflow` | integer overflow | سرریز عدد صحیح |  |
| `rt.pop_empty` | pop is not possible on an empty list | pop روی فهرست خالی ممکن نیست |  |
| `rt.prefix` | runtime error [line {1}]: {2} | خطای زمان اجرا [خط {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | باقی‌مانده‌ی تقسیم بر صفر |  |
| `rt.stack` | Recursion is too deep (stack overflow) | عمق بازگشت بیش از حد مجاز است (سرریز پشته) |  |
| `rt.str_to_float` | The string cannot be converted to Float | رشته را نمی‌توان به Float تبدیل کرد |  |
| `rt.str_to_int` | The string cannot be converted to Int | رشته را نمی‌توان به Int تبدیل کرد |  |
| `rt.undefined_fn` | undefined function | تابع تعریف نشده |  |
| `rt.undefined_var` | undefined variable | متغیر تعریف نشده |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap روی Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | unwrap روی None ممکن نیست |  |
| `zlib.bad_block` | Invalid block type | نوع بلوک نامعتبر |  |
| `zlib.bad_distance` | Invalid distance | فاصله نامعتبر |  |
| `zlib.bad_huffman` | Invalid Huffman code | کد هافمن نامعتبر |  |
| `zlib.bad_length` | Invalid length | طول نامعتبر |  |
| `zlib.distance_far` | Distance points before the start of the data | فاصله بیرون از داده |  |
| `zlib.repeat` | Repeat code without a previous length | تکرار بدون طول قبلی |  |
| `zlib.stored_short` | Truncated stored block | بلوک ذخیره‌شده ناقص |  |
| `zlib.truncated` | Compressed data is truncated | داده‌ی فشرده ناقص است |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | کامپایلر غغنوس |  |
| `cmd.about` | About | درباره |  |
| `cmd.ast` | Show Syntax Tree | نمایش درخت نحو |  |
| `cmd.build` | Build Native Executable | ساخت فایل اجرایی بومی |  |
| `cmd.change_language` | Change Display Language | تغییر زبان نمایش |  |
| `cmd.clear_terminal` | Clear Terminal | پاک کردن پایانه |  |
| `cmd.close_editor` | Close Editor | بستن ویرایشگر |  |
| `cmd.command_palette` | Command Palette... | فهرست فرمان‌ها... |  |
| `cmd.compile` | Compile | کامپایل |  |
| `cmd.copy` | Copy | کپی |  |
| `cmd.cut` | Cut | برش |  |
| `cmd.delete_line` | Delete Line | حذف خط |  |
| `cmd.exit` | Exit | خروج |  |
| `cmd.explorer` | Explorer | کاوشگر |  |
| `cmd.find` | Find | یافتن |  |
| `cmd.go_to_line` | Go to Line... | رفتن به خط... |  |
| `cmd.install_extension` | Install VS Code Extension | نصب اکستنشن VS Code |  |
| `cmd.language_guide` | Language Guide | راهنمای زبان |  |
| `cmd.maximize` | Maximize Window | بزرگ کردن پنجره |  |
| `cmd.move_line_down` | Move Line Down | انتقال خط به پایین |  |
| `cmd.move_line_up` | Move Line Up | انتقال خط به بالا |  |
| `cmd.new_file` | New File | فایل جدید |  |
| `cmd.new_terminal` | New Terminal | پایانه‌ی جدید |  |
| `cmd.open_folder` | Open Folder... | باز کردن پوشه... |  |
| `cmd.paste` | Paste | چسباندن |  |
| `cmd.quick_open` | Go to File... | رفتن به فایل... |  |
| `cmd.redo` | Redo | ازنو |  |
| `cmd.replace` | Replace | جایگزینی |  |
| `cmd.reset_zoom` | Reset Zoom | بازنشانی اندازه |  |
| `cmd.run` | Run Program | اجرای برنامه |  |
| `cmd.run_view` | Run and Build | اجرا و ساخت |  |
| `cmd.samples` | Sample Code | نمونه کدها |  |
| `cmd.save` | Save | ذخیره |  |
| `cmd.save_all` | Save All | ذخیره‌ی همه |  |
| `cmd.search` | Search | جستجو |  |
| `cmd.select_all` | Select All | انتخاب همه |  |
| `cmd.settings` | Open Settings File | باز کردن فایل تنظیمات |  |
| `cmd.toggle_comment` | Toggle Line Comment | تغییر توضیح خط |  |
| `cmd.toggle_minimap` | Toggle Minimap | نمایش/پنهان نقشه‌ی کوچک |  |
| `cmd.toggle_panel` | Toggle Panel | نمایش/پنهان پنل |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | نمایش/پنهان نوار کناری |  |
| `cmd.tokens` | Show Tokens | نمایش توکن‌ها |  |
| `cmd.undo` | Undo | واگرد |  |
| `cmd.zoom_in` | Zoom In | بزرگ‌نمایی |  |
| `cmd.zoom_out` | Zoom Out | کوچک‌نمایی |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | یک فایل را از کاوشگر باز کنید یا Ctrl+N را برای ساخت فایل بزنید. |  |
| `explorer.collapse` | Collapse Folders in Explorer | بستن پوشه‌ها در کاوشگر |  |
| `explorer.refresh` | Refresh Explorer | تازه‌سازی کاوشگر |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | پشتیبانی زبان غغنوس: رنگ‌آمیزی کد، تکه‌کدها، پرانتزها و آیکون فایل. |  |
| `find.none` | No results | نتیجه‌ای نیست |  |
| `find.of` | {i} of {n} | {i} از {n} |  |
| `find.placeholder` | Find | یافتن |  |
| `find.replace_placeholder` | Replace | جایگزینی |  |
| `folder.placeholder` | Type a folder path and press Enter. | مسیر پوشه را بنویسید و Enter بزنید. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | شماره‌ی خطی بین ۱ و {n} بنویسید. |  |
| `lang.placeholder` | Select Display Language | انتخاب زبان نمایش |  |
| `menu.edit` | Edit | ویرایش |  |
| `menu.file` | File | فایل |  |
| `menu.go` | Go | برو |  |
| `menu.help` | Help | راهنما |  |
| `menu.run` | Run | اجرا |  |
| `menu.selection` | Selection | انتخاب |  |
| `menu.terminal` | Terminal | پایانه |  |
| `menu.view` | View | نما |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | غغنوس یک زبان برنامه‌نویسی است. این محیط کامل با خود غغنوس نوشته شده است. |  |
| `msg.build_ok` | Executable created: {f} | فایل اجرایی ساخته شد: {f} |  |
| `msg.building` | Building native executable {f}... | در حال ساخت فایل اجرایی بومی {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | کامپایل با موفقیت انجام شد. |  |
| `msg.compiling` | Compiling {f}... | در حال کامپایل {f}... |  |
| `msg.created` | Created {f} | ساخته شد: {f} |  |
| `msg.debug` | Debug ({m}): | اشکال‌زدایی ({m}): |  |
| `msg.done` | Done. | پایان. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | نصب اکستنشن VS Code ناموفق بود. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | اکستنشن VS Code در {p} نصب شد. VS Code را دوباره بارگذاری کنید. |  |
| `msg.folder_missing` | Folder not found: {f} | پوشه پیدا نشد: {f} |  |
| `msg.language` | Display language: {l} | زبان نمایش: {l} |  |
| `msg.open_qq` | Open a .gh file first. | اول یک فایل .gh باز کنید. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | محیط غغنوس آماده است. |  |
| `msg.run_ok` | Program finished successfully. | اجرا با موفقیت تمام شد. |  |
| `msg.running` | Running {f}: | اجرای {f}: |  |
| `msg.save_failed` | Could not save {f} | ذخیره‌ی {f} ناموفق بود |  |
| `msg.saved` | Saved {f} | ذخیره شد: {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | فرمان‌ها در پوشه‌ی پروژه اجرا می‌شوند (محدودیت ۱۰ ثانیه). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | برنامه‌ها بعد از ۱۰ ثانیه خودکار متوقف می‌شوند. |  |
| `palette.placeholder` | Type the name of a command to run. | نام فرمانی را که می‌خواهید اجرا شود بنویسید. |  |
| `panel.close` | Close Panel | بستن پنل |  |
| `panel.messages` | MESSAGES | پیام‌ها |  |
| `panel.output` | OUTPUT | خروجی |  |
| `panel.problems` | PROBLEMS | مشکلات |  |
| `panel.terminal` | TERMINAL | پایانه |  |
| `problems.none` | No problems have been detected in the workspace. | هیچ مشکلی در پروژه پیدا نشد. |  |
| `quickopen.placeholder` | Search files by name | جستجوی فایل با نام |  |
| `search.none` | No results found. | نتیجه‌ای پیدا نشد. |  |
| `search.placeholder` | Search | جستجو |  |
| `search.results` | Results: {n} (files: {f}) | نتیجه‌ها: {n} (فایل‌ها: {f}) |  |
| `status.errors` | Errors in program | خطا در برنامه |  |
| `status.ln_col` | Ln {l}, Col {c} | سطر {l}، ستون {c} |  |
| `status.ready` | Ready | آماده به کار |  |
| `status.spaces` | Spaces: 4 | فاصله: ۴ |  |
| `view.explorer` | EXPLORER | کاوشگر |  |
| `view.nothing_built` | Nothing has been built yet. | هنوز چیزی ساخته نشده است. |  |
| `view.outputs` | BUILD OUTPUTS | خروجی‌های ساخت |  |
| `view.run` | RUN AND BUILD | اجرا و ساخت |  |
| `view.search` | SEARCH | جستجو |  |
