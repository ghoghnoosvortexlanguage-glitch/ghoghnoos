# Qoqnoos translation review — Tiếng Việt (vi)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (150)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | lỗi nội bộ: nhãn chưa được định nghĩa |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | Đối số {1} của «{2}» phải là {3} nhưng là {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Hàm «{1}»: số đối số cần: {2}, đã truyền: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Không thể lưu giá trị {1} vào biến {2} |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Kiểu của hai toán hạng khác nhau: {1} và {2} (không có chuyển đổi tự động; hãy dùng int() hoặc float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue chỉ được dùng bên trong vòng lặp |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Hàm dựng sẵn «{1}»: số đối số cần: {2}, đã truyền: {3} |  |
| `check.comparison` | comparison | phép so sánh |  |
| `check.cond_bool` | The condition must be Bool, not {1} | Điều kiện phải là Bool, không phải {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Kiểu đã khai báo {1} không khớp với kiểu giá trị {2} |  |
| `check.dup_fn` | Function «{1}» is defined more than once | Hàm «{1}» được định nghĩa nhiều lần |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | Biến toàn cục «{1}» được định nghĩa nhiều lần |  |
| `check.dup_param` | Parameter «{1}» is repeated | Tham số «{1}» bị lặp lại |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float nhận một đối số Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | Giới hạn của khoảng for phải là Int |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | Biến «{1}» không thể thay đổi; hãy khai báo bằng var |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int nhận một đối số Int/Float/Bool/Str |  |
| `check.len_arg` | len takes exactly one Str argument | len nhận đúng một đối số Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | Điều kiện vòng lặp phải là Bool, không phải {1} |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | Hàm «{1}» phải trả về giá trị {2} trên mọi nhánh |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | Toán tử {1} không được định nghĩa cho kiểu {2} |  |
| `check.print_unit` | A Unit value cannot be printed | Không thể in giá trị Unit |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | Biến «{1}» đã được định nghĩa trong phạm vi này |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | Tên «{1}» được dành riêng cho hàm dựng sẵn |  |
| `check.return_outside` | return is not allowed outside a function | Không được dùng return bên ngoài hàm |  |
| `check.return_type` | The function must return {1} but returns {2} | Hàm phải trả về {1} nhưng lại trả về {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str nhận đúng một đối số (không phải Unit) |  |
| `check.unary_type` | The operator cannot be used on type {1} | Không thể dùng toán tử với kiểu {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | Hàm «{1}» chưa được định nghĩa |  |
| `check.undefined_var` | Variable «{1}» is not defined | Biến «{1}» chưa được định nghĩa |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Không thể lưu giá trị Unit vào biến |  |
| `err.prefix` | error [line {1}]: {2} | lỗi [dòng {1}]: {2} |  |
| `font.invalid` | Invalid font file | Tệp phông chữ không hợp lệ |  |
| `font.missing_table` | The font has no {1} table | Phông chữ không có bảng {1} |  |
| `font.no_cmap` | The font has no usable cmap | Phông chữ không có cmap dùng được |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Không thể đọc phông chữ «{1}»: {2} |  |
| `gen.bool_binary` | Bool binary operator | toán tử hai ngôi Bool |  |
| `gen.break_outside` | break outside a loop | break bên ngoài vòng lặp |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | hàm dựng sẵn «{1}» (hiện chỉ có trong trình thông dịch) |  |
| `gen.continue_outside` | continue outside a loop | continue bên ngoài vòng lặp |  |
| `gen.float_fn` | the float function | hàm float |  |
| `gen.float_type` | the Float type | kiểu Float |  |
| `gen.fn_missing` | function not found | không tìm thấy hàm |  |
| `gen.globals` | global variables (interpreter only for now) | biến toàn cục (hiện chỉ có trong trình thông dịch) |  |
| `gen.int_binary` | Int binary operator | toán tử hai ngôi Int |  |
| `gen.int_conv` | int() on Float and Str | int() trên Float và Str |  |
| `gen.internal` | Internal code generator error: {1} | Lỗi nội bộ của trình sinh mã: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len trên giá trị không phải Str |  |
| `gen.print_type` | printing this type | in kiểu này |  |
| `gen.rt_div0` | runtime error: division by zero | lỗi thời gian chạy: chia cho không |  |
| `gen.rt_oom` | runtime error: out of heap memory | lỗi thời gian chạy: hết bộ nhớ heap |  |
| `gen.rt_overflow` | runtime error: integer overflow | lỗi thời gian chạy: tràn số nguyên |  |
| `gen.str_order` | ordering comparison of strings | so sánh thứ tự chuỗi |  |
| `gen.str_type` | str() on this type | str() trên kiểu này |  |
| `gen.unary` | unary operator | toán tử một ngôi |  |
| `gen.unit_op` | operator on Unit | toán tử trên Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} chưa được backend gốc hỗ trợ (hãy dùng lệnh run) |  |
| `gen.unsupported_word` | unsupported | không được hỗ trợ |  |
| `gen.var_missing` | variable not found | không tìm thấy biến |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Chuỗi thoát không xác định: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Số thực không hợp lệ |  |
| `lex.bad_hex` | Invalid hexadecimal number | Số thập lục phân không hợp lệ |  |
| `lex.bang` | '!' alone is not allowed; use not or != | Không cho phép '!' đứng riêng; hãy dùng not hoặc != |  |
| `lex.dot` | A single '.' is not part of the language yet | Dấu '.' đứng riêng chưa thuộc ngôn ngữ |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Dấu ngoặc đóng không mong đợi |  |
| `lex.indent` | Indentation does not match any outer level | Thụt lề không khớp với cấp bên ngoài nào |  |
| `lex.int_too_big` | Integer literal is too large | Hằng số nguyên quá lớn |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Không cho phép chữ số Ba Tư/Ả Rập trong mã; hãy dùng 0-9 (được phép trong chuỗi) |  |
| `lex.persian_kw` | «{1}» is not a keyword; Qoqnoos code is written in English: use «{2}» | «{1}» không phải từ khóa; mã Qoqnoos được viết bằng tiếng Anh: hãy dùng «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Không cho phép ký tự tab; hãy dùng dấu cách |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Dấu ngoặc chưa được đóng |  |
| `lex.unknown_char` | Unknown character: '{1}' | Ký tự không xác định: '{1}' |  |
| `lex.unterminated` | Unterminated string | Chuỗi chưa được đóng |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | Hàm dựng sẵn «{1}» chưa được triển khai |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Chạy «{1}» thất bại: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Chương trình đã bị dừng sau {1} ms (hết thời gian) |  |
| `main.built` | Built: {1} ({2} bytes) | Đã xây dựng: {1} ({2} byte) |  |
| `main.no_file` | error: no file path was given | lỗi: chưa cung cấp đường dẫn tệp |  |
| `main.ok` | OK: no errors found | OK: không tìm thấy lỗi |  |
| `main.options` | Options: | Tùy chọn: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Đọc quyền thất bại: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Đặt quyền thực thi thất bại: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Không thể đọc tệp «{1}»: {2} |  |
| `main.thread` | Could not create a thread | Không thể tạo luồng |  |
| `main.u_ast` | show the syntax tree | hiển thị cây cú pháp |  |
| `main.u_build` | build a native executable (Linux x86-64) | xây dựng tệp thực thi gốc (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | liệt kê các hàm dựng sẵn |  |
| `main.u_check` | check syntax and types only | chỉ kiểm tra cú pháp và kiểu |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | in lỗi dạng error:LINE: thông báo (cho công cụ và IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | ngôn ngữ thông báo: một trong 30 mã ngôn ngữ (mặc định: QQ_LANG hoặc fa) |  |
| `main.u_run` | type-check and run with the interpreter | kiểm tra kiểu và chạy bằng trình thông dịch |  |
| `main.u_tokens` | show the tokens | hiển thị token |  |
| `main.u_version` | show the version | hiển thị phiên bản |  |
| `main.unknown_cmd` | Unknown command: {1} | Lệnh không xác định: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | Ngôn ngữ «{1}» không được hỗ trợ; các ngôn ngữ: {2} |  |
| `main.usage` | Usage: | Cách dùng: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | Ghi «{1}» thất bại: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | lỗi [dòng {1}]: biểu thức không hợp lệ: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' sau tên tham số |  |
| `parse.end_of_line` | end of line | cuối dòng |  |
| `parse.expected` | Expected {1} but found {2} | Cần {1} nhưng tìm thấy {2} |  |
| `parse.fn_name` | a function name | tên hàm |  |
| `parse.global_name` | a global variable name | tên biến toàn cục |  |
| `parse.indent` | an indented block | khối được thụt lề |  |
| `parse.loop_var` | a loop variable name | tên biến vòng lặp |  |
| `parse.newline_after_colon` | a new line after ':' | dòng mới sau ':' |  |
| `parse.param_name` | a parameter name | tên tham số |  |
| `parse.type_name` | a type name | tên kiểu |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Kiểu «{1}» không tồn tại (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | tên biến |  |
| `plat.closed` | The display connection was closed | Kết nối màn hình đã bị đóng |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Kết nối tới màn hình {1} thất bại: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Chưa có cửa sổ hay khung vẽ nào được mở (hãy gọi win_open hoặc canvas_open trước) |  |
| `plat.no_display` | The DISPLAY variable is not set | Biến DISPLAY chưa được đặt |  |
| `plat.no_window` | The window is not open | Cửa sổ chưa được mở |  |
| `plat.refused` | The display refused the connection: {1} | Màn hình đã từ chối kết nối: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Gửi tới màn hình thất bại: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | cảnh báo: không thể mở cửa sổ ({1}); tiếp tục với khung vẽ ngoài màn hình |  |
| `plat.x11_error` | X11 error code {1} | Mã lỗi X11 {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Khối PNG bị cắt cụt |  |
| `png.bad_color` | Unknown PNG color type | Kiểu màu PNG không xác định |  |
| `png.bad_data` | Invalid PNG data | Dữ liệu PNG không hợp lệ |  |
| `png.bad_filter` | Invalid PNG filter | Bộ lọc PNG không hợp lệ |  |
| `png.not_png` | Not a PNG file | Không phải tệp PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Chỉ hỗ trợ PNG 8 bit không xen kẽ |  |
| `png.short` | Image data is too short | Dữ liệu ảnh quá ngắn |  |
| `rt.bad_conv` | invalid conversion | chuyển đổi không hợp lệ |  |
| `rt.bad_op` | invalid operator (internal error) | toán tử không hợp lệ (lỗi nội bộ) |  |
| `rt.bad_types` | incompatible types (internal error) | kiểu không tương thích (lỗi nội bộ) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | toán tử một ngôi không hợp lệ (lỗi nội bộ) |  |
| `rt.div0` | division by zero | chia cho không |  |
| `rt.expect_bool` | internal error: expected Bool | lỗi nội bộ: cần Bool |  |
| `rt.expect_int` | internal error: expected Int | lỗi nội bộ: cần Int |  |
| `rt.len_str` | len only works on Str | len chỉ dùng được với Str |  |
| `rt.overflow` | integer overflow | tràn số nguyên |  |
| `rt.prefix` | runtime error [line {1}]: {2} | lỗi thời gian chạy [dòng {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | phần dư của phép chia cho không |  |
| `rt.stack` | Recursion is too deep (stack overflow) | Đệ quy quá sâu (tràn ngăn xếp) |  |
| `rt.str_to_float` | The string cannot be converted to Float | Không thể chuyển chuỗi thành Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | Không thể chuyển chuỗi thành Int |  |
| `rt.undefined_fn` | undefined function | hàm chưa được định nghĩa |  |
| `rt.undefined_var` | undefined variable | biến chưa được định nghĩa |  |
| `zlib.bad_block` | Invalid block type | Kiểu khối không hợp lệ |  |
| `zlib.bad_distance` | Invalid distance | Khoảng cách không hợp lệ |  |
| `zlib.bad_huffman` | Invalid Huffman code | Mã Huffman không hợp lệ |  |
| `zlib.bad_length` | Invalid length | Độ dài không hợp lệ |  |
| `zlib.distance_far` | Distance points before the start of the data | Khoảng cách trỏ về trước điểm bắt đầu dữ liệu |  |
| `zlib.repeat` | Repeat code without a previous length | Mã lặp không có độ dài trước đó |  |
| `zlib.stored_short` | Truncated stored block | Khối lưu trữ bị cắt cụt |  |
| `zlib.truncated` | Compressed data is truncated | Dữ liệu nén bị cắt cụt |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | Qoqnoos Compiler | Trình biên dịch Qoqnoos |  |
| `cmd.about` | About | Giới thiệu |  |
| `cmd.ast` | Show Syntax Tree | Hiển thị cây cú pháp |  |
| `cmd.build` | Build Native Executable | Xây dựng tệp thực thi gốc |  |
| `cmd.change_language` | Change Display Language | Thay đổi ngôn ngữ hiển thị |  |
| `cmd.clear_terminal` | Clear Terminal | Xóa terminal |  |
| `cmd.close_editor` | Close Editor | Đóng trình soạn thảo |  |
| `cmd.command_palette` | Command Palette... | Bảng lệnh... |  |
| `cmd.compile` | Compile | Biên dịch |  |
| `cmd.copy` | Copy | Sao chép |  |
| `cmd.cut` | Cut | Cắt |  |
| `cmd.delete_line` | Delete Line | Xóa dòng |  |
| `cmd.exit` | Exit | Thoát |  |
| `cmd.explorer` | Explorer | Trình khám phá |  |
| `cmd.find` | Find | Tìm |  |
| `cmd.go_to_line` | Go to Line... | Đi tới dòng... |  |
| `cmd.install_extension` | Install VS Code Extension | Cài đặt tiện ích mở rộng VS Code |  |
| `cmd.language_guide` | Language Guide | Hướng dẫn ngôn ngữ |  |
| `cmd.maximize` | Maximize Window | Phóng to cửa sổ |  |
| `cmd.move_line_down` | Move Line Down | Di chuyển dòng xuống |  |
| `cmd.move_line_up` | Move Line Up | Di chuyển dòng lên |  |
| `cmd.new_file` | New File | Tệp mới |  |
| `cmd.new_terminal` | New Terminal | Terminal mới |  |
| `cmd.open_folder` | Open Folder... | Mở thư mục... |  |
| `cmd.paste` | Paste | Dán |  |
| `cmd.quick_open` | Go to File... | Đi tới tệp... |  |
| `cmd.redo` | Redo | Làm lại |  |
| `cmd.replace` | Replace | Thay thế |  |
| `cmd.reset_zoom` | Reset Zoom | Đặt lại thu phóng |  |
| `cmd.run` | Run Program | Chạy chương trình |  |
| `cmd.run_view` | Run and Build | Chạy và xây dựng |  |
| `cmd.samples` | Sample Code | Mã mẫu |  |
| `cmd.save` | Save | Lưu |  |
| `cmd.save_all` | Save All | Lưu tất cả |  |
| `cmd.search` | Search | Tìm kiếm |  |
| `cmd.select_all` | Select All | Chọn tất cả |  |
| `cmd.settings` | Open Settings File | Mở tệp cài đặt |  |
| `cmd.toggle_comment` | Toggle Line Comment | Bật/tắt chú thích dòng |  |
| `cmd.toggle_minimap` | Toggle Minimap | Bật/tắt bản đồ thu nhỏ |  |
| `cmd.toggle_panel` | Toggle Panel | Bật/tắt bảng |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Bật/tắt thanh bên chính |  |
| `cmd.tokens` | Show Tokens | Hiển thị token |  |
| `cmd.undo` | Undo | Hoàn tác |  |
| `cmd.zoom_in` | Zoom In | Phóng to |  |
| `cmd.zoom_out` | Zoom Out | Thu nhỏ |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Mở một tệp từ trình khám phá hoặc nhấn Ctrl+N để tạo tệp. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Thu gọn thư mục trong trình khám phá |  |
| `explorer.refresh` | Refresh Explorer | Làm mới trình khám phá |  |
| `ext.description` | Qoqnoos language support: syntax highlighting, snippets, brackets and file icons. | Hỗ trợ ngôn ngữ Qoqnoos: tô sáng cú pháp, đoạn mã, dấu ngoặc và biểu tượng tệp. |  |
| `find.none` | No results | Không có kết quả |  |
| `find.of` | {i} of {n} | {i} trên {n} |  |
| `find.placeholder` | Find | Tìm |  |
| `find.replace_placeholder` | Replace | Thay thế |  |
| `folder.placeholder` | Type a folder path and press Enter. | Nhập đường dẫn thư mục rồi nhấn Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Nhập số dòng từ 1 đến {n}. |  |
| `lang.placeholder` | Select Display Language | Chọn ngôn ngữ hiển thị |  |
| `menu.edit` | Edit | Chỉnh sửa |  |
| `menu.file` | File | Tệp |  |
| `menu.go` | Go | Đi |  |
| `menu.help` | Help | Trợ giúp |  |
| `menu.run` | Run | Chạy |  |
| `menu.selection` | Selection | Vùng chọn |  |
| `menu.terminal` | Terminal | Terminal |  |
| `menu.view` | View | Xem |  |
| `msg.about` | Qoqnoos is a programming language. This IDE is written entirely in Qoqnoos. | Qoqnoos là một ngôn ngữ lập trình. IDE này được viết hoàn toàn bằng Qoqnoos. |  |
| `msg.build_ok` | Executable created: {f} | Đã tạo tệp thực thi: {f} |  |
| `msg.building` | Building native executable {f}... | Đang xây dựng tệp thực thi gốc {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | Biên dịch thành công. |  |
| `msg.compiling` | Compiling {f}... | Đang biên dịch {f}... |  |
| `msg.created` | Created {f} | Đã tạo {f} |  |
| `msg.debug` | Debug ({m}): | Gỡ lỗi ({m}): |  |
| `msg.done` | Done. | Xong. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | Cài đặt tiện ích VS Code thất bại. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | Đã cài tiện ích VS Code vào {p}. Hãy tải lại VS Code để sử dụng. |  |
| `msg.folder_missing` | Folder not found: {f} | Không tìm thấy thư mục: {f} |  |
| `msg.language` | Display language: {l} | Ngôn ngữ hiển thị: {l} |  |
| `msg.open_qq` | Open a .qq file first. | Hãy mở một tệp .qq trước. |  |
| `msg.ready` | Qoqnoos IDE is ready. | IDE Qoqnoos đã sẵn sàng. |  |
| `msg.run_ok` | Program finished successfully. | Chương trình kết thúc thành công. |  |
| `msg.running` | Running {f}: | Đang chạy {f}: |  |
| `msg.save_failed` | Could not save {f} | Không thể lưu {f} |  |
| `msg.saved` | Saved {f} | Đã lưu {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Lệnh chạy trong thư mục dự án (giới hạn 10 giây). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Chương trình tự động dừng sau 10 giây. |  |
| `palette.placeholder` | Type the name of a command to run. | Nhập tên lệnh cần chạy. |  |
| `panel.close` | Close Panel | Đóng bảng |  |
| `panel.messages` | MESSAGES | THÔNG BÁO |  |
| `panel.output` | OUTPUT | ĐẦU RA |  |
| `panel.problems` | PROBLEMS | VẤN ĐỀ |  |
| `panel.terminal` | TERMINAL | TERMINAL |  |
| `problems.none` | No problems have been detected in the workspace. | Không phát hiện vấn đề nào trong không gian làm việc. |  |
| `quickopen.placeholder` | Search files by name | Tìm tệp theo tên |  |
| `search.none` | No results found. | Không tìm thấy kết quả. |  |
| `search.placeholder` | Search | Tìm kiếm |  |
| `search.results` | Results: {n} (files: {f}) | Kết quả: {n} (tệp: {f}) |  |
| `status.errors` | Errors in program | Chương trình có lỗi |  |
| `status.ln_col` | Ln {l}, Col {c} | Dòng {l}, Cột {c} |  |
| `status.ready` | Ready | Sẵn sàng |  |
| `status.spaces` | Spaces: 4 | Dấu cách: 4 |  |
| `view.explorer` | EXPLORER | TRÌNH KHÁM PHÁ |  |
| `view.nothing_built` | Nothing has been built yet. | Chưa có gì được xây dựng. |  |
| `view.outputs` | BUILD OUTPUTS | KẾT QUẢ XÂY DỰNG |  |
| `view.run` | RUN AND BUILD | CHẠY VÀ XÂY DỰNG |  |
| `view.search` | SEARCH | TÌM KIẾM |  |
