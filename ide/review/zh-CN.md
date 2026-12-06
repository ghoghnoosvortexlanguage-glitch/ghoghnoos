# GhOGhNOOS translation review — 简体中文 (zh-CN)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | 内部错误: 未定义的标签 |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | «{2}» 的第 {1} 个参数必须是 {3}，但实际是 {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | 函数 «{1}»: 应有参数个数: {2}，实际: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | 不能将 {1} 值存储到 {2} 变量中 |  |
| `check.bad_target` | Invalid assignment target | 无效的赋值目标 |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | 运算符两侧的类型不同: {1} 和 {2}（没有自动转换；请使用 int() 或 float()） |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue 只能在循环内使用 |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | 内置函数 «{1}»: 应有参数个数: {2}，实际: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | 无法从参数推断类型参数 «{1}» |  |
| `check.comparison` | comparison | 比较 |  |
| `check.cond_bool` | The condition must be Bool, not {1} | 条件必须是 Bool，而不是 {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | 声明的类型 {1} 与值的类型 {2} 不匹配 |  |
| `check.dup_arg` | Argument «{1}» is repeated | 参数 «{1}» 重复 |  |
| `check.dup_field` | Field «{1}» is repeated | 字段 «{1}» 重复 |  |
| `check.dup_fn` | Function «{1}» is defined more than once | 函数 «{1}» 被重复定义 |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | 全局变量 «{1}» 被重复定义 |  |
| `check.dup_param` | Parameter «{1}» is repeated | 参数 «{1}» 重复 |  |
| `check.dup_type` | Type «{1}» is defined more than once | 类型 «{1}» 被重复定义 |  |
| `check.dup_variant` | Variant «{1}» is repeated | 变体 «{1}» 重复 |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | 空列表没有类型；请写出类型，例如 let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | 空 Map 没有类型；请写出类型，例如 {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float 接受一个 Int/Float/Str 参数 |  |
| `check.for_range` | The bounds of a for range must be Int | for 范围的边界必须是 Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | for 循环不能遍历类型 {1} |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | 变量 «{1}» 不可变；请使用 var 声明 |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | «{1}» 对 {2} 的实现缺少方法 «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | «{2}» 实现中的方法 «{1}» 与 trait 签名不匹配 |  |
| `check.index_type` | The index must be Int, not {1} | 索引必须是 Int，而不是 {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int 接受一个 Int/Float/Bool/Str 参数 |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | 参数 «{1}» 的类型未知；请写出类型，例如 (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len 只接受一个 Str 参数 |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | 循环条件必须是 Bool，而不是 {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | Map 的键必须是 Int、Str 或 Bool，而不是 {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | Map 的键必须是 {1}，而不是 {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match 不完整；以下变体未被覆盖: {1} |  |
| `check.match_type` | match is not possible on type {1} | 不能对类型 {1} 使用 match |  |
| `check.match_wild` | match on {1} needs a _ arm | 对 {1} 的 match 需要 _ 分支 |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | 函数 «{1}» 必须在所有路径上返回 {2} 值 |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | 列表元素的类型必须相同: {1} 和 {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» 只能用于可变变量 (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | struct «{1}» 没有名为 «{2}» 的字段 |  |
| `check.no_fields` | Type {1} has no fields | 类型 {1} 没有字段 |  |
| `check.no_method` | Type {1} has no method named «{2}» | 类型 {1} 没有名为 «{2}» 的方法 |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | enum «{1}» 没有名为 «{2}» 的变体 |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | None 的类型未知；请写出类型，例如 {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» 不是函数，无法调用 |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | 类型 {1} 没有实现 trait «{2}» |  |
| `check.not_indexable` | Type {1} cannot be indexed | 类型 {1} 不能被索引 |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | 运算符 {1} 未针对类型 {2} 定义 |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | 模式 «{1}» 与类型 {2} 不匹配 |  |
| `check.print_unit` | A Unit value cannot be printed | 不能打印 Unit 值 |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | 变量 «{1}» 已在此作用域中定义 |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | 名称 «{1}» 保留给内置函数 |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Result 的完整类型未知；请写出类型，例如 {1} |  |
| `check.return_outside` | return is not allowed outside a function | 不允许在函数外使用 return |  |
| `check.return_type` | The function must return {1} but returns {2} | 函数必须返回 {1}，但返回了 {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str 只接受一个非 Unit 参数 |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? 只能用在返回 Option 或 Result 的函数中 |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | ? 的错误类型 ({1}) 与函数的错误类型 ({2}) 不匹配 |  |
| `check.try_type` | ? cannot be used on type {1} | 不能对类型 {1} 使用 ? |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | 类型 «{1}»: 应有类型参数个数: {2}，实际: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | 该运算符不能用于类型 {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | 函数 «{1}» 未定义 |  |
| `check.undefined_var` | Variable «{1}» is not defined | 变量 «{1}» 未定义 |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Unit 值不能存储在变量中 |  |
| `check.unknown_trait` | Trait «{1}» is not defined | trait «{1}» 未定义 |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | 变体 «{1}»: 应有值的个数: {2}，实际: {3} |  |
| `err.prefix` | error [line {1}]: {2} | 错误 [第 {1} 行]: {2} |  |
| `font.invalid` | Invalid font file | 无效的字体文件 |  |
| `font.missing_table` | The font has no {1} table | 字体没有 {1} 表 |  |
| `font.no_cmap` | The font has no usable cmap | 字体没有可用的 cmap |  |
| `font.read_failed` | Could not read font «{1}»: {2} | 无法读取字体 «{1}»: {2} |  |
| `gen.bool_binary` | Bool binary operator | Bool 二元运算符 |  |
| `gen.break_outside` | break outside a loop | 循环外的 break |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | 内置函数 «{1}»（目前仅限解释器） |  |
| `gen.continue_outside` | continue outside a loop | 循环外的 continue |  |
| `gen.float_fn` | the float function | float 函数 |  |
| `gen.float_type` | the Float type | Float 类型 |  |
| `gen.fn_missing` | function not found | 未找到函数 |  |
| `gen.globals` | global variables (interpreter only for now) | 全局变量（目前仅限解释器） |  |
| `gen.int_binary` | Int binary operator | Int 二元运算符 |  |
| `gen.int_conv` | int() on Float and Str | 对 Float 和 Str 使用 int() |  |
| `gen.internal` | Internal code generator error: {1} | 代码生成器内部错误: {1} |  |
| `gen.len_non_str` | len on a non-Str value | 对非 Str 值使用 len |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct、enum、match、列表和 Map（目前仅限解释器） |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option、Result、匿名函数和 \|>（目前仅限解释器） |  |
| `gen.print_type` | printing this type | 打印此类型 |  |
| `gen.rt_div0` | runtime error: division by zero | 运行时错误: 除以零 |  |
| `gen.rt_oom` | runtime error: out of heap memory | 运行时错误: heap 内存不足 |  |
| `gen.rt_overflow` | runtime error: integer overflow | 运行时错误: 整数溢出 |  |
| `gen.str_order` | ordering comparison of strings | 字符串的顺序比较 |  |
| `gen.str_type` | str() on this type | 对此类型使用 str() |  |
| `gen.unary` | unary operator | 一元运算符 |  |
| `gen.unit_op` | operator on Unit | 对 Unit 的运算 |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: 本机后端尚不支持 {2}（请使用 run 命令） |  |
| `gen.unsupported_word` | unsupported | 不支持 |  |
| `gen.var_missing` | variable not found | 未找到变量 |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | 未知的转义序列: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | 无效的浮点数 |  |
| `lex.bad_hex` | Invalid hexadecimal number | 无效的十六进制数 |  |
| `lex.bang` | '!' alone is not allowed; use not or != | 不允许单独使用 '!'；请使用 not 或 != |  |
| `lex.dot` | A single '.' is not part of the language yet | 单独的 '.' 尚不是语言的一部分 |  |
| `lex.extra_paren` | Unexpected closing parenthesis | 多余的右括号 |  |
| `lex.indent` | Indentation does not match any outer level | 缩进与外层任何级别都不匹配 |  |
| `lex.int_too_big` | Integer literal is too large | 整数字面量太大 |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | 代码中不允许使用波斯/阿拉伯数字；请使用 0-9（字符串中可以使用） |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» 不是关键字；GhOGhNOOS 代码使用英文编写：请使用 «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | 不允许使用制表符；请使用空格 |  |
| `lex.unclosed_paren` | Unclosed parenthesis | 括号未闭合 |  |
| `lex.unknown_char` | Unknown character: '{1}' | 未知字符: '{1}' |  |
| `lex.unterminated` | Unterminated string | 字符串未结束 |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | 内置函数 «{1}» 尚未实现 |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | 运行 «{1}» 失败: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | 程序在 {1} 毫秒后被停止（已到时间限制） |  |
| `main.built` | Built: {1} ({2} bytes) | 已构建: {1} ({2} 字节) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | 找不到模块 «{1}»（文件 {2}） |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | 模块 «{1}» 只能包含声明（fn、struct、enum、global、import） |  |
| `main.no_file` | error: no file path was given | 错误: 未提供文件路径 |  |
| `main.ok` | OK: no errors found | 正确: 未发现错误 |  |
| `main.options` | Options: | 选项: |  |
| `main.perm_read` | Reading the permissions failed: {1} | 读取权限失败: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | 设置执行权限失败: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | 无法读取文件 «{1}»: {2} |  |
| `main.thread` | Could not create a thread | 无法创建线程 |  |
| `main.u_ast` | show the syntax tree | 显示语法树 |  |
| `main.u_build` | build a native executable (Linux x86-64) | 构建本机可执行文件 (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | 列出内置函数 |  |
| `main.u_check` | check syntax and types only | 仅检查语法和类型 |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | 以 error:LINE: 消息 的形式输出错误（供工具和 IDE 使用） |  |
| `main.u_lang` | message language: one of 30 language codes (default: GH_LANG or fa) | 消息语言: 30 种语言代码之一（默认: GH_LANG 或 fa） |  |
| `main.u_run` | type-check and run with the interpreter | 检查类型并用解释器运行 |  |
| `main.u_tokens` | show the tokens | 显示词法单元 |  |
| `main.u_version` | show the version | 显示版本 |  |
| `main.unknown_cmd` | Unknown command: {1} | 未知命令: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | 不支持语言 «{1}»；可用语言: {2} |  |
| `main.usage` | Usage: | 用法: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | 写入 «{1}» 失败: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | 错误 [第 {1} 行]: 无效的表达式: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | 参数名后的 ':' |  |
| `parse.end_of_line` | end of line | 行尾 |  |
| `parse.enum_name` | an enum name | enum 名 |  |
| `parse.expected` | Expected {1} but found {2} | 应为 {1}，但找到 {2} |  |
| `parse.field_name` | a field name | 字段名 |  |
| `parse.fn_name` | a function name | 函数名 |  |
| `parse.global_name` | a global variable name | 全局变量名 |  |
| `parse.indent` | an indented block | 缩进的代码块 |  |
| `parse.loop_var` | a loop variable name | 循环变量名 |  |
| `parse.member_name` | a method or field name | 方法或字段名 |  |
| `parse.module_name` | a module name | 模块名 |  |
| `parse.newline_after_colon` | a new line after ':' | ':' 后的新行 |  |
| `parse.param_name` | a parameter name | 参数名 |  |
| `parse.pattern` | a pattern | 模式 |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | \|> 的右侧必须是函数调用 |  |
| `parse.struct_name` | a struct name | struct 名 |  |
| `parse.trait_name` | a trait name | trait 名 |  |
| `parse.type_name` | a type name | 类型名 |  |
| `parse.type_param_name` | a type parameter name | 类型参数名 |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | 类型 «{1}» 不存在 (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | 变量名 |  |
| `parse.variant_name` | a variant name | 变体名 |  |
| `plat.closed` | The display connection was closed | 显示器连接已关闭 |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | 连接显示器 {1} 失败: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | 尚未打开窗口或画布（请先调用 win_open 或 canvas_open） |  |
| `plat.no_display` | The DISPLAY variable is not set | 未设置 DISPLAY 变量 |  |
| `plat.no_window` | The window is not open | 窗口未打开 |  |
| `plat.refused` | The display refused the connection: {1} | 显示器拒绝了连接: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | 向显示器发送失败: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | 警告: 无法打开窗口 ({1})；继续使用离屏画布 |  |
| `plat.x11_error` | X11 error code {1} | X11 错误代码 {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | PNG 数据块被截断 |  |
| `png.bad_color` | Unknown PNG color type | 未知的 PNG 颜色类型 |  |
| `png.bad_data` | Invalid PNG data | 无效的 PNG 数据 |  |
| `png.bad_filter` | Invalid PNG filter | 无效的 PNG 过滤器 |  |
| `png.not_png` | Not a PNG file | 不是 PNG 文件 |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | 仅支持 8 位非隔行 PNG |  |
| `png.short` | Image data is too short | 图像数据太短 |  |
| `rt.bad_conv` | invalid conversion | 无效的转换 |  |
| `rt.bad_op` | invalid operator (internal error) | 无效的运算符（内部错误） |  |
| `rt.bad_types` | incompatible types (internal error) | 类型不兼容（内部错误） |  |
| `rt.bad_unary` | invalid unary operator (internal error) | 无效的一元运算符（内部错误） |  |
| `rt.div0` | division by zero | 除以零 |  |
| `rt.expect_bool` | internal error: expected Bool | 内部错误: 应为 Bool |  |
| `rt.expect_int` | internal error: expected Int | 内部错误: 应为 Int |  |
| `rt.index` | Index {1} is out of range (length {2}) | 索引 {1} 超出范围（长度 {2}） |  |
| `rt.len_str` | len only works on Str | len 只能用于 Str |  |
| `rt.no_key` | Key {1} is not in the Map | 键 {1} 不在 Map 中 |  |
| `rt.overflow` | integer overflow | 整数溢出 |  |
| `rt.pop_empty` | pop is not possible on an empty list | 不能对空列表执行 pop |  |
| `rt.prefix` | runtime error [line {1}]: {2} | 运行时错误 [第 {1} 行]: {2} |  |
| `rt.rem0` | remainder of division by zero | 对零取余 |  |
| `rt.stack` | Recursion is too deep (stack overflow) | 递归太深（栈溢出） |  |
| `rt.str_to_float` | The string cannot be converted to Float | 无法将字符串转换为 Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | 无法将字符串转换为 Int |  |
| `rt.undefined_fn` | undefined function | 未定义的函数 |  |
| `rt.undefined_var` | undefined variable | 未定义的变量 |  |
| `rt.unwrap_err` | unwrap on Err: {1} | 对 Err 执行 unwrap: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | 不能对 None 执行 unwrap |  |
| `zlib.bad_block` | Invalid block type | 无效的块类型 |  |
| `zlib.bad_distance` | Invalid distance | 无效的距离 |  |
| `zlib.bad_huffman` | Invalid Huffman code | 无效的哈夫曼码 |  |
| `zlib.bad_length` | Invalid length | 无效的长度 |  |
| `zlib.distance_far` | Distance points before the start of the data | 距离指向数据开始之前 |  |
| `zlib.repeat` | Repeat code without a previous length | 没有前一个长度的重复码 |  |
| `zlib.stored_short` | Truncated stored block | 存储块被截断 |  |
| `zlib.truncated` | Compressed data is truncated | 压缩数据被截断 |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | GhOGhNOOS 编译器 |  |
| `cmd.about` | About | 关于 |  |
| `cmd.ast` | Show Syntax Tree | 显示语法树 |  |
| `cmd.build` | Build Native Executable | 构建本机可执行文件 |  |
| `cmd.change_language` | Change Display Language | 更改显示语言 |  |
| `cmd.clear_terminal` | Clear Terminal | 清除终端 |  |
| `cmd.close_editor` | Close Editor | 关闭编辑器 |  |
| `cmd.command_palette` | Command Palette... | 命令面板... |  |
| `cmd.compile` | Compile | 编译 |  |
| `cmd.copy` | Copy | 复制 |  |
| `cmd.cut` | Cut | 剪切 |  |
| `cmd.delete_line` | Delete Line | 删除行 |  |
| `cmd.exit` | Exit | 退出 |  |
| `cmd.explorer` | Explorer | 资源管理器 |  |
| `cmd.find` | Find | 查找 |  |
| `cmd.go_to_line` | Go to Line... | 转到行... |  |
| `cmd.install_extension` | Install VS Code Extension | 安装 VS Code 扩展 |  |
| `cmd.language_guide` | Language Guide | 语言指南 |  |
| `cmd.maximize` | Maximize Window | 最大化窗口 |  |
| `cmd.move_line_down` | Move Line Down | 向下移动行 |  |
| `cmd.move_line_up` | Move Line Up | 向上移动行 |  |
| `cmd.new_file` | New File | 新建文件 |  |
| `cmd.new_terminal` | New Terminal | 新建终端 |  |
| `cmd.open_folder` | Open Folder... | 打开文件夹... |  |
| `cmd.paste` | Paste | 粘贴 |  |
| `cmd.quick_open` | Go to File... | 转到文件... |  |
| `cmd.redo` | Redo | 恢复 |  |
| `cmd.replace` | Replace | 替换 |  |
| `cmd.reset_zoom` | Reset Zoom | 重置缩放 |  |
| `cmd.run` | Run Program | 运行程序 |  |
| `cmd.run_view` | Run and Build | 运行和构建 |  |
| `cmd.samples` | Sample Code | 示例代码 |  |
| `cmd.save` | Save | 保存 |  |
| `cmd.save_all` | Save All | 全部保存 |  |
| `cmd.search` | Search | 搜索 |  |
| `cmd.select_all` | Select All | 全选 |  |
| `cmd.settings` | Open Settings File | 打开设置文件 |  |
| `cmd.toggle_comment` | Toggle Line Comment | 切换行注释 |  |
| `cmd.toggle_minimap` | Toggle Minimap | 切换缩略图 |  |
| `cmd.toggle_panel` | Toggle Panel | 切换面板 |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | 切换主侧栏 |  |
| `cmd.tokens` | Show Tokens | 显示词法单元 |  |
| `cmd.undo` | Undo | 撤销 |  |
| `cmd.zoom_in` | Zoom In | 放大 |  |
| `cmd.zoom_out` | Zoom Out | 缩小 |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | 从资源管理器打开文件，或按 Ctrl+N 新建文件。 |  |
| `explorer.collapse` | Collapse Folders in Explorer | 在资源管理器中折叠文件夹 |  |
| `explorer.refresh` | Refresh Explorer | 刷新资源管理器 |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | GhOGhNOOS 语言支持：语法高亮、代码片段、括号匹配和文件图标。 |  |
| `find.none` | No results | 无结果 |  |
| `find.of` | {i} of {n} | 第 {i} 项，共 {n} 项 |  |
| `find.placeholder` | Find | 查找 |  |
| `find.replace_placeholder` | Replace | 替换 |  |
| `folder.placeholder` | Type a folder path and press Enter. | 键入文件夹路径并按 Enter。 |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | 键入 1 到 {n} 之间的行号。 |  |
| `lang.placeholder` | Select Display Language | 选择显示语言 |  |
| `menu.edit` | Edit | 编辑 |  |
| `menu.file` | File | 文件 |  |
| `menu.go` | Go | 转到 |  |
| `menu.help` | Help | 帮助 |  |
| `menu.run` | Run | 运行 |  |
| `menu.selection` | Selection | 选择 |  |
| `menu.terminal` | Terminal | 终端 |  |
| `menu.view` | View | 查看 |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS 是一种编程语言。此 IDE 完全用 GhOGhNOOS 编写。 |  |
| `msg.build_ok` | Executable created: {f} | 已创建可执行文件: {f} |  |
| `msg.building` | Building native executable {f}... | 正在构建本机可执行文件 {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | 编译成功完成。 |  |
| `msg.compiling` | Compiling {f}... | 正在编译 {f}... |  |
| `msg.created` | Created {f} | 已创建 {f} |  |
| `msg.debug` | Debug ({m}): | 调试 ({m}): |  |
| `msg.done` | Done. | 完成。 |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | 安装 VS Code 扩展失败。 |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | VS Code 扩展已安装到 {p}。请重新加载 VS Code 以使用它。 |  |
| `msg.folder_missing` | Folder not found: {f} | 未找到文件夹: {f} |  |
| `msg.language` | Display language: {l} | 显示语言: {l} |  |
| `msg.open_qq` | Open a .gh file first. | 请先打开一个 .gh 文件。 |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | GhOGhNOOS IDE 已就绪。 |  |
| `msg.run_ok` | Program finished successfully. | 程序成功结束。 |  |
| `msg.running` | Running {f}: | 正在运行 {f}: |  |
| `msg.save_failed` | Could not save {f} | 无法保存 {f} |  |
| `msg.saved` | Saved {f} | 已保存 {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | 命令在项目文件夹中运行（限时 10 秒）。 |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | 程序会在 10 秒后自动停止。 |  |
| `palette.placeholder` | Type the name of a command to run. | 键入要运行的命令名称。 |  |
| `panel.close` | Close Panel | 关闭面板 |  |
| `panel.messages` | MESSAGES | 消息 |  |
| `panel.output` | OUTPUT | 输出 |  |
| `panel.problems` | PROBLEMS | 问题 |  |
| `panel.terminal` | TERMINAL | 终端 |  |
| `problems.none` | No problems have been detected in the workspace. | 未在工作区检测到问题。 |  |
| `quickopen.placeholder` | Search files by name | 按名称搜索文件 |  |
| `search.none` | No results found. | 未找到结果。 |  |
| `search.placeholder` | Search | 搜索 |  |
| `search.results` | Results: {n} (files: {f}) | 结果: {n}（文件: {f}） |  |
| `status.errors` | Errors in program | 程序中有错误 |  |
| `status.ln_col` | Ln {l}, Col {c} | 行 {l}，列 {c} |  |
| `status.ready` | Ready | 就绪 |  |
| `status.spaces` | Spaces: 4 | 空格: 4 |  |
| `view.explorer` | EXPLORER | 资源管理器 |  |
| `view.nothing_built` | Nothing has been built yet. | 尚未构建任何内容。 |  |
| `view.outputs` | BUILD OUTPUTS | 构建输出 |  |
| `view.run` | RUN AND BUILD | 运行和构建 |  |
| `view.search` | SEARCH | 搜索 |  |
