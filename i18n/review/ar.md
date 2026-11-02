# Qoqnoos translation review — العربية (ar)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (150)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | خطأ داخلي: تسمية غير معرّفة |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | المعامل {1} للدالة «{2}» يجب أن يكون {3} لكنه {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | الدالة «{1}»: عدد المعاملات المتوقع: {2}، المُعطى: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | لا يمكن تخزين قيمة {1} في متغير من النوع {2} |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | نوعا طرفي العامل مختلفان: {1} و {2} (لا يوجد تحويل تلقائي؛ استخدم int() أو float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue مسموحة فقط داخل حلقة |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | الدالة المدمجة «{1}»: عدد المعاملات المتوقع: {2}، المُعطى: {3} |  |
| `check.comparison` | comparison | المقارنة |  |
| `check.cond_bool` | The condition must be Bool, not {1} | يجب أن يكون الشرط Bool وليس {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | النوع المعلن {1} لا يطابق نوع القيمة {2} |  |
| `check.dup_fn` | Function «{1}» is defined more than once | الدالة «{1}» معرّفة أكثر من مرة |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | المتغير العام «{1}» معرّف أكثر من مرة |  |
| `check.dup_param` | Parameter «{1}» is repeated | المعامل «{1}» مكرر |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float تأخذ معاملًا واحدًا من Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | يجب أن تكون حدود نطاق for من النوع Int |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | المتغير «{1}» غير قابل للتغيير؛ عرّفه باستخدام var |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int تأخذ معاملًا واحدًا من Int/Float/Bool/Str |  |
| `check.len_arg` | len takes exactly one Str argument | len تأخذ معاملًا واحدًا من النوع Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | يجب أن يكون شرط الحلقة Bool وليس {1} |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | يجب أن تُرجع الدالة «{1}» قيمة {2} في كل المسارات |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | العامل {1} غير معرّف للنوع {2} |  |
| `check.print_unit` | A Unit value cannot be printed | لا يمكن طباعة قيمة Unit |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | المتغير «{1}» معرّف مسبقًا في هذا النطاق |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | الاسم «{1}» محجوز لدالة مدمجة |  |
| `check.return_outside` | return is not allowed outside a function | return غير مسموحة خارج دالة |  |
| `check.return_type` | The function must return {1} but returns {2} | يجب أن تُرجع الدالة {1} لكنها تُرجع {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str تأخذ معاملًا واحدًا فقط (ليس Unit) |  |
| `check.unary_type` | The operator cannot be used on type {1} | لا يمكن استخدام العامل مع النوع {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | الدالة «{1}» غير معرّفة |  |
| `check.undefined_var` | Variable «{1}» is not defined | المتغير «{1}» غير معرّف |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | لا يمكن تخزين قيمة Unit في متغير |  |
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
| `lex.persian_kw` | «{1}» is not a keyword; Qoqnoos code is written in English: use «{2}» | «{1}» ليست كلمة مفتاحية؛ شيفرة ققنوس مكتوبة بالإنجليزية: استخدم «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | علامات الجدولة غير مسموحة؛ استخدم المسافات |  |
| `lex.unclosed_paren` | Unclosed parenthesis | قوس مفتوح غير مغلق |  |
| `lex.unknown_char` | Unknown character: '{1}' | محرف غير معروف: '{1}' |  |
| `lex.unterminated` | Unterminated string | سلسلة نصية غير مغلقة |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | الدالة المدمجة «{1}» غير منفّذة |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | فشل تشغيل «{1}»: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | أُوقف البرنامج بعد {1} مللي ثانية (انتهت المهلة) |  |
| `main.built` | Built: {1} ({2} bytes) | تم البناء: {1} ({2} بايت) |  |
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
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | لغة الرسائل: أحد رموز اللغات الثلاثين (الافتراضي: QQ_LANG أو fa) |  |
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
| `parse.expected` | Expected {1} but found {2} | كان المتوقع {1} لكن وُجد {2} |  |
| `parse.fn_name` | a function name | اسم دالة |  |
| `parse.global_name` | a global variable name | اسم متغير عام |  |
| `parse.indent` | an indented block | كتلة بمسافة بادئة |  |
| `parse.loop_var` | a loop variable name | اسم متغير الحلقة |  |
| `parse.newline_after_colon` | a new line after ':' | سطر جديد بعد ':' |  |
| `parse.param_name` | a parameter name | اسم معامل |  |
| `parse.type_name` | a type name | اسم نوع |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | النوع «{1}» غير موجود (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | اسم متغير |  |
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
| `rt.len_str` | len only works on Str | len تعمل على Str فقط |  |
| `rt.overflow` | integer overflow | فيضان عدد صحيح |  |
| `rt.prefix` | runtime error [line {1}]: {2} | خطأ وقت التشغيل [سطر {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | باقي القسمة على صفر |  |
| `rt.stack` | Recursion is too deep (stack overflow) | التداخل عميق جدًا (فيضان المكدس) |  |
| `rt.str_to_float` | The string cannot be converted to Float | لا يمكن تحويل النص إلى Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | لا يمكن تحويل النص إلى Int |  |
| `rt.undefined_fn` | undefined function | دالة غير معرّفة |  |
| `rt.undefined_var` | undefined variable | متغير غير معرّف |  |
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
| `app.title` | Qoqnoos Compiler | مترجم ققنوس |  |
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
| `ext.description` | Qoqnoos language support: syntax highlighting, snippets, brackets and file icons. | دعم لغة ققنوس: تلوين الشيفرة والمقتطفات والأقواس وأيقونات الملفات. |  |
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
| `msg.about` | Qoqnoos is a programming language. This IDE is written entirely in Qoqnoos. | ققنوس لغة برمجة. هذه البيئة مكتوبة بالكامل بلغة ققنوس. |  |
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
| `msg.open_qq` | Open a .qq file first. | افتح ملف .qq أولاً. |  |
| `msg.ready` | Qoqnoos IDE is ready. | بيئة ققنوس جاهزة. |  |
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
