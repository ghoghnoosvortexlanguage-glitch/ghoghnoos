# Qoqnoos translation review — 繁體中文 (zh-TW)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (150)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | 內部錯誤: 未定義的標籤 |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | «{2}» 的第 {1} 個引數必須是 {3}，但實際是 {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | 函式 «{1}»: 應有引數個數: {2}，實際: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | 無法將 {1} 值儲存到 {2} 變數中 |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | 運算子兩側的型別不同: {1} 和 {2}（沒有自動轉換；請使用 int() 或 float()） |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue 只能在迴圈內使用 |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | 內建函式 «{1}»: 應有引數個數: {2}，實際: {3} |  |
| `check.comparison` | comparison | 比較 |  |
| `check.cond_bool` | The condition must be Bool, not {1} | 條件必須是 Bool，而不是 {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | 宣告的型別 {1} 與值的型別 {2} 不相符 |  |
| `check.dup_fn` | Function «{1}» is defined more than once | 函式 «{1}» 重複定義 |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | 全域變數 «{1}» 重複定義 |  |
| `check.dup_param` | Parameter «{1}» is repeated | 參數 «{1}» 重複 |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float 接受一個 Int/Float/Str 引數 |  |
| `check.for_range` | The bounds of a for range must be Int | for 範圍的邊界必須是 Int |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | 變數 «{1}» 不可變更；請使用 var 宣告 |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int 接受一個 Int/Float/Bool/Str 引數 |  |
| `check.len_arg` | len takes exactly one Str argument | len 只接受一個 Str 引數 |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | 迴圈條件必須是 Bool，而不是 {1} |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | 函式 «{1}» 必須在所有路徑上傳回 {2} 值 |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | 運算子 {1} 未針對型別 {2} 定義 |  |
| `check.print_unit` | A Unit value cannot be printed | 無法列印 Unit 值 |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | 變數 «{1}» 已在此範圍中定義 |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | 名稱 «{1}» 保留給內建函式 |  |
| `check.return_outside` | return is not allowed outside a function | 不允許在函式外使用 return |  |
| `check.return_type` | The function must return {1} but returns {2} | 函式必須傳回 {1}，但傳回了 {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str 只接受一個非 Unit 引數 |  |
| `check.unary_type` | The operator cannot be used on type {1} | 此運算子不能用於型別 {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | 函式 «{1}» 未定義 |  |
| `check.undefined_var` | Variable «{1}» is not defined | 變數 «{1}» 未定義 |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Unit 值不能儲存在變數中 |  |
| `err.prefix` | error [line {1}]: {2} | 錯誤 [第 {1} 行]: {2} |  |
| `font.invalid` | Invalid font file | 無效的字型檔 |  |
| `font.missing_table` | The font has no {1} table | 字型沒有 {1} 表格 |  |
| `font.no_cmap` | The font has no usable cmap | 字型沒有可用的 cmap |  |
| `font.read_failed` | Could not read font «{1}»: {2} | 無法讀取字型 «{1}»: {2} |  |
| `gen.bool_binary` | Bool binary operator | Bool 二元運算子 |  |
| `gen.break_outside` | break outside a loop | 迴圈外的 break |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | 內建函式 «{1}»（目前僅限直譯器） |  |
| `gen.continue_outside` | continue outside a loop | 迴圈外的 continue |  |
| `gen.float_fn` | the float function | float 函式 |  |
| `gen.float_type` | the Float type | Float 型別 |  |
| `gen.fn_missing` | function not found | 找不到函式 |  |
| `gen.globals` | global variables (interpreter only for now) | 全域變數（目前僅限直譯器） |  |
| `gen.int_binary` | Int binary operator | Int 二元運算子 |  |
| `gen.int_conv` | int() on Float and Str | 對 Float 和 Str 使用 int() |  |
| `gen.internal` | Internal code generator error: {1} | 程式碼產生器內部錯誤: {1} |  |
| `gen.len_non_str` | len on a non-Str value | 對非 Str 值使用 len |  |
| `gen.print_type` | printing this type | 列印此型別 |  |
| `gen.rt_div0` | runtime error: division by zero | 執行階段錯誤: 除以零 |  |
| `gen.rt_oom` | runtime error: out of heap memory | 執行階段錯誤: heap 記憶體不足 |  |
| `gen.rt_overflow` | runtime error: integer overflow | 執行階段錯誤: 整數溢位 |  |
| `gen.str_order` | ordering comparison of strings | 字串的順序比較 |  |
| `gen.str_type` | str() on this type | 對此型別使用 str() |  |
| `gen.unary` | unary operator | 一元運算子 |  |
| `gen.unit_op` | operator on Unit | 對 Unit 的運算 |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: 原生後端尚不支援 {2}（請使用 run 命令） |  |
| `gen.unsupported_word` | unsupported | 不支援 |  |
| `gen.var_missing` | variable not found | 找不到變數 |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | 未知的逸出序列: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | 無效的浮點數 |  |
| `lex.bad_hex` | Invalid hexadecimal number | 無效的十六進位數 |  |
| `lex.bang` | '!' alone is not allowed; use not or != | 不允許單獨使用 '!'；請使用 not 或 != |  |
| `lex.dot` | A single '.' is not part of the language yet | 單獨的 '.' 尚不是語言的一部分 |  |
| `lex.extra_paren` | Unexpected closing parenthesis | 多餘的右括號 |  |
| `lex.indent` | Indentation does not match any outer level | 縮排與外層任何層級都不相符 |  |
| `lex.int_too_big` | Integer literal is too large | 整數常值太大 |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | 程式碼中不允許使用波斯/阿拉伯數字；請使用 0-9（字串中可以使用） |  |
| `lex.persian_kw` | «{1}» is not a keyword; Qoqnoos code is written in English: use «{2}» | «{1}» 不是關鍵字；Qoqnoos 程式碼以英文撰寫：請使用 «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | 不允許使用定位字元；請使用空格 |  |
| `lex.unclosed_paren` | Unclosed parenthesis | 括號未閉合 |  |
| `lex.unknown_char` | Unknown character: '{1}' | 未知字元: '{1}' |  |
| `lex.unterminated` | Unterminated string | 字串未結束 |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | 內建函式 «{1}» 尚未實作 |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | 執行 «{1}» 失敗: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | 程式在 {1} 毫秒後被停止（已達時間限制） |  |
| `main.built` | Built: {1} ({2} bytes) | 已建置: {1} ({2} 位元組) |  |
| `main.no_file` | error: no file path was given | 錯誤: 未提供檔案路徑 |  |
| `main.ok` | OK: no errors found | 正確: 未發現錯誤 |  |
| `main.options` | Options: | 選項: |  |
| `main.perm_read` | Reading the permissions failed: {1} | 讀取權限失敗: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | 設定執行權限失敗: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | 無法讀取檔案 «{1}»: {2} |  |
| `main.thread` | Could not create a thread | 無法建立執行緒 |  |
| `main.u_ast` | show the syntax tree | 顯示語法樹 |  |
| `main.u_build` | build a native executable (Linux x86-64) | 建置原生可執行檔 (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | 列出內建函式 |  |
| `main.u_check` | check syntax and types only | 僅檢查語法和型別 |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | 以 error:LINE: 訊息 的形式輸出錯誤（供工具和 IDE 使用） |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | 訊息語言: 30 種語言代碼之一（預設: QQ_LANG 或 fa） |  |
| `main.u_run` | type-check and run with the interpreter | 檢查型別並以直譯器執行 |  |
| `main.u_tokens` | show the tokens | 顯示語彙單元 |  |
| `main.u_version` | show the version | 顯示版本 |  |
| `main.unknown_cmd` | Unknown command: {1} | 未知命令: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | 不支援語言 «{1}»；可用語言: {2} |  |
| `main.usage` | Usage: | 用法: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | 寫入 «{1}» 失敗: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | 錯誤 [第 {1} 行]: 無效的運算式: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | 參數名稱後的 ':' |  |
| `parse.end_of_line` | end of line | 行尾 |  |
| `parse.expected` | Expected {1} but found {2} | 應為 {1}，但找到 {2} |  |
| `parse.fn_name` | a function name | 函式名稱 |  |
| `parse.global_name` | a global variable name | 全域變數名稱 |  |
| `parse.indent` | an indented block | 縮排的程式碼區塊 |  |
| `parse.loop_var` | a loop variable name | 迴圈變數名稱 |  |
| `parse.newline_after_colon` | a new line after ':' | ':' 後的新行 |  |
| `parse.param_name` | a parameter name | 參數名稱 |  |
| `parse.type_name` | a type name | 型別名稱 |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | 型別 «{1}» 不存在 (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | 變數名稱 |  |
| `plat.closed` | The display connection was closed | 顯示器連線已關閉 |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | 連線到顯示器 {1} 失敗: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | 尚未開啟視窗或畫布（請先呼叫 win_open 或 canvas_open） |  |
| `plat.no_display` | The DISPLAY variable is not set | 未設定 DISPLAY 變數 |  |
| `plat.no_window` | The window is not open | 視窗未開啟 |  |
| `plat.refused` | The display refused the connection: {1} | 顯示器拒絕了連線: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | 傳送到顯示器失敗: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | 警告: 無法開啟視窗 ({1})；繼續使用離屏畫布 |  |
| `plat.x11_error` | X11 error code {1} | X11 錯誤代碼 {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | PNG 區塊被截斷 |  |
| `png.bad_color` | Unknown PNG color type | 未知的 PNG 色彩類型 |  |
| `png.bad_data` | Invalid PNG data | 無效的 PNG 資料 |  |
| `png.bad_filter` | Invalid PNG filter | 無效的 PNG 篩選器 |  |
| `png.not_png` | Not a PNG file | 不是 PNG 檔案 |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | 僅支援 8 位元非交錯式 PNG |  |
| `png.short` | Image data is too short | 影像資料太短 |  |
| `rt.bad_conv` | invalid conversion | 無效的轉換 |  |
| `rt.bad_op` | invalid operator (internal error) | 無效的運算子（內部錯誤） |  |
| `rt.bad_types` | incompatible types (internal error) | 型別不相容（內部錯誤） |  |
| `rt.bad_unary` | invalid unary operator (internal error) | 無效的一元運算子（內部錯誤） |  |
| `rt.div0` | division by zero | 除以零 |  |
| `rt.expect_bool` | internal error: expected Bool | 內部錯誤: 應為 Bool |  |
| `rt.expect_int` | internal error: expected Int | 內部錯誤: 應為 Int |  |
| `rt.len_str` | len only works on Str | len 只能用於 Str |  |
| `rt.overflow` | integer overflow | 整數溢位 |  |
| `rt.prefix` | runtime error [line {1}]: {2} | 執行階段錯誤 [第 {1} 行]: {2} |  |
| `rt.rem0` | remainder of division by zero | 對零取餘數 |  |
| `rt.stack` | Recursion is too deep (stack overflow) | 遞迴太深（堆疊溢位） |  |
| `rt.str_to_float` | The string cannot be converted to Float | 無法將字串轉換為 Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | 無法將字串轉換為 Int |  |
| `rt.undefined_fn` | undefined function | 未定義的函式 |  |
| `rt.undefined_var` | undefined variable | 未定義的變數 |  |
| `zlib.bad_block` | Invalid block type | 無效的區塊類型 |  |
| `zlib.bad_distance` | Invalid distance | 無效的距離 |  |
| `zlib.bad_huffman` | Invalid Huffman code | 無效的霍夫曼碼 |  |
| `zlib.bad_length` | Invalid length | 無效的長度 |  |
| `zlib.distance_far` | Distance points before the start of the data | 距離指向資料開頭之前 |  |
| `zlib.repeat` | Repeat code without a previous length | 沒有前一個長度的重複碼 |  |
| `zlib.stored_short` | Truncated stored block | 儲存區塊被截斷 |  |
| `zlib.truncated` | Compressed data is truncated | 壓縮資料被截斷 |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | Qoqnoos Compiler | Qoqnoos 編譯器 |  |
| `cmd.about` | About | 關於 |  |
| `cmd.ast` | Show Syntax Tree | 顯示語法樹 |  |
| `cmd.build` | Build Native Executable | 建置原生可執行檔 |  |
| `cmd.change_language` | Change Display Language | 變更顯示語言 |  |
| `cmd.clear_terminal` | Clear Terminal | 清除終端機 |  |
| `cmd.close_editor` | Close Editor | 關閉編輯器 |  |
| `cmd.command_palette` | Command Palette... | 命令選擇區... |  |
| `cmd.compile` | Compile | 編譯 |  |
| `cmd.copy` | Copy | 複製 |  |
| `cmd.cut` | Cut | 剪下 |  |
| `cmd.delete_line` | Delete Line | 刪除行 |  |
| `cmd.exit` | Exit | 結束 |  |
| `cmd.explorer` | Explorer | 檔案總管 |  |
| `cmd.find` | Find | 尋找 |  |
| `cmd.go_to_line` | Go to Line... | 移至行... |  |
| `cmd.install_extension` | Install VS Code Extension | 安裝 VS Code 擴充功能 |  |
| `cmd.language_guide` | Language Guide | 語言指南 |  |
| `cmd.maximize` | Maximize Window | 最大化視窗 |  |
| `cmd.move_line_down` | Move Line Down | 下移一行 |  |
| `cmd.move_line_up` | Move Line Up | 上移一行 |  |
| `cmd.new_file` | New File | 新增檔案 |  |
| `cmd.new_terminal` | New Terminal | 新增終端機 |  |
| `cmd.open_folder` | Open Folder... | 開啟資料夾... |  |
| `cmd.paste` | Paste | 貼上 |  |
| `cmd.quick_open` | Go to File... | 移至檔案... |  |
| `cmd.redo` | Redo | 取消復原 |  |
| `cmd.replace` | Replace | 取代 |  |
| `cmd.reset_zoom` | Reset Zoom | 重設縮放 |  |
| `cmd.run` | Run Program | 執行程式 |  |
| `cmd.run_view` | Run and Build | 執行與建置 |  |
| `cmd.samples` | Sample Code | 範例程式碼 |  |
| `cmd.save` | Save | 儲存 |  |
| `cmd.save_all` | Save All | 全部儲存 |  |
| `cmd.search` | Search | 搜尋 |  |
| `cmd.select_all` | Select All | 全選 |  |
| `cmd.settings` | Open Settings File | 開啟設定檔 |  |
| `cmd.toggle_comment` | Toggle Line Comment | 切換行註解 |  |
| `cmd.toggle_minimap` | Toggle Minimap | 切換縮圖 |  |
| `cmd.toggle_panel` | Toggle Panel | 切換面板 |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | 切換主要側邊欄 |  |
| `cmd.tokens` | Show Tokens | 顯示語彙單元 |  |
| `cmd.undo` | Undo | 復原 |  |
| `cmd.zoom_in` | Zoom In | 放大 |  |
| `cmd.zoom_out` | Zoom Out | 縮小 |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | 從檔案總管開啟檔案，或按 Ctrl+N 建立檔案。 |  |
| `explorer.collapse` | Collapse Folders in Explorer | 摺疊檔案總管中的資料夾 |  |
| `explorer.refresh` | Refresh Explorer | 重新整理檔案總管 |  |
| `ext.description` | Qoqnoos language support: syntax highlighting, snippets, brackets and file icons. | Qoqnoos 語言支援：語法醒目提示、程式碼片段、括號配對與檔案圖示。 |  |
| `find.none` | No results | 沒有結果 |  |
| `find.of` | {i} of {n} | 第 {i} 項，共 {n} 項 |  |
| `find.placeholder` | Find | 尋找 |  |
| `find.replace_placeholder` | Replace | 取代 |  |
| `folder.placeholder` | Type a folder path and press Enter. | 輸入資料夾路徑並按 Enter。 |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | 輸入 1 到 {n} 之間的行號。 |  |
| `lang.placeholder` | Select Display Language | 選取顯示語言 |  |
| `menu.edit` | Edit | 編輯 |  |
| `menu.file` | File | 檔案 |  |
| `menu.go` | Go | 移至 |  |
| `menu.help` | Help | 說明 |  |
| `menu.run` | Run | 執行 |  |
| `menu.selection` | Selection | 選取項目 |  |
| `menu.terminal` | Terminal | 終端機 |  |
| `menu.view` | View | 檢視 |  |
| `msg.about` | Qoqnoos is a programming language. This IDE is written entirely in Qoqnoos. | Qoqnoos 是一種程式語言。此 IDE 完全以 Qoqnoos 撰寫。 |  |
| `msg.build_ok` | Executable created: {f} | 已建立可執行檔: {f} |  |
| `msg.building` | Building native executable {f}... | 正在建置原生可執行檔 {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | 編譯成功完成。 |  |
| `msg.compiling` | Compiling {f}... | 正在編譯 {f}... |  |
| `msg.created` | Created {f} | 已建立 {f} |  |
| `msg.debug` | Debug ({m}): | 偵錯 ({m}): |  |
| `msg.done` | Done. | 完成。 |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | 安裝 VS Code 擴充功能失敗。 |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | VS Code 擴充功能已安裝於 {p}。請重新載入 VS Code 以使用。 |  |
| `msg.folder_missing` | Folder not found: {f} | 找不到資料夾: {f} |  |
| `msg.language` | Display language: {l} | 顯示語言: {l} |  |
| `msg.open_qq` | Open a .qq file first. | 請先開啟 .qq 檔案。 |  |
| `msg.ready` | Qoqnoos IDE is ready. | Qoqnoos IDE 已就緒。 |  |
| `msg.run_ok` | Program finished successfully. | 程式成功結束。 |  |
| `msg.running` | Running {f}: | 正在執行 {f}: |  |
| `msg.save_failed` | Could not save {f} | 無法儲存 {f} |  |
| `msg.saved` | Saved {f} | 已儲存 {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | 命令在專案資料夾中執行（限時 10 秒）。 |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | 程式會在 10 秒後自動停止。 |  |
| `palette.placeholder` | Type the name of a command to run. | 輸入要執行的命令名稱。 |  |
| `panel.close` | Close Panel | 關閉面板 |  |
| `panel.messages` | MESSAGES | 訊息 |  |
| `panel.output` | OUTPUT | 輸出 |  |
| `panel.problems` | PROBLEMS | 問題 |  |
| `panel.terminal` | TERMINAL | 終端機 |  |
| `problems.none` | No problems have been detected in the workspace. | 未在工作區偵測到任何問題。 |  |
| `quickopen.placeholder` | Search files by name | 依名稱搜尋檔案 |  |
| `search.none` | No results found. | 找不到結果。 |  |
| `search.placeholder` | Search | 搜尋 |  |
| `search.results` | Results: {n} (files: {f}) | 結果: {n}（檔案: {f}） |  |
| `status.errors` | Errors in program | 程式中有錯誤 |  |
| `status.ln_col` | Ln {l}, Col {c} | 行 {l}，欄 {c} |  |
| `status.ready` | Ready | 就緒 |  |
| `status.spaces` | Spaces: 4 | 空格: 4 |  |
| `view.explorer` | EXPLORER | 檔案總管 |  |
| `view.nothing_built` | Nothing has been built yet. | 尚未建置任何內容。 |  |
| `view.outputs` | BUILD OUTPUTS | 建置輸出 |  |
| `view.run` | RUN AND BUILD | 執行與建置 |  |
| `view.search` | SEARCH | 搜尋 |  |
