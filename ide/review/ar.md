# GhOGhNOOS translation review — العربية (ar)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | خطأ داخلي: تسمية غير معرّفة |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | المعامل {1} للدالة «{2}» يجب أن يكون {3} لكنه {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | الدالة «{1}»: عدد المعاملات المتوقع: {2}، المُعطى: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | لا يمكن تخزين قيمة {1} في متغير من النوع {2} |  |
| `check.bad_target` | Invalid assignment target | هدف الإسناد غير صالح |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | نوعا طرفي العامل مختلفان: {1} و {2} (لا يوجد تحويل تلقائي؛ استخدم int() أو float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue مسموحة فقط داخل حلقة |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | الدالة المدمجة «{1}»: عدد المعاملات المتوقع: {2}، المُعطى: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | لا يمكن استنتاج معامل النوع «{1}» من المعاملات |  |
| `check.comparison` | comparison | المقارنة |  |
| `check.cond_bool` | The condition must be Bool, not {1} | يجب أن يكون الشرط Bool وليس {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | النوع المعلن {1} لا يطابق نوع القيمة {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | المعامل «{1}» مكرر |  |
| `check.dup_field` | Field «{1}» is repeated | الحقل «{1}» مكرر |  |
| `check.dup_fn` | Function «{1}» is defined more than once | الدالة «{1}» معرّفة أكثر من مرة |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | المتغير العام «{1}» معرّف أكثر من مرة |  |
| `check.dup_param` | Parameter «{1}» is repeated | المعامل «{1}» مكرر |  |
| `check.dup_type` | Type «{1}» is defined more than once | النوع «{1}» معرّف أكثر من مرة |  |
| `check.dup_variant` | Variant «{1}» is repeated | الحالة «{1}» مكررة |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | القائمة الفارغة بلا نوع؛ اكتب نوعها، مثلاً let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Map الفارغة بلا نوع؛ اكتب نوعها، مثلاً {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float تأخذ معاملًا واحدًا من Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | يجب أن تكون حدود نطاق for من النوع Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | لا يمكن لحلقة for المرور على النوع {1} |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | المتغير «{1}» غير قابل للتغيير؛ عرّفه باستخدام var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | تنفيذ «{1}» للنوع {2} ينقصه التابع «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | التابع «{1}» في تنفيذ «{2}» لا يطابق توقيع trait |  |
| `check.index_type` | The index must be Int, not {1} | يجب أن يكون الفهرس Int، وليس {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int تأخذ معاملًا واحدًا من Int/Float/Bool/Str |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | نوع المعامل «{1}» غير معروف؛ اكتبه، مثلاً (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len تأخذ معاملًا واحدًا من النوع Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | يجب أن يكون شرط الحلقة Bool وليس {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | يجب أن يكون مفتاح Map من النوع Int أو Str أو Bool، وليس {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | يجب أن يكون مفتاح Map من النوع {1}، وليس {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match غير شامل؛ هذه الحالات غير مغطاة: {1} |  |
| `check.match_type` | match is not possible on type {1} | لا يمكن استخدام match على النوع {1} |  |
| `check.match_wild` | match on {1} needs a _ arm | يحتاج match على {1} إلى فرع _ |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | يجب أن تُرجع الدالة «{1}» قيمة {2} في كل المسارات |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | يجب أن تكون عناصر القائمة من النوع نفسه: {1} و {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | لا يمكن استخدام «{1}» إلا على متغير قابل للتغيير (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | لا يحتوي struct «{1}» على حقل باسم «{2}» |  |
| `check.no_fields` | Type {1} has no fields | النوع {1} ليس له حقول |  |
| `check.no_method` | Type {1} has no method named «{2}» | النوع {1} ليس له تابع باسم «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | لا يحتوي enum «{1}» على حالة باسم «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | نوع None غير معروف؛ اكتبه، مثلاً {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» ليست دالة ولا يمكن استدعاؤها |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | النوع {1} لا ينفّذ trait «{2}» |  |
| `check.not_indexable` | Type {1} cannot be indexed | النوع {1} لا يقبل الفهرسة |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | العامل {1} غير معرّف للنوع {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | النمط «{1}» لا يناسب النوع {2} |  |
| `check.print_unit` | A Unit value cannot be printed | لا يمكن طباعة قيمة Unit |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | المتغير «{1}» معرّف مسبقًا في هذا النطاق |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | الاسم «{1}» محجوز لدالة مدمجة |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | نوع Result الكامل غير معروف؛ اكتبه، مثلاً {1} |  |
| `check.return_outside` | return is not allowed outside a function | return غير مسموحة خارج دالة |  |
| `check.return_type` | The function must return {1} but returns {2} | يجب أن تُرجع الدالة {1} لكنها تُرجع {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str تأخذ معاملًا واحدًا فقط (ليس Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | لا يُسمح بـ ? إلا داخل دالة تُرجع Option أو Result |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | نوع خطأ ? ({1}) لا يطابق نوع خطأ الدالة ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | لا يمكن استخدام ? مع النوع {1} |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | النوع «{1}»: عدد معاملات النوع المتوقع: {2}، المُعطى: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | لا يمكن استخدام العامل مع النوع {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | الدالة «{1}» غير معرّفة |  |
| `check.undefined_var` | Variable «{1}» is not defined | المتغير «{1}» غير معرّف |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | لا يمكن تخزين قيمة Unit في متغير |  |
| `check.unknown_trait` | Trait «{1}» is not defined | trait «{1}» غير معرّف |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | الحالة «{1}»: عدد القيم المتوقع: {2}، المُعطى: {3} |  |
| `err.prefix` | error [line {1}]: {2} | خطأ [سطر {1}]: {2} |  |
| `font.invalid` | Invalid font file | ملف خط غير صالح |  |
| `font.missing_table` | The font has no {1} table | لا يحتوي الخط على الجدول {1} |  |
| `font.no_cmap` | The font has no usable cmap | لا يحتوي الخط على cmap صالح |  |
| `font.read_failed` | Could not read font «{1}»: {2} | تعذرت قراءة الخط «{1}»: {2} |  |
| `gen.bool_binary` | Bool binary operator | عامل ثنائي Bool |  |
| `gen.break_outside` | break outside a loop | break خارج حلقة |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | الدالة المدمجة «{1}» (في المفسر فقط حاليًا) |  |
| `gen.continue_outside` | continue outside a loop | continue خارج حلقة |  |
| `gen.float_fn` | the float function | الدالة float |  |
| `gen.float_type` | the Float type | النوع Float |  |
| `gen.fn_missing` | function not found | الدالة غير موجودة |  |
| `gen.globals` | global variables (interpreter only for now) | المتغيرات العامة (في المفسر فقط حاليًا) |  |
| `gen.int_binary` | Int binary operator | عامل ثنائي Int |  |
| `gen.int_conv` | int() on Float and Str | int() على Float و Str |  |
| `gen.internal` | Internal code generator error: {1} | خطأ داخلي في مولد الشيفرة: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len على قيمة ليست Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct و enum و match والقوائم و Map (في المفسر فقط حاليًا) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option و Result والدوال المجهولة و \|> (في المفسر فقط حاليًا) |  |
| `gen.print_type` | printing this type | طباعة هذا النوع |  |
| `gen.rt_div0` | runtime error: division by zero | خطأ وقت التشغيل: قسمة على صفر |  |
| `gen.rt_oom` | runtime error: out of heap memory | خطأ وقت التشغيل: نفدت ذاكرة heap |  |
| `gen.rt_overflow` | runtime error: integer overflow | خطأ وقت التشغيل: فيضان عدد صحيح |  |
| `gen.str_order` | ordering comparison of strings | مقارنة ترتيب النصوص |  |
| `gen.str_type` | str() on this type | str() على هذا النوع |  |
| `gen.unary` | unary operator | عامل أحادي |  |
| `gen.unit_op` | operator on Unit | عامل على Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} غير مدعوم بعد في الواجهة الخلفية الأصلية (استخدم الأمر run) |  |
| `gen.unsupported_word` | unsupported | غير مدعوم |  |
| `gen.var_missing` | variable not found | المتغير غير موجود |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | تسلسل هروب غير معروف: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | عدد عشري غير صالح |  |
| `lex.bad_hex` | Invalid hexadecimal number | عدد سداسي عشري غير صالح |  |
| `lex.bang` | '!' alone is not allowed; use not or != | '!' وحدها غير مسموحة؛ استخدم not أو != |  |
| `lex.dot` | A single '.' is not part of the language yet | النقطة المفردة ليست جزءًا من اللغة بعد |  |
| `lex.extra_paren` | Unexpected closing parenthesis | قوس إغلاق غير متوقع |  |
| `lex.indent` | Indentation does not match any outer level | المسافة البادئة لا تطابق أي مستوى سابق |  |
| `lex.int_too_big` | Integer literal is too large | العدد الصحيح كبير جدًا |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | الأرقام الفارسية/العربية غير مسموحة في الشيفرة؛ استخدم 0-9 (مسموحة داخل النصوص) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» ليست كلمة مفتاحية؛ شيفرة غغنوس مكتوبة بالإنجليزية: استخدم «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | علامات الجدولة غير مسموحة؛ استخدم المسافات |  |
| `lex.unclosed_paren` | Unclosed parenthesis | قوس مفتوح غير مغلق |  |
| `lex.unknown_char` | Unknown character: '{1}' | محرف غير معروف: '{1}' |  |
| `lex.unterminated` | Unterminated string | سلسلة نصية غير مغلقة |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | الدالة المدمجة «{1}» غير منفّذة |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | فشل تشغيل «{1}»: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | أُوقف البرنامج بعد {1} مللي ثانية (انتهت المهلة) |  |
| `main.built` | Built: {1} ({2} bytes) | تم البناء: {1} ({2} بايت) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | الوحدة «{1}» غير موجودة (الملف {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | يمكن أن تحتوي الوحدة «{1}» على تعريفات فقط (fn، struct، enum، global، import) |  |
| `main.no_file` | error: no file path was given | خطأ: لم يُحدَّد مسار ملف |  |
| `main.ok` | OK: no errors found | تم: لا توجد أخطاء |  |
| `main.options` | Options: | الخيارات: |  |
| `main.perm_read` | Reading the permissions failed: {1} | فشلت قراءة الأذونات: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | فشل ضبط إذن التنفيذ: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | لا يمكن قراءة الملف «{1}»: {2} |  |
| `main.thread` | Could not create a thread | تعذر إنشاء خيط |  |
| `main.u_ast` | show the syntax tree | عرض شجرة الصياغة |  |
| `main.u_build` | build a native executable (Linux x86-64) | بناء ملف تنفيذي أصلي (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | عرض الدوال المدمجة |  |
| `main.u_check` | check syntax and types only | فحص الصياغة والأنواع فقط |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | طباعة الأخطاء بالشكل error:LINE: رسالة (للأدوات والبيئة) |  |
| `main.u_lang` | message language: one of 30 language codes (default: GH_LANG or fa) | لغة الرسائل: أحد رموز اللغات الثلاثين (الافتراضي: GH_LANG أو fa) |  |
| `main.u_run` | type-check and run with the interpreter | فحص الأنواع والتشغيل بالمفسر |  |
| `main.u_tokens` | show the tokens | عرض الرموز |  |
| `main.u_version` | show the version | عرض الإصدار |  |
| `main.unknown_cmd` | Unknown command: {1} | أمر غير معروف: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | اللغة «{1}» غير مدعومة؛ اللغات: {2} |  |
| `main.usage` | Usage: | الاستخدام: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | فشلت كتابة «{1}»: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | خطأ [سطر {1}]: تعبير غير صالح: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' بعد اسم المعامل |  |
| `parse.end_of_line` | end of line | نهاية السطر |  |
| `parse.enum_name` | an enum name | اسم enum |  |
| `parse.expected` | Expected {1} but found {2} | كان المتوقع {1} لكن وُجد {2} |  |
| `parse.field_name` | a field name | اسم حقل |  |
| `parse.fn_name` | a function name | اسم دالة |  |
| `parse.global_name` | a global variable name | اسم متغير عام |  |
| `parse.indent` | an indented block | كتلة بمسافة بادئة |  |
| `parse.loop_var` | a loop variable name | اسم متغير الحلقة |  |
| `parse.member_name` | a method or field name | اسم تابع أو حقل |  |
| `parse.module_name` | a module name | اسم وحدة |  |
| `parse.newline_after_colon` | a new line after ':' | سطر جديد بعد ':' |  |
| `parse.param_name` | a parameter name | اسم معامل |  |
| `parse.pattern` | a pattern | نمط |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | يجب أن يكون الطرف الأيمن من \|> استدعاء دالة |  |
| `parse.struct_name` | a struct name | اسم struct |  |
| `parse.trait_name` | a trait name | اسم trait |  |
| `parse.type_name` | a type name | اسم نوع |  |
| `parse.type_param_name` | a type parameter name | اسم معامل نوع |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | النوع «{1}» غير موجود (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | اسم متغير |  |
| `parse.variant_name` | a variant name | اسم حالة |  |
| `plat.closed` | The display connection was closed | أُغلق اتصال العرض |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | فشل الاتصال بالعرض {1}: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | لا توجد نافذة أو لوحة رسم مفتوحة بعد (استدعِ win_open أو canvas_open أولًا) |  |
| `plat.no_display` | The DISPLAY variable is not set | المتغير DISPLAY غير مضبوط |  |
| `plat.no_window` | The window is not open | النافذة غير مفتوحة |  |
| `plat.refused` | The display refused the connection: {1} | رفض العرض الاتصال: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | فشل الإرسال إلى العرض: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | تحذير: تعذر فتح نافذة ({1})؛ المتابعة بلوحة رسم خارج الشاشة |  |
| `plat.x11_error` | X11 error code {1} | خطأ X11 رمز {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | مقطع PNG مبتور |  |
| `png.bad_color` | Unknown PNG color type | نوع ألوان PNG غير معروف |  |
| `png.bad_data` | Invalid PNG data | بيانات PNG غير صالحة |  |
| `png.bad_filter` | Invalid PNG filter | مرشح PNG غير صالح |  |
| `png.not_png` | Not a PNG file | ليس ملف PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | يُدعم فقط PNG بعمق 8 بت دون تشابك |  |
| `png.short` | Image data is too short | بيانات الصورة قصيرة جدًا |  |
| `rt.bad_conv` | invalid conversion | تحويل غير صالح |  |
| `rt.bad_op` | invalid operator (internal error) | عامل غير صالح (خطأ داخلي) |  |
| `rt.bad_types` | incompatible types (internal error) | أنواع غير متوافقة (خطأ داخلي) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | عامل أحادي غير صالح (خطأ داخلي) |  |
| `rt.div0` | division by zero | قسمة على صفر |  |
| `rt.expect_bool` | internal error: expected Bool | خطأ داخلي: كان المتوقع Bool |  |
| `rt.expect_int` | internal error: expected Int | خطأ داخلي: كان المتوقع Int |  |
| `rt.index` | Index {1} is out of range (length {2}) | الفهرس {1} خارج النطاق (الطول {2}) |  |
| `rt.len_str` | len only works on Str | len تعمل على Str فقط |  |
| `rt.no_key` | Key {1} is not in the Map | المفتاح {1} غير موجود في Map |  |
| `rt.overflow` | integer overflow | فيضان عدد صحيح |  |
| `rt.pop_empty` | pop is not possible on an empty list | لا يمكن تنفيذ pop على قائمة فارغة |  |
| `rt.prefix` | runtime error [line {1}]: {2} | خطأ وقت التشغيل [سطر {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | باقي القسمة على صفر |  |
| `rt.stack` | Recursion is too deep (stack overflow) | التداخل عميق جدًا (فيضان المكدس) |  |
| `rt.str_to_float` | The string cannot be converted to Float | لا يمكن تحويل النص إلى Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | لا يمكن تحويل النص إلى Int |  |
| `rt.undefined_fn` | undefined function | دالة غير معرّفة |  |
| `rt.undefined_var` | undefined variable | متغير غير معرّف |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap على Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | لا يمكن تنفيذ unwrap على None |  |
| `zlib.bad_block` | Invalid block type | نوع كتلة غير صالح |  |
| `zlib.bad_distance` | Invalid distance | مسافة غير صالحة |  |
| `zlib.bad_huffman` | Invalid Huffman code | رمز هوفمان غير صالح |  |
| `zlib.bad_length` | Invalid length | طول غير صالح |  |
| `zlib.distance_far` | Distance points before the start of the data | المسافة تشير إلى ما قبل بداية البيانات |  |
| `zlib.repeat` | Repeat code without a previous length | رمز تكرار دون طول سابق |  |
| `zlib.stored_short` | Truncated stored block | كتلة مخزنة مبتورة |  |
| `zlib.truncated` | Compressed data is truncated | البيانات المضغوطة مبتورة |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | مترجم غغنوس |  |
| `cmd.about` | About | حول |  |
| `cmd.ast` | Show Syntax Tree | عرض شجرة البناء |  |
| `cmd.build` | Build Native Executable | بناء ملف تنفيذي أصلي |  |
| `cmd.change_language` | Change Display Language | تغيير لغة العرض |  |
| `cmd.clear_terminal` | Clear Terminal | مسح الطرفية |  |
| `cmd.close_editor` | Close Editor | إغلاق المحرر |  |
| `cmd.command_palette` | Command Palette... | لوحة الأوامر... |  |
| `cmd.compile` | Compile | ترجمة |  |
| `cmd.copy` | Copy | نسخ |  |
| `cmd.cut` | Cut | قص |  |
| `cmd.delete_line` | Delete Line | حذف السطر |  |
| `cmd.exit` | Exit | خروج |  |
| `cmd.explorer` | Explorer | المستكشف |  |
| `cmd.find` | Find | بحث |  |
| `cmd.go_to_line` | Go to Line... | الانتقال إلى سطر... |  |
| `cmd.install_extension` | Install VS Code Extension | تثبيت إضافة VS Code |  |
| `cmd.language_guide` | Language Guide | دليل اللغة |  |
| `cmd.maximize` | Maximize Window | تكبير النافذة |  |
| `cmd.move_line_down` | Move Line Down | نقل السطر لأسفل |  |
| `cmd.move_line_up` | Move Line Up | نقل السطر لأعلى |  |
| `cmd.new_file` | New File | ملف جديد |  |
| `cmd.new_terminal` | New Terminal | طرفية جديدة |  |
| `cmd.open_folder` | Open Folder... | فتح مجلد... |  |
| `cmd.paste` | Paste | لصق |  |
| `cmd.quick_open` | Go to File... | الانتقال إلى ملف... |  |
| `cmd.redo` | Redo | إعادة |  |
| `cmd.replace` | Replace | استبدال |  |
| `cmd.reset_zoom` | Reset Zoom | إعادة تعيين التكبير |  |
| `cmd.run` | Run Program | تشغيل البرنامج |  |
| `cmd.run_view` | Run and Build | التشغيل والبناء |  |
| `cmd.samples` | Sample Code | أمثلة برمجية |  |
| `cmd.save` | Save | حفظ |  |
| `cmd.save_all` | Save All | حفظ الكل |  |
| `cmd.search` | Search | بحث |  |
| `cmd.select_all` | Select All | تحديد الكل |  |
| `cmd.settings` | Open Settings File | فتح ملف الإعدادات |  |
| `cmd.toggle_comment` | Toggle Line Comment | تبديل تعليق السطر |  |
| `cmd.toggle_minimap` | Toggle Minimap | إظهار/إخفاء الخريطة المصغرة |  |
| `cmd.toggle_panel` | Toggle Panel | إظهار/إخفاء اللوحة |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | إظهار/إخفاء الشريط الجانبي |  |
| `cmd.tokens` | Show Tokens | عرض الرموز |  |
| `cmd.undo` | Undo | تراجع |  |
| `cmd.zoom_in` | Zoom In | تكبير |  |
| `cmd.zoom_out` | Zoom Out | تصغير |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | افتح ملفًا من المستكشف أو اضغط Ctrl+N لإنشاء ملف. |  |
| `explorer.collapse` | Collapse Folders in Explorer | طي المجلدات في المستكشف |  |
| `explorer.refresh` | Refresh Explorer | تحديث المستكشف |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | دعم لغة غغنوس: تلوين الشيفرة والمقتطفات والأقواس وأيقونات الملفات. |  |
| `find.none` | No results | لا توجد نتائج |  |
| `find.of` | {i} of {n} | {i} من {n} |  |
| `find.placeholder` | Find | بحث |  |
| `find.replace_placeholder` | Replace | استبدال |  |
| `folder.placeholder` | Type a folder path and press Enter. | اكتب مسار المجلد واضغط Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | اكتب رقم سطر بين 1 و {n}. |  |
| `lang.placeholder` | Select Display Language | اختر لغة العرض |  |
| `menu.edit` | Edit | تحرير |  |
| `menu.file` | File | ملف |  |
| `menu.go` | Go | انتقال |  |
| `menu.help` | Help | مساعدة |  |
| `menu.run` | Run | تشغيل |  |
| `menu.selection` | Selection | تحديد |  |
| `menu.terminal` | Terminal | الطرفية |  |
| `menu.view` | View | عرض |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | غغنوس لغة برمجة. هذه البيئة مكتوبة بالكامل بلغة غغنوس. |  |
| `msg.build_ok` | Executable created: {f} | تم إنشاء الملف التنفيذي: {f} |  |
| `msg.building` | Building native executable {f}... | جارٍ بناء الملف التنفيذي الأصلي {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | اكتملت الترجمة بنجاح. |  |
| `msg.compiling` | Compiling {f}... | جارٍ ترجمة {f}... |  |
| `msg.created` | Created {f} | تم الإنشاء: {f} |  |
| `msg.debug` | Debug ({m}): | تصحيح ({m}): |  |
| `msg.done` | Done. | تم. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | فشل تثبيت إضافة VS Code. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | تم تثبيت إضافة VS Code في {p}. أعد تحميل VS Code لاستخدامها. |  |
| `msg.folder_missing` | Folder not found: {f} | المجلد غير موجود: {f} |  |
| `msg.language` | Display language: {l} | لغة العرض: {l} |  |
| `msg.open_qq` | Open a .gh file first. | افتح ملف .gh أولاً. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | بيئة غغنوس جاهزة. |  |
| `msg.run_ok` | Program finished successfully. | انتهى البرنامج بنجاح. |  |
| `msg.running` | Running {f}: | تشغيل {f}: |  |
| `msg.save_failed` | Could not save {f} | تعذر حفظ {f} |  |
| `msg.saved` | Saved {f} | تم الحفظ: {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | تُنفذ الأوامر في مجلد المشروع (حد 10 ثوانٍ). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | تتوقف البرامج تلقائيًا بعد 10 ثوانٍ. |  |
| `palette.placeholder` | Type the name of a command to run. | اكتب اسم الأمر المراد تشغيله. |  |
| `panel.close` | Close Panel | إغلاق اللوحة |  |
| `panel.messages` | MESSAGES | الرسائل |  |
| `panel.output` | OUTPUT | المخرجات |  |
| `panel.problems` | PROBLEMS | المشكلات |  |
| `panel.terminal` | TERMINAL | الطرفية |  |
| `problems.none` | No problems have been detected in the workspace. | لم يتم اكتشاف أي مشكلات في مساحة العمل. |  |
| `quickopen.placeholder` | Search files by name | البحث عن الملفات بالاسم |  |
| `search.none` | No results found. | لم يتم العثور على نتائج. |  |
| `search.placeholder` | Search | بحث |  |
| `search.results` | Results: {n} (files: {f}) | النتائج: {n} (الملفات: {f}) |  |
| `status.errors` | Errors in program | أخطاء في البرنامج |  |
| `status.ln_col` | Ln {l}, Col {c} | سطر {l}، عمود {c} |  |
| `status.ready` | Ready | جاهز |  |
| `status.spaces` | Spaces: 4 | المسافات: 4 |  |
| `view.explorer` | EXPLORER | المستكشف |  |
| `view.nothing_built` | Nothing has been built yet. | لم يتم بناء أي شيء بعد. |  |
| `view.outputs` | BUILD OUTPUTS | مخرجات البناء |  |
| `view.run` | RUN AND BUILD | التشغيل والبناء |  |
| `view.search` | SEARCH | بحث |  |
