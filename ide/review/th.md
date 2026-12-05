# GhOGhNOOS translation review — ไทย (th)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | ข้อผิดพลาดภายใน: ป้ายกำกับไม่ได้กำหนด |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | อาร์กิวเมนต์ {1} ของ «{2}» ต้องเป็น {3} แต่เป็น {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | ฟังก์ชัน «{1}»: จำนวนอาร์กิวเมนต์ที่ต้องการ: {2} ที่ได้รับ: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | ไม่สามารถเก็บค่า {1} ในตัวแปร {2} |  |
| `check.bad_target` | Invalid assignment target | เป้าหมายการกำหนดค่าไม่ถูกต้อง |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | ชนิดของตัวถูกดำเนินการต่างกัน: {1} และ {2} (ไม่มีการแปลงอัตโนมัติ ให้ใช้ int() หรือ float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | ใช้ break/continue ได้เฉพาะในลูป |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | ฟังก์ชันในตัว «{1}»: จำนวนอาร์กิวเมนต์ที่ต้องการ: {2} ที่ได้รับ: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | อนุมานพารามิเตอร์ชนิด «{1}» จากอาร์กิวเมนต์ไม่ได้ |  |
| `check.comparison` | comparison | การเปรียบเทียบ |  |
| `check.cond_bool` | The condition must be Bool, not {1} | เงื่อนไขต้องเป็น Bool ไม่ใช่ {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | ชนิดที่ประกาศ {1} ไม่ตรงกับชนิดของค่า {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | อาร์กิวเมนต์ «{1}» ซ้ำกัน |  |
| `check.dup_field` | Field «{1}» is repeated | ฟิลด์ «{1}» ซ้ำกัน |  |
| `check.dup_fn` | Function «{1}» is defined more than once | ฟังก์ชัน «{1}» ถูกกำหนดมากกว่าหนึ่งครั้ง |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | ตัวแปรส่วนกลาง «{1}» ถูกกำหนดมากกว่าหนึ่งครั้ง |  |
| `check.dup_param` | Parameter «{1}» is repeated | พารามิเตอร์ «{1}» ซ้ำกัน |  |
| `check.dup_type` | Type «{1}» is defined more than once | ชนิด «{1}» ถูกกำหนดมากกว่าหนึ่งครั้ง |  |
| `check.dup_variant` | Variant «{1}» is repeated | รูปแบบย่อย «{1}» ซ้ำกัน |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | รายการว่างไม่มีชนิด ให้ระบุชนิด เช่น let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Map ว่างไม่มีชนิด ให้ระบุชนิด เช่น {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float รับอาร์กิวเมนต์ Int/Float/Str หนึ่งตัว |  |
| `check.for_range` | The bounds of a for range must be Int | ขอบเขตของช่วง for ต้องเป็น Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | ลูป for วนผ่านชนิด {1} ไม่ได้ |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | ตัวแปร «{1}» เปลี่ยนแปลงไม่ได้ ให้ประกาศด้วย var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | การนำ «{1}» ไปใช้กับ {2} ขาดเมธอด «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | เมธอด «{1}» ในการนำ «{2}» ไปใช้ไม่ตรงกับลายเซ็นของ trait |  |
| `check.index_type` | The index must be Int, not {1} | ดัชนีต้องเป็น Int ไม่ใช่ {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int รับอาร์กิวเมนต์ Int/Float/Bool/Str หนึ่งตัว |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | ไม่ทราบชนิดของพารามิเตอร์ «{1}» ให้ระบุชนิด เช่น (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len รับอาร์กิวเมนต์ Str หนึ่งตัวเท่านั้น |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | เงื่อนไขของลูปต้องเป็น Bool ไม่ใช่ {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | คีย์ของ Map ต้องเป็น Int, Str หรือ Bool ไม่ใช่ {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | คีย์ของ Map ต้องเป็น {1} ไม่ใช่ {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match ไม่ครบ รูปแบบย่อยที่ยังไม่ได้จัดการ: {1} |  |
| `check.match_type` | match is not possible on type {1} | ใช้ match กับชนิด {1} ไม่ได้ |  |
| `check.match_wild` | match on {1} needs a _ arm | match บน {1} ต้องมีแขนง _ |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | ฟังก์ชัน «{1}» ต้องคืนค่า {2} ในทุกเส้นทาง |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | สมาชิกของรายการต้องเป็นชนิดเดียวกัน: {1} และ {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | ใช้ «{1}» ได้เฉพาะกับตัวแปรที่เปลี่ยนค่าได้ (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | struct «{1}» ไม่มีฟิลด์ชื่อ «{2}» |  |
| `check.no_fields` | Type {1} has no fields | ชนิด {1} ไม่มีฟิลด์ |  |
| `check.no_method` | Type {1} has no method named «{2}» | ชนิด {1} ไม่มีเมธอดชื่อ «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | enum «{1}» ไม่มีรูปแบบย่อยชื่อ «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | ไม่ทราบชนิดของ None ให้ระบุชนิด เช่น {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» ไม่ใช่ฟังก์ชันและเรียกใช้ไม่ได้ |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | ชนิด {1} ไม่ได้นำ trait «{2}» ไปใช้ |  |
| `check.not_indexable` | Type {1} cannot be indexed | ชนิด {1} ใช้ดัชนีไม่ได้ |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | ตัวดำเนินการ {1} ไม่ได้กำหนดไว้สำหรับชนิด {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | แพทเทิร์น «{1}» ไม่เข้ากับชนิด {2} |  |
| `check.print_unit` | A Unit value cannot be printed | ไม่สามารถพิมพ์ค่า Unit |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | ตัวแปร «{1}» ถูกกำหนดแล้วในขอบเขตนี้ |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | ชื่อ «{1}» สงวนไว้สำหรับฟังก์ชันในตัว |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | ไม่ทราบชนิดเต็มของ Result ให้ระบุชนิด เช่น {1} |  |
| `check.return_outside` | return is not allowed outside a function | ไม่อนุญาตให้ใช้ return นอกฟังก์ชัน |  |
| `check.return_type` | The function must return {1} but returns {2} | ฟังก์ชันต้องคืนค่า {1} แต่คืนค่า {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str รับอาร์กิวเมนต์หนึ่งตัวเท่านั้น (ไม่ใช่ Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ใช้ ? ได้เฉพาะในฟังก์ชันที่คืนค่า Option หรือ Result |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | ชนิดข้อผิดพลาดของ ? ({1}) ไม่ตรงกับชนิดข้อผิดพลาดของฟังก์ชัน ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | ใช้ ? กับชนิด {1} ไม่ได้ |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | ชนิด «{1}»: จำนวนพารามิเตอร์ชนิดที่ต้องการ: {2} ที่ได้รับ: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | ไม่สามารถใช้ตัวดำเนินการกับชนิด {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | ฟังก์ชัน «{1}» ไม่ได้ถูกกำหนด |  |
| `check.undefined_var` | Variable «{1}» is not defined | ตัวแปร «{1}» ไม่ได้ถูกกำหนด |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | ไม่สามารถเก็บค่า Unit ในตัวแปร |  |
| `check.unknown_trait` | Trait «{1}» is not defined | ไม่ได้กำหนด trait «{1}» |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | รูปแบบย่อย «{1}»: จำนวนค่าที่ต้องการ: {2} ที่ได้รับ: {3} |  |
| `err.prefix` | error [line {1}]: {2} | ข้อผิดพลาด [บรรทัด {1}]: {2} |  |
| `font.invalid` | Invalid font file | ไฟล์ฟอนต์ไม่ถูกต้อง |  |
| `font.missing_table` | The font has no {1} table | ฟอนต์ไม่มีตาราง {1} |  |
| `font.no_cmap` | The font has no usable cmap | ฟอนต์ไม่มี cmap ที่ใช้ได้ |  |
| `font.read_failed` | Could not read font «{1}»: {2} | อ่านฟอนต์ «{1}» ไม่ได้: {2} |  |
| `gen.bool_binary` | Bool binary operator | ตัวดำเนินการทวิภาค Bool |  |
| `gen.break_outside` | break outside a loop | break นอกลูป |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | ฟังก์ชันในตัว «{1}» (ตอนนี้ใช้ได้เฉพาะในตัวแปลภาษา) |  |
| `gen.continue_outside` | continue outside a loop | continue นอกลูป |  |
| `gen.float_fn` | the float function | ฟังก์ชัน float |  |
| `gen.float_type` | the Float type | ชนิด Float |  |
| `gen.fn_missing` | function not found | ไม่พบฟังก์ชัน |  |
| `gen.globals` | global variables (interpreter only for now) | ตัวแปรส่วนกลาง (ตอนนี้ใช้ได้เฉพาะในตัวแปลภาษา) |  |
| `gen.int_binary` | Int binary operator | ตัวดำเนินการทวิภาค Int |  |
| `gen.int_conv` | int() on Float and Str | int() บน Float และ Str |  |
| `gen.internal` | Internal code generator error: {1} | ข้อผิดพลาดภายในของตัวสร้างโค้ด: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len บนค่าที่ไม่ใช่ Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, รายการ และ Map (ตอนนี้ใช้ได้เฉพาะในตัวแปลภาษา) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, ฟังก์ชันไม่ระบุชื่อ และ \|> (ตอนนี้ใช้ได้เฉพาะในตัวแปลภาษา) |  |
| `gen.print_type` | printing this type | การพิมพ์ชนิดนี้ |  |
| `gen.rt_div0` | runtime error: division by zero | ข้อผิดพลาดขณะทำงาน: หารด้วยศูนย์ |  |
| `gen.rt_oom` | runtime error: out of heap memory | ข้อผิดพลาดขณะทำงาน: หน่วยความจำ heap หมด |  |
| `gen.rt_overflow` | runtime error: integer overflow | ข้อผิดพลาดขณะทำงาน: จำนวนเต็มล้น |  |
| `gen.str_order` | ordering comparison of strings | การเปรียบเทียบลำดับสตริง |  |
| `gen.str_type` | str() on this type | str() บนชนิดนี้ |  |
| `gen.unary` | unary operator | ตัวดำเนินการเอกภาค |  |
| `gen.unit_op` | operator on Unit | ตัวดำเนินการบน Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: แบ็กเอนด์เนทีฟยังไม่รองรับ {2} (ให้ใช้คำสั่ง run) |  |
| `gen.unsupported_word` | unsupported | ไม่รองรับ |  |
| `gen.var_missing` | variable not found | ไม่พบตัวแปร |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | ลำดับ escape ที่ไม่รู้จัก: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | เลขทศนิยมไม่ถูกต้อง |  |
| `lex.bad_hex` | Invalid hexadecimal number | เลขฐานสิบหกไม่ถูกต้อง |  |
| `lex.bang` | '!' alone is not allowed; use not or != | ไม่อนุญาตให้ใช้ '!' เดี่ยว ให้ใช้ not หรือ != |  |
| `lex.dot` | A single '.' is not part of the language yet | '.' เดี่ยวยังไม่เป็นส่วนหนึ่งของภาษา |  |
| `lex.extra_paren` | Unexpected closing parenthesis | วงเล็บปิดที่ไม่คาดคิด |  |
| `lex.indent` | Indentation does not match any outer level | การเยื้องไม่ตรงกับระดับภายนอกใดเลย |  |
| `lex.int_too_big` | Integer literal is too large | ค่าจำนวนเต็มใหญ่เกินไป |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | ไม่อนุญาตให้ใช้ตัวเลขเปอร์เซีย/อาหรับในโค้ด ให้ใช้ 0-9 (ใช้ในสตริงได้) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» ไม่ใช่คีย์เวิร์ด โค้ด GhOGhNOOS เขียนเป็นภาษาอังกฤษ: ให้ใช้ «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | ไม่อนุญาตให้ใช้แท็บ ให้ใช้ช่องว่าง |  |
| `lex.unclosed_paren` | Unclosed parenthesis | วงเล็บเปิดไม่ได้ปิด |  |
| `lex.unknown_char` | Unknown character: '{1}' | อักขระที่ไม่รู้จัก: '{1}' |  |
| `lex.unterminated` | Unterminated string | สตริงไม่ได้ปิด |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | ฟังก์ชันในตัว «{1}» ยังไม่ได้พัฒนา |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | เรียกใช้ «{1}» ไม่สำเร็จ: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | โปรแกรมถูกหยุดหลังจาก {1} มิลลิวินาที (ถึงขีดจำกัดเวลา) |  |
| `main.built` | Built: {1} ({2} bytes) | สร้างแล้ว: {1} ({2} ไบต์) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | ไม่พบโมดูล «{1}» (ไฟล์ {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | โมดูล «{1}» มีได้เฉพาะการประกาศ (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | ข้อผิดพลาด: ไม่ได้ระบุพาธของไฟล์ |  |
| `main.ok` | OK: no errors found | ตกลง: ไม่พบข้อผิดพลาด |  |
| `main.options` | Options: | ตัวเลือก: |  |
| `main.perm_read` | Reading the permissions failed: {1} | อ่านสิทธิ์ไม่สำเร็จ: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | ตั้งค่าสิทธิ์การเรียกใช้ไม่สำเร็จ: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | อ่านไฟล์ «{1}» ไม่ได้: {2} |  |
| `main.thread` | Could not create a thread | สร้างเธรดไม่ได้ |  |
| `main.u_ast` | show the syntax tree | แสดงต้นไม้ไวยากรณ์ |  |
| `main.u_build` | build a native executable (Linux x86-64) | สร้างไฟล์ปฏิบัติการเนทีฟ (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | แสดงรายการฟังก์ชันในตัว |  |
| `main.u_check` | check syntax and types only | ตรวจเฉพาะไวยากรณ์และชนิด |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | แสดงข้อผิดพลาดในรูปแบบ error:LINE: ข้อความ (สำหรับเครื่องมือและ IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | ภาษาของข้อความ: หนึ่งใน 30 รหัสภาษา (ค่าเริ่มต้น: QQ_LANG หรือ fa) |  |
| `main.u_run` | type-check and run with the interpreter | ตรวจชนิดแล้วเรียกใช้ด้วยตัวแปลภาษา |  |
| `main.u_tokens` | show the tokens | แสดงโทเค็น |  |
| `main.u_version` | show the version | แสดงเวอร์ชัน |  |
| `main.unknown_cmd` | Unknown command: {1} | คำสั่งที่ไม่รู้จัก: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | ไม่รองรับภาษา «{1}» ภาษาที่มี: {2} |  |
| `main.usage` | Usage: | วิธีใช้: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | เขียน «{1}» ไม่สำเร็จ: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | ข้อผิดพลาด [บรรทัด {1}]: นิพจน์ไม่ถูกต้อง: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' หลังชื่อพารามิเตอร์ |  |
| `parse.end_of_line` | end of line | ท้ายบรรทัด |  |
| `parse.enum_name` | an enum name | ชื่อ enum |  |
| `parse.expected` | Expected {1} but found {2} | ต้องการ {1} แต่พบ {2} |  |
| `parse.field_name` | a field name | ชื่อฟิลด์ |  |
| `parse.fn_name` | a function name | ชื่อฟังก์ชัน |  |
| `parse.global_name` | a global variable name | ชื่อตัวแปรส่วนกลาง |  |
| `parse.indent` | an indented block | บล็อกที่เยื้อง |  |
| `parse.loop_var` | a loop variable name | ชื่อตัวแปรของลูป |  |
| `parse.member_name` | a method or field name | ชื่อเมธอดหรือฟิลด์ |  |
| `parse.module_name` | a module name | ชื่อโมดูล |  |
| `parse.newline_after_colon` | a new line after ':' | บรรทัดใหม่หลัง ':' |  |
| `parse.param_name` | a parameter name | ชื่อพารามิเตอร์ |  |
| `parse.pattern` | a pattern | แพทเทิร์น |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | ด้านขวาของ \|> ต้องเป็นการเรียกฟังก์ชัน |  |
| `parse.struct_name` | a struct name | ชื่อ struct |  |
| `parse.trait_name` | a trait name | ชื่อ trait |  |
| `parse.type_name` | a type name | ชื่อชนิด |  |
| `parse.type_param_name` | a type parameter name | ชื่อพารามิเตอร์ชนิด |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | ไม่มีชนิด «{1}» (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | ชื่อตัวแปร |  |
| `parse.variant_name` | a variant name | ชื่อรูปแบบย่อย |  |
| `plat.closed` | The display connection was closed | การเชื่อมต่อจอแสดงผลถูกปิด |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | เชื่อมต่อกับจอแสดงผล {1} ไม่สำเร็จ: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | ยังไม่มีหน้าต่างหรือแคนวาสที่เปิดอยู่ (เรียก win_open หรือ canvas_open ก่อน) |  |
| `plat.no_display` | The DISPLAY variable is not set | ไม่ได้ตั้งค่าตัวแปร DISPLAY |  |
| `plat.no_window` | The window is not open | หน้าต่างไม่ได้เปิดอยู่ |  |
| `plat.refused` | The display refused the connection: {1} | จอแสดงผลปฏิเสธการเชื่อมต่อ: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | ส่งไปยังจอแสดงผลไม่สำเร็จ: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | คำเตือน: เปิดหน้าต่างไม่ได้ ({1}) ทำงานต่อด้วยแคนวาสนอกจอ |  |
| `plat.x11_error` | X11 error code {1} | รหัสข้อผิดพลาด X11 {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | ชิ้นส่วน PNG ถูกตัดทอน |  |
| `png.bad_color` | Unknown PNG color type | ไม่รู้จักชนิดสีของ PNG |  |
| `png.bad_data` | Invalid PNG data | ข้อมูล PNG ไม่ถูกต้อง |  |
| `png.bad_filter` | Invalid PNG filter | ตัวกรอง PNG ไม่ถูกต้อง |  |
| `png.not_png` | Not a PNG file | ไม่ใช่ไฟล์ PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | รองรับเฉพาะ PNG 8 บิตแบบไม่อินเทอร์เลซ |  |
| `png.short` | Image data is too short | ข้อมูลภาพสั้นเกินไป |  |
| `rt.bad_conv` | invalid conversion | การแปลงไม่ถูกต้อง |  |
| `rt.bad_op` | invalid operator (internal error) | ตัวดำเนินการไม่ถูกต้อง (ข้อผิดพลาดภายใน) |  |
| `rt.bad_types` | incompatible types (internal error) | ชนิดไม่เข้ากัน (ข้อผิดพลาดภายใน) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | ตัวดำเนินการเอกภาคไม่ถูกต้อง (ข้อผิดพลาดภายใน) |  |
| `rt.div0` | division by zero | หารด้วยศูนย์ |  |
| `rt.expect_bool` | internal error: expected Bool | ข้อผิดพลาดภายใน: ต้องการ Bool |  |
| `rt.expect_int` | internal error: expected Int | ข้อผิดพลาดภายใน: ต้องการ Int |  |
| `rt.index` | Index {1} is out of range (length {2}) | ดัชนี {1} อยู่นอกช่วง (ความยาว {2}) |  |
| `rt.len_str` | len only works on Str | len ใช้ได้กับ Str เท่านั้น |  |
| `rt.no_key` | Key {1} is not in the Map | ไม่มีคีย์ {1} ใน Map |  |
| `rt.overflow` | integer overflow | จำนวนเต็มล้น |  |
| `rt.pop_empty` | pop is not possible on an empty list | ใช้ pop กับรายการว่างไม่ได้ |  |
| `rt.prefix` | runtime error [line {1}]: {2} | ข้อผิดพลาดขณะทำงาน [บรรทัด {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | เศษของการหารด้วยศูนย์ |  |
| `rt.stack` | Recursion is too deep (stack overflow) | การเรียกซ้ำลึกเกินไป (สแตกล้น) |  |
| `rt.str_to_float` | The string cannot be converted to Float | ไม่สามารถแปลงสตริงเป็น Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | ไม่สามารถแปลงสตริงเป็น Int |  |
| `rt.undefined_fn` | undefined function | ฟังก์ชันที่ไม่ได้กำหนด |  |
| `rt.undefined_var` | undefined variable | ตัวแปรที่ไม่ได้กำหนด |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap บน Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | ใช้ unwrap กับ None ไม่ได้ |  |
| `zlib.bad_block` | Invalid block type | ชนิดบล็อกไม่ถูกต้อง |  |
| `zlib.bad_distance` | Invalid distance | ระยะทางไม่ถูกต้อง |  |
| `zlib.bad_huffman` | Invalid Huffman code | รหัสฮัฟแมนไม่ถูกต้อง |  |
| `zlib.bad_length` | Invalid length | ความยาวไม่ถูกต้อง |  |
| `zlib.distance_far` | Distance points before the start of the data | ระยะทางชี้ไปก่อนจุดเริ่มต้นของข้อมูล |  |
| `zlib.repeat` | Repeat code without a previous length | รหัสซ้ำโดยไม่มีความยาวก่อนหน้า |  |
| `zlib.stored_short` | Truncated stored block | บล็อกที่จัดเก็บถูกตัดทอน |  |
| `zlib.truncated` | Compressed data is truncated | ข้อมูลที่บีบอัดถูกตัดทอน |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | คอมไพเลอร์ GhOGhNOOS |  |
| `cmd.about` | About | เกี่ยวกับ |  |
| `cmd.ast` | Show Syntax Tree | แสดงต้นไม้ไวยากรณ์ |  |
| `cmd.build` | Build Native Executable | สร้างไฟล์ปฏิบัติการเนทีฟ |  |
| `cmd.change_language` | Change Display Language | เปลี่ยนภาษาที่แสดง |  |
| `cmd.clear_terminal` | Clear Terminal | ล้างเทอร์มินัล |  |
| `cmd.close_editor` | Close Editor | ปิดตัวแก้ไข |  |
| `cmd.command_palette` | Command Palette... | ชุดคำสั่ง... |  |
| `cmd.compile` | Compile | คอมไพล์ |  |
| `cmd.copy` | Copy | คัดลอก |  |
| `cmd.cut` | Cut | ตัด |  |
| `cmd.delete_line` | Delete Line | ลบบรรทัด |  |
| `cmd.exit` | Exit | ออก |  |
| `cmd.explorer` | Explorer | ตัวสำรวจ |  |
| `cmd.find` | Find | ค้นหา |  |
| `cmd.go_to_line` | Go to Line... | ไปที่บรรทัด... |  |
| `cmd.install_extension` | Install VS Code Extension | ติดตั้งส่วนขยาย VS Code |  |
| `cmd.language_guide` | Language Guide | คู่มือภาษา |  |
| `cmd.maximize` | Maximize Window | ขยายหน้าต่างให้ใหญ่สุด |  |
| `cmd.move_line_down` | Move Line Down | ย้ายบรรทัดลง |  |
| `cmd.move_line_up` | Move Line Up | ย้ายบรรทัดขึ้น |  |
| `cmd.new_file` | New File | ไฟล์ใหม่ |  |
| `cmd.new_terminal` | New Terminal | เทอร์มินัลใหม่ |  |
| `cmd.open_folder` | Open Folder... | เปิดโฟลเดอร์... |  |
| `cmd.paste` | Paste | วาง |  |
| `cmd.quick_open` | Go to File... | ไปที่ไฟล์... |  |
| `cmd.redo` | Redo | ทำซ้ำ |  |
| `cmd.replace` | Replace | แทนที่ |  |
| `cmd.reset_zoom` | Reset Zoom | รีเซ็ตการซูม |  |
| `cmd.run` | Run Program | เรียกใช้โปรแกรม |  |
| `cmd.run_view` | Run and Build | เรียกใช้และสร้าง |  |
| `cmd.samples` | Sample Code | โค้ดตัวอย่าง |  |
| `cmd.save` | Save | บันทึก |  |
| `cmd.save_all` | Save All | บันทึกทั้งหมด |  |
| `cmd.search` | Search | ค้นหา |  |
| `cmd.select_all` | Select All | เลือกทั้งหมด |  |
| `cmd.settings` | Open Settings File | เปิดไฟล์การตั้งค่า |  |
| `cmd.toggle_comment` | Toggle Line Comment | สลับความคิดเห็นบรรทัด |  |
| `cmd.toggle_minimap` | Toggle Minimap | สลับแผนที่ย่อ |  |
| `cmd.toggle_panel` | Toggle Panel | สลับแผง |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | สลับแถบด้านข้างหลัก |  |
| `cmd.tokens` | Show Tokens | แสดงโทเค็น |  |
| `cmd.undo` | Undo | เลิกทำ |  |
| `cmd.zoom_in` | Zoom In | ขยาย |  |
| `cmd.zoom_out` | Zoom Out | ย่อ |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | เปิดไฟล์จากตัวสำรวจ หรือกด Ctrl+N เพื่อสร้างไฟล์ |  |
| `explorer.collapse` | Collapse Folders in Explorer | ยุบโฟลเดอร์ในตัวสำรวจ |  |
| `explorer.refresh` | Refresh Explorer | รีเฟรชตัวสำรวจ |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | การรองรับภาษา GhOGhNOOS: ไฮไลต์ไวยากรณ์ สนิปเป็ต วงเล็บ และไอคอนไฟล์ |  |
| `find.none` | No results | ไม่มีผลลัพธ์ |  |
| `find.of` | {i} of {n} | {i} จาก {n} |  |
| `find.placeholder` | Find | ค้นหา |  |
| `find.replace_placeholder` | Replace | แทนที่ |  |
| `folder.placeholder` | Type a folder path and press Enter. | พิมพ์พาธของโฟลเดอร์แล้วกด Enter |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | พิมพ์หมายเลขบรรทัดระหว่าง 1 ถึง {n} |  |
| `lang.placeholder` | Select Display Language | เลือกภาษาที่แสดง |  |
| `menu.edit` | Edit | แก้ไข |  |
| `menu.file` | File | ไฟล์ |  |
| `menu.go` | Go | ไปที่ |  |
| `menu.help` | Help | วิธีใช้ |  |
| `menu.run` | Run | เรียกใช้ |  |
| `menu.selection` | Selection | การเลือก |  |
| `menu.terminal` | Terminal | เทอร์มินัล |  |
| `menu.view` | View | มุมมอง |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS เป็นภาษาโปรแกรม IDE นี้เขียนด้วย GhOGhNOOS ทั้งหมด |  |
| `msg.build_ok` | Executable created: {f} | สร้างไฟล์ปฏิบัติการแล้ว: {f} |  |
| `msg.building` | Building native executable {f}... | กำลังสร้างไฟล์ปฏิบัติการเนทีฟ {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | คอมไพล์สำเร็จ |  |
| `msg.compiling` | Compiling {f}... | กำลังคอมไพล์ {f}... |  |
| `msg.created` | Created {f} | สร้างแล้ว: {f} |  |
| `msg.debug` | Debug ({m}): | ดีบัก ({m}): |  |
| `msg.done` | Done. | เสร็จสิ้น |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | ติดตั้งส่วนขยาย VS Code ไม่สำเร็จ |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | ติดตั้งส่วนขยาย VS Code ใน {p} แล้ว โหลด VS Code ใหม่เพื่อใช้งาน |  |
| `msg.folder_missing` | Folder not found: {f} | ไม่พบโฟลเดอร์: {f} |  |
| `msg.language` | Display language: {l} | ภาษาที่แสดง: {l} |  |
| `msg.open_qq` | Open a .gh file first. | เปิดไฟล์ .gh ก่อน |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | GhOGhNOOS IDE พร้อมใช้งาน |  |
| `msg.run_ok` | Program finished successfully. | โปรแกรมทำงานเสร็จสมบูรณ์ |  |
| `msg.running` | Running {f}: | กำลังเรียกใช้ {f}: |  |
| `msg.save_failed` | Could not save {f} | ไม่สามารถบันทึก {f} |  |
| `msg.saved` | Saved {f} | บันทึกแล้ว: {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | คำสั่งทำงานในโฟลเดอร์โปรเจกต์ (จำกัด 10 วินาที) |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | โปรแกรมจะหยุดอัตโนมัติหลังจาก 10 วินาที |  |
| `palette.placeholder` | Type the name of a command to run. | พิมพ์ชื่อคำสั่งที่จะเรียกใช้ |  |
| `panel.close` | Close Panel | ปิดแผง |  |
| `panel.messages` | MESSAGES | ข้อความ |  |
| `panel.output` | OUTPUT | เอาต์พุต |  |
| `panel.problems` | PROBLEMS | ปัญหา |  |
| `panel.terminal` | TERMINAL | เทอร์มินัล |  |
| `problems.none` | No problems have been detected in the workspace. | ไม่พบปัญหาในพื้นที่ทำงาน |  |
| `quickopen.placeholder` | Search files by name | ค้นหาไฟล์ตามชื่อ |  |
| `search.none` | No results found. | ไม่พบผลลัพธ์ |  |
| `search.placeholder` | Search | ค้นหา |  |
| `search.results` | Results: {n} (files: {f}) | ผลลัพธ์: {n} (ไฟล์: {f}) |  |
| `status.errors` | Errors in program | มีข้อผิดพลาดในโปรแกรม |  |
| `status.ln_col` | Ln {l}, Col {c} | บรรทัด {l}, คอลัมน์ {c} |  |
| `status.ready` | Ready | พร้อม |  |
| `status.spaces` | Spaces: 4 | ช่องว่าง: 4 |  |
| `view.explorer` | EXPLORER | ตัวสำรวจ |  |
| `view.nothing_built` | Nothing has been built yet. | ยังไม่มีการสร้างสิ่งใด |  |
| `view.outputs` | BUILD OUTPUTS | ผลลัพธ์การสร้าง |  |
| `view.run` | RUN AND BUILD | เรียกใช้และสร้าง |  |
| `view.search` | SEARCH | ค้นหา |  |
