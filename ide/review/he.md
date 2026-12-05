# GhOGhNOOS translation review — עברית (he)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | שגיאה פנימית: תווית לא מוגדרת |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | ארגומנט {1} של «{2}» חייב להיות {3} אך הוא {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | הפונקציה «{1}»: מספר הארגומנטים הצפוי: {2}, התקבל: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | לא ניתן לשמור ערך {1} במשתנה {2} |  |
| `check.bad_target` | Invalid assignment target | יעד השמה לא חוקי |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | טיפוסי האופרנדים שונים: {1} ו-{2} (אין המרה אוטומטית; השתמשו ב-int() או ב-float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue מותרים רק בתוך לולאה |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | הפונקציה המובנית «{1}»: מספר הארגומנטים הצפוי: {2}, התקבל: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | לא ניתן להסיק את פרמטר הטיפוס «{1}» מהארגומנטים |  |
| `check.comparison` | comparison | השוואה |  |
| `check.cond_bool` | The condition must be Bool, not {1} | התנאי חייב להיות Bool, לא {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | הטיפוס המוצהר {1} אינו תואם לטיפוס הערך {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | הארגומנט «{1}» חוזר על עצמו |  |
| `check.dup_field` | Field «{1}» is repeated | השדה «{1}» חוזר על עצמו |  |
| `check.dup_fn` | Function «{1}» is defined more than once | הפונקציה «{1}» מוגדרת יותר מפעם אחת |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | המשתנה הגלובלי «{1}» מוגדר יותר מפעם אחת |  |
| `check.dup_param` | Parameter «{1}» is repeated | הפרמטר «{1}» חוזר על עצמו |  |
| `check.dup_type` | Type «{1}» is defined more than once | הטיפוס «{1}» מוגדר יותר מפעם אחת |  |
| `check.dup_variant` | Variant «{1}» is repeated | הווריאנט «{1}» חוזר על עצמו |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | לרשימה ריקה אין טיפוס; כתבו אותו, למשל let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | ל-Map ריקה אין טיפוס; כתבו אותו, למשל {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float מקבלת ארגומנט Int/Float/Str אחד |  |
| `check.for_range` | The bounds of a for range must be Int | גבולות טווח for חייבים להיות Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | לולאת for לא יכולה לעבור על הטיפוס {1} |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | המשתנה «{1}» אינו ניתן לשינוי; הגדירו אותו עם var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | במימוש «{1}» עבור {2} חסרה המתודה «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | המתודה «{1}» במימוש «{2}» אינה תואמת לחתימת ה-trait |  |
| `check.index_type` | The index must be Int, not {1} | האינדקס חייב להיות Int, לא {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int מקבלת ארגומנט Int/Float/Bool/Str אחד |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | הטיפוס של הפרמטר «{1}» אינו ידוע; כתבו אותו, למשל (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len מקבלת בדיוק ארגומנט Str אחד |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | תנאי הלולאה חייב להיות Bool, לא {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | מפתח של Map חייב להיות Int, Str או Bool, לא {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | מפתח ה-Map חייב להיות {1}, לא {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match אינו ממצה; וריאנטים שלא טופלו: {1} |  |
| `check.match_type` | match is not possible on type {1} | match אינו אפשרי על הטיפוס {1} |  |
| `check.match_wild` | match on {1} needs a _ arm | match על {1} צריך ענף _ |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | הפונקציה «{1}» חייבת להחזיר ערך {2} בכל מסלול |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | איברי הרשימה חייבים להיות מאותו טיפוס: {1} ו-{2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | אפשר להשתמש ב-«{1}» רק על משתנה שניתן לשינוי (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | ל-struct «{1}» אין שדה בשם «{2}» |  |
| `check.no_fields` | Type {1} has no fields | לטיפוס {1} אין שדות |  |
| `check.no_method` | Type {1} has no method named «{2}» | לטיפוס {1} אין מתודה בשם «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | ל-enum «{1}» אין וריאנט בשם «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | הטיפוס של None אינו ידוע; כתבו אותו, למשל {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» אינו פונקציה ואי אפשר לקרוא לו |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | הטיפוס {1} אינו מממש את ה-trait «{2}» |  |
| `check.not_indexable` | Type {1} cannot be indexed | אי אפשר לגשת לטיפוס {1} לפי אינדקס |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | האופרטור {1} אינו מוגדר עבור הטיפוס {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | התבנית «{1}» אינה מתאימה לטיפוס {2} |  |
| `check.print_unit` | A Unit value cannot be printed | לא ניתן להדפיס ערך Unit |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | המשתנה «{1}» כבר מוגדר בטווח זה |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | השם «{1}» שמור לפונקציה מובנית |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | הטיפוס המלא של Result אינו ידוע; כתבו אותו, למשל {1} |  |
| `check.return_outside` | return is not allowed outside a function | return אינו מותר מחוץ לפונקציה |  |
| `check.return_type` | The function must return {1} but returns {2} | הפונקציה חייבת להחזיר {1} אך מחזירה {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str מקבלת בדיוק ארגומנט אחד (שאינו Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? מותר רק בתוך פונקציה שמחזירה Option או Result |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | טיפוס השגיאה של ? ({1}) אינו תואם לטיפוס השגיאה של הפונקציה ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | אי אפשר להשתמש ב-? על הטיפוס {1} |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | הטיפוס «{1}»: מספר פרמטרי הטיפוס הצפוי: {2}, התקבל: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | לא ניתן להשתמש באופרטור עם הטיפוס {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | הפונקציה «{1}» אינה מוגדרת |  |
| `check.undefined_var` | Variable «{1}» is not defined | המשתנה «{1}» אינו מוגדר |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | לא ניתן לשמור ערך Unit במשתנה |  |
| `check.unknown_trait` | Trait «{1}» is not defined | ה-trait «{1}» אינו מוגדר |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | הווריאנט «{1}»: מספר הערכים הצפוי: {2}, התקבל: {3} |  |
| `err.prefix` | error [line {1}]: {2} | שגיאה [שורה {1}]: {2} |  |
| `font.invalid` | Invalid font file | קובץ גופן לא חוקי |  |
| `font.missing_table` | The font has no {1} table | לגופן אין טבלת {1} |  |
| `font.no_cmap` | The font has no usable cmap | לגופן אין cmap שמיש |  |
| `font.read_failed` | Could not read font «{1}»: {2} | לא ניתן לקרוא את הגופן «{1}»: {2} |  |
| `gen.bool_binary` | Bool binary operator | אופרטור בינרי Bool |  |
| `gen.break_outside` | break outside a loop | break מחוץ ללולאה |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | הפונקציה המובנית «{1}» (בינתיים רק במפרש) |  |
| `gen.continue_outside` | continue outside a loop | continue מחוץ ללולאה |  |
| `gen.float_fn` | the float function | הפונקציה float |  |
| `gen.float_type` | the Float type | הטיפוס Float |  |
| `gen.fn_missing` | function not found | הפונקציה לא נמצאה |  |
| `gen.globals` | global variables (interpreter only for now) | משתנים גלובליים (בינתיים רק במפרש) |  |
| `gen.int_binary` | Int binary operator | אופרטור בינרי Int |  |
| `gen.int_conv` | int() on Float and Str | int() על Float ו-Str |  |
| `gen.internal` | Internal code generator error: {1} | שגיאה פנימית במחולל הקוד: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len על ערך שאינו Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, רשימות ו-Map (בינתיים רק במפרש) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, פונקציות אנונימיות ו-\|> (בינתיים רק במפרש) |  |
| `gen.print_type` | printing this type | הדפסה של טיפוס זה |  |
| `gen.rt_div0` | runtime error: division by zero | שגיאת זמן ריצה: חלוקה באפס |  |
| `gen.rt_oom` | runtime error: out of heap memory | שגיאת זמן ריצה: זיכרון heap אזל |  |
| `gen.rt_overflow` | runtime error: integer overflow | שגיאת זמן ריצה: גלישת מספר שלם |  |
| `gen.str_order` | ordering comparison of strings | השוואת סדר של מחרוזות |  |
| `gen.str_type` | str() on this type | str() על טיפוס זה |  |
| `gen.unary` | unary operator | אופרטור אונרי |  |
| `gen.unit_op` | operator on Unit | אופרטור על Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} עדיין אינו נתמך ב-backend המקורי (השתמשו בפקודה run) |  |
| `gen.unsupported_word` | unsupported | לא נתמך |  |
| `gen.var_missing` | variable not found | המשתנה לא נמצא |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | רצף בריחה לא מוכר: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | מספר נקודה צפה לא חוקי |  |
| `lex.bad_hex` | Invalid hexadecimal number | מספר הקסדצימלי לא חוקי |  |
| `lex.bang` | '!' alone is not allowed; use not or != | '!' לבדו אינו מותר; השתמשו ב-not או ב-!= |  |
| `lex.dot` | A single '.' is not part of the language yet | נקודה '.' בודדת עדיין אינה חלק מהשפה |  |
| `lex.extra_paren` | Unexpected closing parenthesis | סוגר סוגר לא צפוי |  |
| `lex.indent` | Indentation does not match any outer level | ההזחה אינה תואמת לאף רמה חיצונית |  |
| `lex.int_too_big` | Integer literal is too large | המספר השלם גדול מדי |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | ספרות פרסיות/ערביות אינן מותרות בקוד; השתמשו ב-0-9 (מותרות בתוך מחרוזות) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» אינה מילת מפתח; קוד קוקנוס נכתב באנגלית: השתמשו ב-«{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | טאבים אינם מותרים; השתמשו ברווחים |  |
| `lex.unclosed_paren` | Unclosed parenthesis | סוגר פותח לא נסגר |  |
| `lex.unknown_char` | Unknown character: '{1}' | תו לא מוכר: '{1}' |  |
| `lex.unterminated` | Unterminated string | מחרוזת לא סגורה |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | הפונקציה המובנית «{1}» אינה ממומשת |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | הרצת «{1}» נכשלה: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | התוכנית נעצרה אחרי {1} אלפיות שנייה (הגיעה למגבלת הזמן) |  |
| `main.built` | Built: {1} ({2} bytes) | נבנה: {1} ({2} בתים) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | המודול «{1}» לא נמצא (קובץ {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | המודול «{1}» יכול להכיל רק הגדרות (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | שגיאה: לא ניתן נתיב קובץ |  |
| `main.ok` | OK: no errors found | תקין: לא נמצאו שגיאות |  |
| `main.options` | Options: | אפשרויות: |  |
| `main.perm_read` | Reading the permissions failed: {1} | קריאת ההרשאות נכשלה: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | הגדרת הרשאת ההרצה נכשלה: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | לא ניתן לקרוא את הקובץ «{1}»: {2} |  |
| `main.thread` | Could not create a thread | לא ניתן ליצור תהליכון |  |
| `main.u_ast` | show the syntax tree | הצגת עץ התחביר |  |
| `main.u_build` | build a native executable (Linux x86-64) | בניית קובץ הרצה מקורי (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | רשימת הפונקציות המובנות |  |
| `main.u_check` | check syntax and types only | בדיקת תחביר וטיפוסים בלבד |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | הצגת שגיאות בתבנית error:LINE: הודעה (לכלים ולסביבה) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | שפת ההודעות: אחד מ-30 קודי השפות (ברירת מחדל: QQ_LANG או fa) |  |
| `main.u_run` | type-check and run with the interpreter | בדיקת טיפוסים והרצה במפרש |  |
| `main.u_tokens` | show the tokens | הצגת האסימונים |  |
| `main.u_version` | show the version | הצגת הגרסה |  |
| `main.unknown_cmd` | Unknown command: {1} | פקודה לא מוכרת: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | השפה «{1}» אינה נתמכת; שפות: {2} |  |
| `main.usage` | Usage: | שימוש: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | כתיבת «{1}» נכשלה: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | שגיאה [שורה {1}]: ביטוי לא חוקי: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' אחרי שם הפרמטר |  |
| `parse.end_of_line` | end of line | סוף שורה |  |
| `parse.enum_name` | an enum name | שם enum |  |
| `parse.expected` | Expected {1} but found {2} | היה צפוי {1} אך נמצא {2} |  |
| `parse.field_name` | a field name | שם שדה |  |
| `parse.fn_name` | a function name | שם פונקציה |  |
| `parse.global_name` | a global variable name | שם משתנה גלובלי |  |
| `parse.indent` | an indented block | בלוק מוזח |  |
| `parse.loop_var` | a loop variable name | שם משתנה הלולאה |  |
| `parse.member_name` | a method or field name | שם מתודה או שדה |  |
| `parse.module_name` | a module name | שם מודול |  |
| `parse.newline_after_colon` | a new line after ':' | שורה חדשה אחרי ':' |  |
| `parse.param_name` | a parameter name | שם פרמטר |  |
| `parse.pattern` | a pattern | תבנית |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | הצד הימני של \|> חייב להיות קריאה לפונקציה |  |
| `parse.struct_name` | a struct name | שם struct |  |
| `parse.trait_name` | a trait name | שם trait |  |
| `parse.type_name` | a type name | שם טיפוס |  |
| `parse.type_param_name` | a type parameter name | שם פרמטר טיפוס |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | הטיפוס «{1}» אינו קיים (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | שם משתנה |  |
| `parse.variant_name` | a variant name | שם וריאנט |  |
| `plat.closed` | The display connection was closed | החיבור לתצוגה נסגר |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | החיבור לתצוגה {1} נכשל: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | עדיין לא נפתח חלון או משטח ציור (קראו קודם ל-win_open או ל-canvas_open) |  |
| `plat.no_display` | The DISPLAY variable is not set | המשתנה DISPLAY אינו מוגדר |  |
| `plat.no_window` | The window is not open | החלון אינו פתוח |  |
| `plat.refused` | The display refused the connection: {1} | התצוגה דחתה את החיבור: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | השליחה לתצוגה נכשלה: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | אזהרה: לא ניתן לפתוח חלון ({1}); ממשיכים עם משטח ציור מחוץ למסך |  |
| `plat.x11_error` | X11 error code {1} | קוד שגיאת X11 {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | מקטע PNG קטוע |  |
| `png.bad_color` | Unknown PNG color type | סוג צבע PNG לא מוכר |  |
| `png.bad_data` | Invalid PNG data | נתוני PNG לא חוקיים |  |
| `png.bad_filter` | Invalid PNG filter | מסנן PNG לא חוקי |  |
| `png.not_png` | Not a PNG file | אינו קובץ PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | נתמך רק PNG של 8 סיביות ללא שזירה |  |
| `png.short` | Image data is too short | נתוני התמונה קצרים מדי |  |
| `rt.bad_conv` | invalid conversion | המרה לא חוקית |  |
| `rt.bad_op` | invalid operator (internal error) | אופרטור לא חוקי (שגיאה פנימית) |  |
| `rt.bad_types` | incompatible types (internal error) | טיפוסים לא תואמים (שגיאה פנימית) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | אופרטור אונרי לא חוקי (שגיאה פנימית) |  |
| `rt.div0` | division by zero | חלוקה באפס |  |
| `rt.expect_bool` | internal error: expected Bool | שגיאה פנימית: היה צפוי Bool |  |
| `rt.expect_int` | internal error: expected Int | שגיאה פנימית: היה צפוי Int |  |
| `rt.index` | Index {1} is out of range (length {2}) | האינדקס {1} מחוץ לטווח (אורך {2}) |  |
| `rt.len_str` | len only works on Str | len פועלת רק על Str |  |
| `rt.no_key` | Key {1} is not in the Map | המפתח {1} אינו נמצא ב-Map |  |
| `rt.overflow` | integer overflow | גלישת מספר שלם |  |
| `rt.pop_empty` | pop is not possible on an empty list | לא ניתן לבצע pop על רשימה ריקה |  |
| `rt.prefix` | runtime error [line {1}]: {2} | שגיאת זמן ריצה [שורה {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | שארית של חלוקה באפס |  |
| `rt.stack` | Recursion is too deep (stack overflow) | הרקורסיה עמוקה מדי (גלישת מחסנית) |  |
| `rt.str_to_float` | The string cannot be converted to Float | לא ניתן להמיר את המחרוזת ל-Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | לא ניתן להמיר את המחרוזת ל-Int |  |
| `rt.undefined_fn` | undefined function | פונקציה לא מוגדרת |  |
| `rt.undefined_var` | undefined variable | משתנה לא מוגדר |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap על Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | לא ניתן לבצע unwrap על None |  |
| `zlib.bad_block` | Invalid block type | סוג בלוק לא חוקי |  |
| `zlib.bad_distance` | Invalid distance | מרחק לא חוקי |  |
| `zlib.bad_huffman` | Invalid Huffman code | קוד הופמן לא חוקי |  |
| `zlib.bad_length` | Invalid length | אורך לא חוקי |  |
| `zlib.distance_far` | Distance points before the start of the data | המרחק מצביע לפני תחילת הנתונים |  |
| `zlib.repeat` | Repeat code without a previous length | קוד חזרה ללא אורך קודם |  |
| `zlib.stored_short` | Truncated stored block | בלוק שמור קטוע |  |
| `zlib.truncated` | Compressed data is truncated | הנתונים הדחוסים קטועים |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | מהדר קוקנוס |  |
| `cmd.about` | About | אודות |  |
| `cmd.ast` | Show Syntax Tree | הצג עץ תחביר |  |
| `cmd.build` | Build Native Executable | בנה קובץ הרצה מקורי |  |
| `cmd.change_language` | Change Display Language | שנה שפת תצוגה |  |
| `cmd.clear_terminal` | Clear Terminal | נקה מסוף |  |
| `cmd.close_editor` | Close Editor | סגור עורך |  |
| `cmd.command_palette` | Command Palette... | לוח פקודות... |  |
| `cmd.compile` | Compile | הידור |  |
| `cmd.copy` | Copy | העתק |  |
| `cmd.cut` | Cut | גזור |  |
| `cmd.delete_line` | Delete Line | מחק שורה |  |
| `cmd.exit` | Exit | יציאה |  |
| `cmd.explorer` | Explorer | סייר |  |
| `cmd.find` | Find | חיפוש |  |
| `cmd.go_to_line` | Go to Line... | עבור לשורה... |  |
| `cmd.install_extension` | Install VS Code Extension | התקן הרחבת VS Code |  |
| `cmd.language_guide` | Language Guide | מדריך השפה |  |
| `cmd.maximize` | Maximize Window | הגדל חלון |  |
| `cmd.move_line_down` | Move Line Down | העבר שורה למטה |  |
| `cmd.move_line_up` | Move Line Up | העבר שורה למעלה |  |
| `cmd.new_file` | New File | קובץ חדש |  |
| `cmd.new_terminal` | New Terminal | מסוף חדש |  |
| `cmd.open_folder` | Open Folder... | פתח תיקייה... |  |
| `cmd.paste` | Paste | הדבק |  |
| `cmd.quick_open` | Go to File... | עבור לקובץ... |  |
| `cmd.redo` | Redo | בצע שוב |  |
| `cmd.replace` | Replace | החלפה |  |
| `cmd.reset_zoom` | Reset Zoom | אפס תצוגה |  |
| `cmd.run` | Run Program | הרץ תוכנית |  |
| `cmd.run_view` | Run and Build | הרצה ובנייה |  |
| `cmd.samples` | Sample Code | קוד לדוגמה |  |
| `cmd.save` | Save | שמור |  |
| `cmd.save_all` | Save All | שמור הכל |  |
| `cmd.search` | Search | חיפוש |  |
| `cmd.select_all` | Select All | בחר הכל |  |
| `cmd.settings` | Open Settings File | פתח קובץ הגדרות |  |
| `cmd.toggle_comment` | Toggle Line Comment | החלף הערת שורה |  |
| `cmd.toggle_minimap` | Toggle Minimap | הצג/הסתר מפה מוקטנת |  |
| `cmd.toggle_panel` | Toggle Panel | הצג/הסתר לוח |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | הצג/הסתר סרגל צד |  |
| `cmd.tokens` | Show Tokens | הצג אסימונים |  |
| `cmd.undo` | Undo | בטל |  |
| `cmd.zoom_in` | Zoom In | הגדל תצוגה |  |
| `cmd.zoom_out` | Zoom Out | הקטן תצוגה |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | פתח קובץ מהסייר או לחץ Ctrl+N כדי ליצור קובץ. |  |
| `explorer.collapse` | Collapse Folders in Explorer | כווץ תיקיות בסייר |  |
| `explorer.refresh` | Refresh Explorer | רענן סייר |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | תמיכה בשפת קוקנוס: הדגשת תחביר, קטעי קוד, סוגריים וסמלי קבצים. |  |
| `find.none` | No results | אין תוצאות |  |
| `find.of` | {i} of {n} | {i} מתוך {n} |  |
| `find.placeholder` | Find | חיפוש |  |
| `find.replace_placeholder` | Replace | החלפה |  |
| `folder.placeholder` | Type a folder path and press Enter. | הקלד נתיב תיקייה והקש Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | הקלד מספר שורה בין 1 ל-{n}. |  |
| `lang.placeholder` | Select Display Language | בחר שפת תצוגה |  |
| `menu.edit` | Edit | עריכה |  |
| `menu.file` | File | קובץ |  |
| `menu.go` | Go | מעבר |  |
| `menu.help` | Help | עזרה |  |
| `menu.run` | Run | הרצה |  |
| `menu.selection` | Selection | בחירה |  |
| `menu.terminal` | Terminal | מסוף |  |
| `menu.view` | View | תצוגה |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | קוקנוס היא שפת תכנות. סביבה זו נכתבה כולה בקוקנוס. |  |
| `msg.build_ok` | Executable created: {f} | נוצר קובץ הרצה: {f} |  |
| `msg.building` | Building native executable {f}... | בונה קובץ הרצה מקורי {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | ההידור הסתיים בהצלחה. |  |
| `msg.compiling` | Compiling {f}... | מהדר את {f}... |  |
| `msg.created` | Created {f} | נוצר: {f} |  |
| `msg.debug` | Debug ({m}): | ניפוי ({m}): |  |
| `msg.done` | Done. | הסתיים. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | התקנת הרחבת VS Code נכשלה. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | הרחבת VS Code הותקנה ב-{p}. טען מחדש את VS Code כדי להשתמש בה. |  |
| `msg.folder_missing` | Folder not found: {f} | התיקייה לא נמצאה: {f} |  |
| `msg.language` | Display language: {l} | שפת תצוגה: {l} |  |
| `msg.open_qq` | Open a .gh file first. | פתח קודם קובץ .gh. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | סביבת קוקנוס מוכנה. |  |
| `msg.run_ok` | Program finished successfully. | התוכנית הסתיימה בהצלחה. |  |
| `msg.running` | Running {f}: | מריץ את {f}: |  |
| `msg.save_failed` | Could not save {f} | לא ניתן לשמור את {f} |  |
| `msg.saved` | Saved {f} | נשמר: {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | פקודות רצות בתיקיית הפרויקט (מגבלה של 10 שניות). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | תוכניות נעצרות אוטומטית אחרי 10 שניות. |  |
| `palette.placeholder` | Type the name of a command to run. | הקלד שם של פקודה להרצה. |  |
| `panel.close` | Close Panel | סגור לוח |  |
| `panel.messages` | MESSAGES | הודעות |  |
| `panel.output` | OUTPUT | פלט |  |
| `panel.problems` | PROBLEMS | בעיות |  |
| `panel.terminal` | TERMINAL | מסוף |  |
| `problems.none` | No problems have been detected in the workspace. | לא זוהו בעיות בסביבת העבודה. |  |
| `quickopen.placeholder` | Search files by name | חפש קבצים לפי שם |  |
| `search.none` | No results found. | לא נמצאו תוצאות. |  |
| `search.placeholder` | Search | חיפוש |  |
| `search.results` | Results: {n} (files: {f}) | תוצאות: {n} (קבצים: {f}) |  |
| `status.errors` | Errors in program | שגיאות בתוכנית |  |
| `status.ln_col` | Ln {l}, Col {c} | שורה {l}, עמודה {c} |  |
| `status.ready` | Ready | מוכן |  |
| `status.spaces` | Spaces: 4 | רווחים: 4 |  |
| `view.explorer` | EXPLORER | סייר |  |
| `view.nothing_built` | Nothing has been built yet. | עדיין לא נבנה דבר. |  |
| `view.outputs` | BUILD OUTPUTS | פלטי בנייה |  |
| `view.run` | RUN AND BUILD | הרצה ובנייה |  |
| `view.search` | SEARCH | חיפוש |  |
