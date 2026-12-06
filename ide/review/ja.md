# GhOGhNOOS translation review — 日本語 (ja)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | 内部エラー: 未定義のラベル |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | «{2}» の引数 {1} は {3} である必要がありますが {4} です |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | 関数 «{1}»: 必要な引数の数: {2}、指定された数: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | {1} 値を {2} 変数に格納できません |  |
| `check.bad_target` | Invalid assignment target | 無効な代入先です |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | 演算子の両辺の型が異なります: {1} と {2} (自動変換はありません。int() または float() を使用してください) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue はループ内でのみ使用できます |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | 組み込み関数 «{1}»: 必要な引数の数: {2}、指定された数: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | 型パラメーター «{1}» を引数から推論できません |  |
| `check.comparison` | comparison | 比較 |  |
| `check.cond_bool` | The condition must be Bool, not {1} | 条件は {1} ではなく Bool である必要があります |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | 宣言された型 {1} が値の型 {2} と一致しません |  |
| `check.dup_arg` | Argument «{1}» is repeated | 引数 «{1}» が重複しています |  |
| `check.dup_field` | Field «{1}» is repeated | フィールド «{1}» が重複しています |  |
| `check.dup_fn` | Function «{1}» is defined more than once | 関数 «{1}» が複数回定義されています |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | グローバル変数 «{1}» が複数回定義されています |  |
| `check.dup_param` | Parameter «{1}» is repeated | パラメーター «{1}» が重複しています |  |
| `check.dup_type` | Type «{1}» is defined more than once | 型 «{1}» が複数回定義されています |  |
| `check.dup_variant` | Variant «{1}» is repeated | バリアント «{1}» が重複しています |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | 空のリストには型がありません。型を書いてください (例: let xs: [Int] = []) |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | 空の Map には型がありません。型を書いてください (例: {1}) |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float は Int/Float/Str 引数を 1 つ受け取ります |  |
| `check.for_range` | The bounds of a for range must be Int | for 範囲の境界は Int である必要があります |  |
| `check.for_type` | A for loop cannot iterate over type {1} | for ループで型 {1} を反復処理することはできません |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | 変数 «{1}» は変更できません。var で宣言してください |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | {2} に対する «{1}» の実装にメソッド «{3}» がありません |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | «{2}» の実装のメソッド «{1}» が trait のシグネチャと一致しません |  |
| `check.index_type` | The index must be Int, not {1} | インデックスは {1} ではなく Int である必要があります |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int は Int/Float/Bool/Str 引数を 1 つ受け取ります |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | パラメーター «{1}» の型が不明です。型を書いてください (例: (x: Int) => x) |  |
| `check.len_arg` | len takes exactly one Str argument | len は Str 引数を 1 つだけ受け取ります |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | ループ条件は {1} ではなく Bool である必要があります |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | Map のキーは Int、Str、Bool のいずれかである必要があります ({1} は不可) |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | Map のキーは {2} ではなく {1} である必要があります |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match が網羅的ではありません。次のバリアントが未対応です: {1} |  |
| `check.match_type` | match is not possible on type {1} | 型 {1} に match は使用できません |  |
| `check.match_wild` | match on {1} needs a _ arm | {1} に対する match には _ の分岐が必要です |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | 関数 «{1}» はすべてのパスで {2} 値を返す必要があります |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | リストの要素は同じ型である必要があります: {1} と {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» は変更可能な変数 (var) にのみ使用できます |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | struct «{1}» に «{2}» という名前のフィールドはありません |  |
| `check.no_fields` | Type {1} has no fields | 型 {1} にはフィールドがありません |  |
| `check.no_method` | Type {1} has no method named «{2}» | 型 {1} に «{2}» という名前のメソッドはありません |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | enum «{1}» に «{2}» という名前のバリアントはありません |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | None の型が不明です。型を書いてください (例: {1}) |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» は関数ではないため呼び出せません |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | 型 {1} は trait «{2}» を実装していません |  |
| `check.not_indexable` | Type {1} cannot be indexed | 型 {1} はインデックス参照できません |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | 演算子 {1} は型 {2} に対して定義されていません |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | パターン «{1}» は型 {2} に合いません |  |
| `check.print_unit` | A Unit value cannot be printed | Unit 値は出力できません |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | 変数 «{1}» はこのスコープで既に定義されています |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | 名前 «{1}» は組み込み関数用に予約されています |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Result の完全な型が不明です。型を書いてください (例: {1}) |  |
| `check.return_outside` | return is not allowed outside a function | 関数の外では return を使用できません |  |
| `check.return_type` | The function must return {1} but returns {2} | 関数は {1} を返す必要がありますが {2} を返しています |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str は Unit 以外の引数を 1 つだけ受け取ります |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? は Option または Result を返す関数の中でのみ使用できます |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | ? のエラー型 ({1}) が関数のエラー型 ({2}) と一致しません |  |
| `check.try_type` | ? cannot be used on type {1} | 型 {1} に ? は使用できません |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | 型 «{1}»: 必要な型パラメーターの数: {2}、指定された数: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | この演算子は型 {1} には使用できません |  |
| `check.undefined_fn` | Function «{1}» is not defined | 関数 «{1}» は定義されていません |  |
| `check.undefined_var` | Variable «{1}» is not defined | 変数 «{1}» は定義されていません |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Unit 値は変数に格納できません |  |
| `check.unknown_trait` | Trait «{1}» is not defined | trait «{1}» は定義されていません |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | バリアント «{1}»: 必要な値の数: {2}、指定された数: {3} |  |
| `err.prefix` | error [line {1}]: {2} | エラー [{1} 行目]: {2} |  |
| `font.invalid` | Invalid font file | 無効なフォント ファイル |  |
| `font.missing_table` | The font has no {1} table | フォントに {1} テーブルがありません |  |
| `font.no_cmap` | The font has no usable cmap | フォントに使用可能な cmap がありません |  |
| `font.read_failed` | Could not read font «{1}»: {2} | フォント «{1}» を読み取れませんでした: {2} |  |
| `gen.bool_binary` | Bool binary operator | Bool 二項演算子 |  |
| `gen.break_outside` | break outside a loop | ループ外の break |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | 組み込み関数 «{1}» (現在はインタープリターのみ) |  |
| `gen.continue_outside` | continue outside a loop | ループ外の continue |  |
| `gen.float_fn` | the float function | float 関数 |  |
| `gen.float_type` | the Float type | Float 型 |  |
| `gen.fn_missing` | function not found | 関数が見つかりません |  |
| `gen.globals` | global variables (interpreter only for now) | グローバル変数 (現在はインタープリターのみ) |  |
| `gen.int_binary` | Int binary operator | Int 二項演算子 |  |
| `gen.int_conv` | int() on Float and Str | Float と Str に対する int() |  |
| `gen.internal` | Internal code generator error: {1} | コード ジェネレーターの内部エラー: {1} |  |
| `gen.len_non_str` | len on a non-Str value | Str 以外の値に対する len |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct、enum、match、リスト、Map (現在はインタープリターのみ) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option、Result、匿名関数、\|> (現在はインタープリターのみ) |  |
| `gen.print_type` | printing this type | この型の出力 |  |
| `gen.rt_div0` | runtime error: division by zero | 実行時エラー: 0 による除算 |  |
| `gen.rt_oom` | runtime error: out of heap memory | 実行時エラー: heap メモリが不足しています |  |
| `gen.rt_overflow` | runtime error: integer overflow | 実行時エラー: 整数オーバーフロー |  |
| `gen.str_order` | ordering comparison of strings | 文字列の順序比較 |  |
| `gen.str_type` | str() on this type | この型に対する str() |  |
| `gen.unary` | unary operator | 単項演算子 |  |
| `gen.unit_op` | operator on Unit | Unit に対する演算 |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} はネイティブ バックエンドでまだサポートされていません (run コマンドを使用してください) |  |
| `gen.unsupported_word` | unsupported | 未サポート |  |
| `gen.var_missing` | variable not found | 変数が見つかりません |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | 不明なエスケープ シーケンス: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | 無効な浮動小数点数です |  |
| `lex.bad_hex` | Invalid hexadecimal number | 無効な 16 進数です |  |
| `lex.bang` | '!' alone is not allowed; use not or != | '!' 単独は使用できません。not または != を使用してください |  |
| `lex.dot` | A single '.' is not part of the language yet | 単独の '.' はまだ言語の一部ではありません |  |
| `lex.extra_paren` | Unexpected closing parenthesis | 余分な閉じかっこがあります |  |
| `lex.indent` | Indentation does not match any outer level | インデントが外側のどのレベルとも一致しません |  |
| `lex.int_too_big` | Integer literal is too large | 整数リテラルが大きすぎます |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | コードではペルシア語/アラビア語の数字は使用できません。0-9 を使用してください (文字列内では使用可) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» はキーワードではありません。GhOGhNOOS のコードは英語で書きます: «{2}» を使用してください |  |
| `lex.tab` | Tabs are not allowed; use spaces | タブは使用できません。スペースを使用してください |  |
| `lex.unclosed_paren` | Unclosed parenthesis | かっこが閉じられていません |  |
| `lex.unknown_char` | Unknown character: '{1}' | 不明な文字: '{1}' |  |
| `lex.unterminated` | Unterminated string | 文字列が閉じられていません |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | 組み込み関数 «{1}» は実装されていません |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | «{1}» の実行に失敗しました: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | プログラムは {1} ミリ秒後に停止されました (制限時間に達しました) |  |
| `main.built` | Built: {1} ({2} bytes) | ビルドしました: {1} ({2} バイト) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | モジュール «{1}» が見つかりません (ファイル {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | モジュール «{1}» には宣言 (fn、struct、enum、global、import) のみ含めることができます |  |
| `main.no_file` | error: no file path was given | エラー: ファイル パスが指定されていません |  |
| `main.ok` | OK: no errors found | OK: エラーは見つかりませんでした |  |
| `main.options` | Options: | オプション: |  |
| `main.perm_read` | Reading the permissions failed: {1} | アクセス許可の読み取りに失敗しました: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | 実行権限の設定に失敗しました: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | ファイル «{1}» を読み取れません: {2} |  |
| `main.thread` | Could not create a thread | スレッドを作成できませんでした |  |
| `main.u_ast` | show the syntax tree | 構文ツリーを表示 |  |
| `main.u_build` | build a native executable (Linux x86-64) | ネイティブ実行ファイルをビルド (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | 組み込み関数を一覧表示 |  |
| `main.u_check` | check syntax and types only | 構文と型のみをチェック |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | エラーを error:LINE: メッセージ の形式で出力 (ツールと IDE 用) |  |
| `main.u_lang` | message language: one of 30 language codes (default: GH_LANG or fa) | メッセージの言語: 30 言語コードのいずれか (既定: GH_LANG または fa) |  |
| `main.u_run` | type-check and run with the interpreter | 型チェックしてインタープリターで実行 |  |
| `main.u_tokens` | show the tokens | トークンを表示 |  |
| `main.u_version` | show the version | バージョンを表示 |  |
| `main.unknown_cmd` | Unknown command: {1} | 不明なコマンド: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | 言語 «{1}» はサポートされていません。言語: {2} |  |
| `main.usage` | Usage: | 使用法: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | «{1}» の書き込みに失敗しました: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | エラー [{1} 行目]: 無効な式: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | パラメーター名の後の ':' |  |
| `parse.end_of_line` | end of line | 行末 |  |
| `parse.enum_name` | an enum name | enum 名 |  |
| `parse.expected` | Expected {1} but found {2} | {1} が必要ですが {2} が見つかりました |  |
| `parse.field_name` | a field name | フィールド名 |  |
| `parse.fn_name` | a function name | 関数名 |  |
| `parse.global_name` | a global variable name | グローバル変数名 |  |
| `parse.indent` | an indented block | インデントされたブロック |  |
| `parse.loop_var` | a loop variable name | ループ変数名 |  |
| `parse.member_name` | a method or field name | メソッド名またはフィールド名 |  |
| `parse.module_name` | a module name | モジュール名 |  |
| `parse.newline_after_colon` | a new line after ':' | ':' の後の改行 |  |
| `parse.param_name` | a parameter name | パラメーター名 |  |
| `parse.pattern` | a pattern | パターン |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | \|> の右側は関数呼び出しである必要があります |  |
| `parse.struct_name` | a struct name | struct 名 |  |
| `parse.trait_name` | a trait name | trait 名 |  |
| `parse.type_name` | a type name | 型名 |  |
| `parse.type_param_name` | a type parameter name | 型パラメーター名 |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | 型 «{1}» は存在しません (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | 変数名 |  |
| `parse.variant_name` | a variant name | バリアント名 |  |
| `plat.closed` | The display connection was closed | ディスプレイ接続が閉じられました |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | ディスプレイ {1} への接続に失敗しました: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | ウィンドウまたはキャンバスがまだ開かれていません (先に win_open または canvas_open を呼び出してください) |  |
| `plat.no_display` | The DISPLAY variable is not set | DISPLAY 変数が設定されていません |  |
| `plat.no_window` | The window is not open | ウィンドウが開いていません |  |
| `plat.refused` | The display refused the connection: {1} | ディスプレイが接続を拒否しました: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | ディスプレイへの送信に失敗しました: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | 警告: ウィンドウを開けませんでした ({1})。オフスクリーン キャンバスで続行します |  |
| `plat.x11_error` | X11 error code {1} | X11 エラー コード {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | PNG チャンクが切り詰められています |  |
| `png.bad_color` | Unknown PNG color type | 不明な PNG カラー タイプ |  |
| `png.bad_data` | Invalid PNG data | 無効な PNG データ |  |
| `png.bad_filter` | Invalid PNG filter | 無効な PNG フィルター |  |
| `png.not_png` | Not a PNG file | PNG ファイルではありません |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | 8 ビットのノンインターレース PNG のみサポートしています |  |
| `png.short` | Image data is too short | 画像データが短すぎます |  |
| `rt.bad_conv` | invalid conversion | 無効な変換 |  |
| `rt.bad_op` | invalid operator (internal error) | 無効な演算子 (内部エラー) |  |
| `rt.bad_types` | incompatible types (internal error) | 互換性のない型 (内部エラー) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | 無効な単項演算子 (内部エラー) |  |
| `rt.div0` | division by zero | 0 による除算 |  |
| `rt.expect_bool` | internal error: expected Bool | 内部エラー: Bool が必要です |  |
| `rt.expect_int` | internal error: expected Int | 内部エラー: Int が必要です |  |
| `rt.index` | Index {1} is out of range (length {2}) | インデックス {1} は範囲外です (長さ {2}) |  |
| `rt.len_str` | len only works on Str | len は Str にのみ使用できます |  |
| `rt.no_key` | Key {1} is not in the Map | キー {1} は Map にありません |  |
| `rt.overflow` | integer overflow | 整数オーバーフロー |  |
| `rt.pop_empty` | pop is not possible on an empty list | 空のリストに pop は使用できません |  |
| `rt.prefix` | runtime error [line {1}]: {2} | 実行時エラー [{1} 行目]: {2} |  |
| `rt.rem0` | remainder of division by zero | 0 による剰余 |  |
| `rt.stack` | Recursion is too deep (stack overflow) | 再帰が深すぎます (スタック オーバーフロー) |  |
| `rt.str_to_float` | The string cannot be converted to Float | 文字列を Float に変換できません |  |
| `rt.str_to_int` | The string cannot be converted to Int | 文字列を Int に変換できません |  |
| `rt.undefined_fn` | undefined function | 未定義の関数 |  |
| `rt.undefined_var` | undefined variable | 未定義の変数 |  |
| `rt.unwrap_err` | unwrap on Err: {1} | Err に対する unwrap: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | None に unwrap は使用できません |  |
| `zlib.bad_block` | Invalid block type | 無効なブロック タイプ |  |
| `zlib.bad_distance` | Invalid distance | 無効な距離 |  |
| `zlib.bad_huffman` | Invalid Huffman code | 無効なハフマン符号 |  |
| `zlib.bad_length` | Invalid length | 無効な長さ |  |
| `zlib.distance_far` | Distance points before the start of the data | 距離がデータの先頭より前を指しています |  |
| `zlib.repeat` | Repeat code without a previous length | 前の長さがない繰り返し符号 |  |
| `zlib.stored_short` | Truncated stored block | 格納ブロックが切り詰められています |  |
| `zlib.truncated` | Compressed data is truncated | 圧縮データが切り詰められています |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | GhOGhNOOS コンパイラ |  |
| `cmd.about` | About | バージョン情報 |  |
| `cmd.ast` | Show Syntax Tree | 構文ツリーを表示 |  |
| `cmd.build` | Build Native Executable | ネイティブ実行ファイルをビルド |  |
| `cmd.change_language` | Change Display Language | 表示言語を変更 |  |
| `cmd.clear_terminal` | Clear Terminal | ターミナルのクリア |  |
| `cmd.close_editor` | Close Editor | エディターを閉じる |  |
| `cmd.command_palette` | Command Palette... | コマンド パレット... |  |
| `cmd.compile` | Compile | コンパイル |  |
| `cmd.copy` | Copy | コピー |  |
| `cmd.cut` | Cut | 切り取り |  |
| `cmd.delete_line` | Delete Line | 行の削除 |  |
| `cmd.exit` | Exit | 終了 |  |
| `cmd.explorer` | Explorer | エクスプローラー |  |
| `cmd.find` | Find | 検索 |  |
| `cmd.go_to_line` | Go to Line... | 行に移動... |  |
| `cmd.install_extension` | Install VS Code Extension | VS Code 拡張機能をインストール |  |
| `cmd.language_guide` | Language Guide | 言語ガイド |  |
| `cmd.maximize` | Maximize Window | ウィンドウを最大化 |  |
| `cmd.move_line_down` | Move Line Down | 行を下へ移動 |  |
| `cmd.move_line_up` | Move Line Up | 行を上へ移動 |  |
| `cmd.new_file` | New File | 新しいファイル |  |
| `cmd.new_terminal` | New Terminal | 新しいターミナル |  |
| `cmd.open_folder` | Open Folder... | フォルダーを開く... |  |
| `cmd.paste` | Paste | 貼り付け |  |
| `cmd.quick_open` | Go to File... | ファイルに移動... |  |
| `cmd.redo` | Redo | やり直し |  |
| `cmd.replace` | Replace | 置換 |  |
| `cmd.reset_zoom` | Reset Zoom | ズームのリセット |  |
| `cmd.run` | Run Program | プログラムを実行 |  |
| `cmd.run_view` | Run and Build | 実行とビルド |  |
| `cmd.samples` | Sample Code | サンプル コード |  |
| `cmd.save` | Save | 保存 |  |
| `cmd.save_all` | Save All | すべて保存 |  |
| `cmd.search` | Search | 検索 |  |
| `cmd.select_all` | Select All | すべて選択 |  |
| `cmd.settings` | Open Settings File | 設定ファイルを開く |  |
| `cmd.toggle_comment` | Toggle Line Comment | 行コメントの切り替え |  |
| `cmd.toggle_minimap` | Toggle Minimap | ミニマップの切り替え |  |
| `cmd.toggle_panel` | Toggle Panel | パネルの切り替え |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | プライマリ サイド バーの切り替え |  |
| `cmd.tokens` | Show Tokens | トークンを表示 |  |
| `cmd.undo` | Undo | 元に戻す |  |
| `cmd.zoom_in` | Zoom In | 拡大 |  |
| `cmd.zoom_out` | Zoom Out | 縮小 |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | エクスプローラーからファイルを開くか、Ctrl+N で新規作成します。 |  |
| `explorer.collapse` | Collapse Folders in Explorer | エクスプローラーのフォルダーを折りたたむ |  |
| `explorer.refresh` | Refresh Explorer | エクスプローラーを最新の情報に更新 |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | GhOGhNOOS 言語サポート: 構文ハイライト、スニペット、かっこ、ファイル アイコン。 |  |
| `find.none` | No results | 結果なし |  |
| `find.of` | {i} of {n} | {n} 件中 {i} 件目 |  |
| `find.placeholder` | Find | 検索 |  |
| `find.replace_placeholder` | Replace | 置換 |  |
| `folder.placeholder` | Type a folder path and press Enter. | フォルダーのパスを入力して Enter を押してください。 |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | 1 から {n} までの行番号を入力してください。 |  |
| `lang.placeholder` | Select Display Language | 表示言語の選択 |  |
| `menu.edit` | Edit | 編集 |  |
| `menu.file` | File | ファイル |  |
| `menu.go` | Go | 移動 |  |
| `menu.help` | Help | ヘルプ |  |
| `menu.run` | Run | 実行 |  |
| `menu.selection` | Selection | 選択 |  |
| `menu.terminal` | Terminal | ターミナル |  |
| `menu.view` | View | 表示 |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS はプログラミング言語です。この IDE はすべて GhOGhNOOS で書かれています。 |  |
| `msg.build_ok` | Executable created: {f} | 実行ファイルを作成しました: {f} |  |
| `msg.building` | Building native executable {f}... | ネイティブ実行ファイル {f} をビルドしています... |  |
| `msg.compile_ok` | Compilation finished successfully. | コンパイルが正常に完了しました。 |  |
| `msg.compiling` | Compiling {f}... | {f} をコンパイルしています... |  |
| `msg.created` | Created {f} | 作成しました: {f} |  |
| `msg.debug` | Debug ({m}): | デバッグ ({m}): |  |
| `msg.done` | Done. | 完了。 |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | VS Code 拡張機能のインストールに失敗しました。 |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | VS Code 拡張機能を {p} にインストールしました。VS Code を再読み込みしてください。 |  |
| `msg.folder_missing` | Folder not found: {f} | フォルダーが見つかりません: {f} |  |
| `msg.language` | Display language: {l} | 表示言語: {l} |  |
| `msg.open_qq` | Open a .gh file first. | まず .gh ファイルを開いてください。 |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | GhOGhNOOS IDE の準備ができました。 |  |
| `msg.run_ok` | Program finished successfully. | プログラムが正常に終了しました。 |  |
| `msg.running` | Running {f}: | {f} を実行中: |  |
| `msg.save_failed` | Could not save {f} | {f} を保存できませんでした |  |
| `msg.saved` | Saved {f} | 保存しました: {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | コマンドはプロジェクト フォルダーで実行されます (10 秒制限)。 |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | プログラムは 10 秒後に自動的に停止します。 |  |
| `palette.placeholder` | Type the name of a command to run. | 実行するコマンドの名前を入力してください。 |  |
| `panel.close` | Close Panel | パネルを閉じる |  |
| `panel.messages` | MESSAGES | メッセージ |  |
| `panel.output` | OUTPUT | 出力 |  |
| `panel.problems` | PROBLEMS | 問題 |  |
| `panel.terminal` | TERMINAL | ターミナル |  |
| `problems.none` | No problems have been detected in the workspace. | ワークスペースで問題は検出されていません。 |  |
| `quickopen.placeholder` | Search files by name | 名前でファイルを検索 |  |
| `search.none` | No results found. | 結果が見つかりません。 |  |
| `search.placeholder` | Search | 検索 |  |
| `search.results` | Results: {n} (files: {f}) | 結果: {n} (ファイル: {f}) |  |
| `status.errors` | Errors in program | プログラムにエラーがあります |  |
| `status.ln_col` | Ln {l}, Col {c} | 行 {l}、列 {c} |  |
| `status.ready` | Ready | 準備完了 |  |
| `status.spaces` | Spaces: 4 | スペース: 4 |  |
| `view.explorer` | EXPLORER | エクスプローラー |  |
| `view.nothing_built` | Nothing has been built yet. | まだ何もビルドされていません。 |  |
| `view.outputs` | BUILD OUTPUTS | ビルド出力 |  |
| `view.run` | RUN AND BUILD | 実行とビルド |  |
| `view.search` | SEARCH | 検索 |  |
