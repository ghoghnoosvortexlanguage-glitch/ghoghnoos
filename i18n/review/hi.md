# Qoqnoos translation review — हिन्दी (hi)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (150)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | आंतरिक त्रुटि: अपरिभाषित लेबल |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | «{2}» का तर्क {1} {3} होना चाहिए लेकिन {4} है |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | फ़ंक्शन «{1}»: अपेक्षित तर्कों की संख्या: {2}, दी गई: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | {1} मान को {2} चर में नहीं रखा जा सकता |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | ऑपरेंड के प्रकार अलग हैं: {1} और {2} (कोई स्वचालित रूपांतरण नहीं; int() या float() का उपयोग करें) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue केवल लूप के अंदर मान्य हैं |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | अंतर्निहित फ़ंक्शन «{1}»: अपेक्षित तर्कों की संख्या: {2}, दी गई: {3} |  |
| `check.comparison` | comparison | तुलना |  |
| `check.cond_bool` | The condition must be Bool, not {1} | शर्त Bool होनी चाहिए, {1} नहीं |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | घोषित प्रकार {1} मान के प्रकार {2} से मेल नहीं खाता |  |
| `check.dup_fn` | Function «{1}» is defined more than once | फ़ंक्शन «{1}» एक से अधिक बार परिभाषित है |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | वैश्विक चर «{1}» एक से अधिक बार परिभाषित है |  |
| `check.dup_param` | Parameter «{1}» is repeated | पैरामीटर «{1}» दोहराया गया है |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float एक Int/Float/Str तर्क लेता है |  |
| `check.for_range` | The bounds of a for range must be Int | for सीमा की सीमाएँ Int होनी चाहिए |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | चर «{1}» अपरिवर्तनीय है; इसे var से घोषित करें |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int एक Int/Float/Bool/Str तर्क लेता है |  |
| `check.len_arg` | len takes exactly one Str argument | len केवल एक Str तर्क लेता है |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | लूप की शर्त Bool होनी चाहिए, {1} नहीं |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | फ़ंक्शन «{1}» को हर पथ पर {2} मान लौटाना चाहिए |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | ऑपरेटर {1} प्रकार {2} के लिए परिभाषित नहीं है |  |
| `check.print_unit` | A Unit value cannot be printed | Unit मान प्रिंट नहीं किया जा सकता |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | चर «{1}» इस दायरे में पहले से परिभाषित है |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | नाम «{1}» अंतर्निहित फ़ंक्शन के लिए आरक्षित है |  |
| `check.return_outside` | return is not allowed outside a function | फ़ंक्शन के बाहर return की अनुमति नहीं है |  |
| `check.return_type` | The function must return {1} but returns {2} | फ़ंक्शन को {1} लौटाना चाहिए लेकिन वह {2} लौटाता है |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str ठीक एक (गैर-Unit) तर्क लेता है |  |
| `check.unary_type` | The operator cannot be used on type {1} | ऑपरेटर का उपयोग प्रकार {1} पर नहीं किया जा सकता |  |
| `check.undefined_fn` | Function «{1}» is not defined | फ़ंक्शन «{1}» परिभाषित नहीं है |  |
| `check.undefined_var` | Variable «{1}» is not defined | चर «{1}» परिभाषित नहीं है |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Unit मान को चर में नहीं रखा जा सकता |  |
| `err.prefix` | error [line {1}]: {2} | त्रुटि [पंक्ति {1}]: {2} |  |
| `font.invalid` | Invalid font file | अमान्य फ़ॉन्ट फ़ाइल |  |
| `font.missing_table` | The font has no {1} table | फ़ॉन्ट में {1} तालिका नहीं है |  |
| `font.no_cmap` | The font has no usable cmap | फ़ॉन्ट में उपयोगी cmap नहीं है |  |
| `font.read_failed` | Could not read font «{1}»: {2} | फ़ॉन्ट «{1}» पढ़ा नहीं जा सका: {2} |  |
| `gen.bool_binary` | Bool binary operator | Bool द्विआधारी ऑपरेटर |  |
| `gen.break_outside` | break outside a loop | लूप के बाहर break |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | अंतर्निहित फ़ंक्शन «{1}» (अभी केवल इंटरप्रेटर में) |  |
| `gen.continue_outside` | continue outside a loop | लूप के बाहर continue |  |
| `gen.float_fn` | the float function | float फ़ंक्शन |  |
| `gen.float_type` | the Float type | Float प्रकार |  |
| `gen.fn_missing` | function not found | फ़ंक्शन नहीं मिला |  |
| `gen.globals` | global variables (interpreter only for now) | वैश्विक चर (अभी केवल इंटरप्रेटर में) |  |
| `gen.int_binary` | Int binary operator | Int द्विआधारी ऑपरेटर |  |
| `gen.int_conv` | int() on Float and Str | Float और Str पर int() |  |
| `gen.internal` | Internal code generator error: {1} | कोड जनरेटर आंतरिक त्रुटि: {1} |  |
| `gen.len_non_str` | len on a non-Str value | गैर-Str मान पर len |  |
| `gen.print_type` | printing this type | इस प्रकार को प्रिंट करना |  |
| `gen.rt_div0` | runtime error: division by zero | रनटाइम त्रुटि: शून्य से भाग |  |
| `gen.rt_oom` | runtime error: out of heap memory | रनटाइम त्रुटि: heap मेमोरी समाप्त |  |
| `gen.rt_overflow` | runtime error: integer overflow | रनटाइम त्रुटि: पूर्णांक ओवरफ़्लो |  |
| `gen.str_order` | ordering comparison of strings | स्ट्रिंग की क्रम तुलना |  |
| `gen.str_type` | str() on this type | इस प्रकार पर str() |  |
| `gen.unary` | unary operator | एकल ऑपरेटर |  |
| `gen.unit_op` | operator on Unit | Unit पर ऑपरेटर |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} अभी नेटिव बैकएंड में समर्थित नहीं है (run कमांड का उपयोग करें) |  |
| `gen.unsupported_word` | unsupported | असमर्थित |  |
| `gen.var_missing` | variable not found | चर नहीं मिला |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | अज्ञात एस्केप अनुक्रम: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | अमान्य दशमलव संख्या |  |
| `lex.bad_hex` | Invalid hexadecimal number | अमान्य हेक्साडेसिमल संख्या |  |
| `lex.bang` | '!' alone is not allowed; use not or != | केवल '!' की अनुमति नहीं है; not या != का उपयोग करें |  |
| `lex.dot` | A single '.' is not part of the language yet | अकेला '.' अभी भाषा का हिस्सा नहीं है |  |
| `lex.extra_paren` | Unexpected closing parenthesis | अनपेक्षित बंद कोष्ठक |  |
| `lex.indent` | Indentation does not match any outer level | इंडेंटेशन किसी बाहरी स्तर से मेल नहीं खाता |  |
| `lex.int_too_big` | Integer literal is too large | पूर्णांक बहुत बड़ा है |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | कोड में फ़ारसी/अरबी अंकों की अनुमति नहीं है; 0-9 का उपयोग करें (स्ट्रिंग के अंदर ठीक हैं) |  |
| `lex.persian_kw` | «{1}» is not a keyword; Qoqnoos code is written in English: use «{2}» | «{1}» कीवर्ड नहीं है; Qoqnoos कोड अंग्रेज़ी में लिखा जाता है: «{2}» का उपयोग करें |  |
| `lex.tab` | Tabs are not allowed; use spaces | टैब की अनुमति नहीं है; स्पेस का उपयोग करें |  |
| `lex.unclosed_paren` | Unclosed parenthesis | खुला कोष्ठक बंद नहीं हुआ |  |
| `lex.unknown_char` | Unknown character: '{1}' | अज्ञात वर्ण: '{1}' |  |
| `lex.unterminated` | Unterminated string | स्ट्रिंग बंद नहीं हुई |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | अंतर्निहित फ़ंक्शन «{1}» लागू नहीं है |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | «{1}» चलाना विफल: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | प्रोग्राम {1} मिलीसेकंड के बाद रोका गया (समय सीमा पूरी) |  |
| `main.built` | Built: {1} ({2} bytes) | बनाया गया: {1} ({2} बाइट) |  |
| `main.no_file` | error: no file path was given | त्रुटि: कोई फ़ाइल पथ नहीं दिया गया |  |
| `main.ok` | OK: no errors found | ठीक: कोई त्रुटि नहीं मिली |  |
| `main.options` | Options: | विकल्प: |  |
| `main.perm_read` | Reading the permissions failed: {1} | अनुमतियाँ पढ़ना विफल: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | निष्पादन अनुमति सेट करना विफल: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | फ़ाइल «{1}» पढ़ी नहीं जा सकती: {2} |  |
| `main.thread` | Could not create a thread | थ्रेड नहीं बनाया जा सका |  |
| `main.u_ast` | show the syntax tree | सिंटैक्स ट्री दिखाएँ |  |
| `main.u_build` | build a native executable (Linux x86-64) | नेटिव निष्पादन योग्य फ़ाइल बनाएँ (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | अंतर्निहित फ़ंक्शन सूचीबद्ध करें |  |
| `main.u_check` | check syntax and types only | केवल सिंटैक्स और प्रकार जाँचें |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | त्रुटियाँ error:LINE: संदेश रूप में दिखाएँ (टूल और IDE के लिए) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | संदेशों की भाषा: 30 भाषा कोड में से एक (डिफ़ॉल्ट: QQ_LANG या fa) |  |
| `main.u_run` | type-check and run with the interpreter | प्रकार जाँचें और इंटरप्रेटर से चलाएँ |  |
| `main.u_tokens` | show the tokens | टोकन दिखाएँ |  |
| `main.u_version` | show the version | संस्करण दिखाएँ |  |
| `main.unknown_cmd` | Unknown command: {1} | अज्ञात कमांड: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | भाषा «{1}» समर्थित नहीं है; भाषाएँ: {2} |  |
| `main.usage` | Usage: | उपयोग: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | «{1}» लिखना विफल: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | त्रुटि [पंक्ति {1}]: अमान्य व्यंजक: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | पैरामीटर नाम के बाद ':' |  |
| `parse.end_of_line` | end of line | पंक्ति का अंत |  |
| `parse.expected` | Expected {1} but found {2} | {1} अपेक्षित था लेकिन {2} मिला |  |
| `parse.fn_name` | a function name | फ़ंक्शन का नाम |  |
| `parse.global_name` | a global variable name | वैश्विक चर का नाम |  |
| `parse.indent` | an indented block | इंडेंट किया गया ब्लॉक |  |
| `parse.loop_var` | a loop variable name | लूप चर का नाम |  |
| `parse.newline_after_colon` | a new line after ':' | ':' के बाद नई पंक्ति |  |
| `parse.param_name` | a parameter name | पैरामीटर का नाम |  |
| `parse.type_name` | a type name | प्रकार का नाम |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | प्रकार «{1}» मौजूद नहीं है (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | चर का नाम |  |
| `plat.closed` | The display connection was closed | डिस्प्ले कनेक्शन बंद हो गया |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | डिस्प्ले {1} से कनेक्ट करना विफल: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | अभी कोई विंडो या कैनवास खुला नहीं है (पहले win_open या canvas_open कॉल करें) |  |
| `plat.no_display` | The DISPLAY variable is not set | DISPLAY चर सेट नहीं है |  |
| `plat.no_window` | The window is not open | विंडो खुली नहीं है |  |
| `plat.refused` | The display refused the connection: {1} | डिस्प्ले ने कनेक्शन अस्वीकार किया: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | डिस्प्ले को भेजना विफल: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | चेतावनी: विंडो नहीं खुल सकी ({1}); ऑफ़-स्क्रीन कैनवास के साथ जारी |  |
| `plat.x11_error` | X11 error code {1} | X11 त्रुटि कोड {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | अधूरा PNG खंड |  |
| `png.bad_color` | Unknown PNG color type | अज्ञात PNG रंग प्रकार |  |
| `png.bad_data` | Invalid PNG data | अमान्य PNG डेटा |  |
| `png.bad_filter` | Invalid PNG filter | अमान्य PNG फ़िल्टर |  |
| `png.not_png` | Not a PNG file | PNG फ़ाइल नहीं है |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | केवल 8-बिट नॉन-इंटरलेस्ड PNG समर्थित है |  |
| `png.short` | Image data is too short | छवि डेटा बहुत छोटा है |  |
| `rt.bad_conv` | invalid conversion | अमान्य रूपांतरण |  |
| `rt.bad_op` | invalid operator (internal error) | अमान्य ऑपरेटर (आंतरिक त्रुटि) |  |
| `rt.bad_types` | incompatible types (internal error) | असंगत प्रकार (आंतरिक त्रुटि) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | अमान्य एकल ऑपरेटर (आंतरिक त्रुटि) |  |
| `rt.div0` | division by zero | शून्य से भाग |  |
| `rt.expect_bool` | internal error: expected Bool | आंतरिक त्रुटि: Bool अपेक्षित |  |
| `rt.expect_int` | internal error: expected Int | आंतरिक त्रुटि: Int अपेक्षित |  |
| `rt.len_str` | len only works on Str | len केवल Str पर काम करता है |  |
| `rt.overflow` | integer overflow | पूर्णांक ओवरफ़्लो |  |
| `rt.prefix` | runtime error [line {1}]: {2} | रनटाइम त्रुटि [पंक्ति {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | शून्य से भाग का शेषफल |  |
| `rt.stack` | Recursion is too deep (stack overflow) | रिकर्शन बहुत गहरा है (स्टैक ओवरफ़्लो) |  |
| `rt.str_to_float` | The string cannot be converted to Float | स्ट्रिंग को Float में नहीं बदला जा सकता |  |
| `rt.str_to_int` | The string cannot be converted to Int | स्ट्रिंग को Int में नहीं बदला जा सकता |  |
| `rt.undefined_fn` | undefined function | अपरिभाषित फ़ंक्शन |  |
| `rt.undefined_var` | undefined variable | अपरिभाषित चर |  |
| `zlib.bad_block` | Invalid block type | अमान्य ब्लॉक प्रकार |  |
| `zlib.bad_distance` | Invalid distance | अमान्य दूरी |  |
| `zlib.bad_huffman` | Invalid Huffman code | अमान्य हफ़मैन कोड |  |
| `zlib.bad_length` | Invalid length | अमान्य लंबाई |  |
| `zlib.distance_far` | Distance points before the start of the data | दूरी डेटा की शुरुआत से पहले इंगित करती है |  |
| `zlib.repeat` | Repeat code without a previous length | पिछली लंबाई के बिना दोहराव कोड |  |
| `zlib.stored_short` | Truncated stored block | अधूरा संग्रहीत ब्लॉक |  |
| `zlib.truncated` | Compressed data is truncated | संपीड़ित डेटा अधूरा है |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | Qoqnoos Compiler | Qoqnoos कंपाइलर |  |
| `cmd.about` | About | परिचय |  |
| `cmd.ast` | Show Syntax Tree | सिंटैक्स ट्री दिखाएँ |  |
| `cmd.build` | Build Native Executable | नेटिव निष्पादन योग्य फ़ाइल बनाएँ |  |
| `cmd.change_language` | Change Display Language | प्रदर्शन भाषा बदलें |  |
| `cmd.clear_terminal` | Clear Terminal | टर्मिनल साफ़ करें |  |
| `cmd.close_editor` | Close Editor | संपादक बंद करें |  |
| `cmd.command_palette` | Command Palette... | कमांड पैलेट... |  |
| `cmd.compile` | Compile | कंपाइल करें |  |
| `cmd.copy` | Copy | कॉपी करें |  |
| `cmd.cut` | Cut | काटें |  |
| `cmd.delete_line` | Delete Line | पंक्ति हटाएँ |  |
| `cmd.exit` | Exit | बाहर निकलें |  |
| `cmd.explorer` | Explorer | एक्सप्लोरर |  |
| `cmd.find` | Find | खोजें |  |
| `cmd.go_to_line` | Go to Line... | पंक्ति पर जाएँ... |  |
| `cmd.install_extension` | Install VS Code Extension | VS Code एक्सटेंशन इंस्टॉल करें |  |
| `cmd.language_guide` | Language Guide | भाषा गाइड |  |
| `cmd.maximize` | Maximize Window | विंडो बड़ी करें |  |
| `cmd.move_line_down` | Move Line Down | पंक्ति नीचे ले जाएँ |  |
| `cmd.move_line_up` | Move Line Up | पंक्ति ऊपर ले जाएँ |  |
| `cmd.new_file` | New File | नई फ़ाइल |  |
| `cmd.new_terminal` | New Terminal | नया टर्मिनल |  |
| `cmd.open_folder` | Open Folder... | फ़ोल्डर खोलें... |  |
| `cmd.paste` | Paste | चिपकाएँ |  |
| `cmd.quick_open` | Go to File... | फ़ाइल पर जाएँ... |  |
| `cmd.redo` | Redo | फिर से करें |  |
| `cmd.replace` | Replace | बदलें |  |
| `cmd.reset_zoom` | Reset Zoom | ज़ूम रीसेट करें |  |
| `cmd.run` | Run Program | प्रोग्राम चलाएँ |  |
| `cmd.run_view` | Run and Build | चलाएँ और बनाएँ |  |
| `cmd.samples` | Sample Code | नमूना कोड |  |
| `cmd.save` | Save | सहेजें |  |
| `cmd.save_all` | Save All | सभी सहेजें |  |
| `cmd.search` | Search | खोज |  |
| `cmd.select_all` | Select All | सभी चुनें |  |
| `cmd.settings` | Open Settings File | सेटिंग्स फ़ाइल खोलें |  |
| `cmd.toggle_comment` | Toggle Line Comment | पंक्ति टिप्पणी टॉगल करें |  |
| `cmd.toggle_minimap` | Toggle Minimap | मिनिमैप टॉगल करें |  |
| `cmd.toggle_panel` | Toggle Panel | पैनल टॉगल करें |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | प्राथमिक साइड बार टॉगल करें |  |
| `cmd.tokens` | Show Tokens | टोकन दिखाएँ |  |
| `cmd.undo` | Undo | पूर्ववत करें |  |
| `cmd.zoom_in` | Zoom In | ज़ूम इन |  |
| `cmd.zoom_out` | Zoom Out | ज़ूम आउट |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | एक्सप्लोरर से फ़ाइल खोलें या नई फ़ाइल के लिए Ctrl+N दबाएँ। |  |
| `explorer.collapse` | Collapse Folders in Explorer | एक्सप्लोरर में फ़ोल्डर संक्षिप्त करें |  |
| `explorer.refresh` | Refresh Explorer | एक्सप्लोरर रीफ़्रेश करें |  |
| `ext.description` | Qoqnoos language support: syntax highlighting, snippets, brackets and file icons. | Qoqnoos भाषा समर्थन: सिंटैक्स हाइलाइटिंग, स्निपेट, कोष्ठक और फ़ाइल आइकन। |  |
| `find.none` | No results | कोई परिणाम नहीं |  |
| `find.of` | {i} of {n} | {n} में से {i} |  |
| `find.placeholder` | Find | खोजें |  |
| `find.replace_placeholder` | Replace | बदलें |  |
| `folder.placeholder` | Type a folder path and press Enter. | फ़ोल्डर पथ लिखें और Enter दबाएँ। |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | 1 और {n} के बीच पंक्ति संख्या लिखें। |  |
| `lang.placeholder` | Select Display Language | प्रदर्शन भाषा चुनें |  |
| `menu.edit` | Edit | संपादन |  |
| `menu.file` | File | फ़ाइल |  |
| `menu.go` | Go | जाएँ |  |
| `menu.help` | Help | सहायता |  |
| `menu.run` | Run | चलाएँ |  |
| `menu.selection` | Selection | चयन |  |
| `menu.terminal` | Terminal | टर्मिनल |  |
| `menu.view` | View | देखें |  |
| `msg.about` | Qoqnoos is a programming language. This IDE is written entirely in Qoqnoos. | Qoqnoos एक प्रोग्रामिंग भाषा है। यह IDE पूरी तरह Qoqnoos में लिखा गया है। |  |
| `msg.build_ok` | Executable created: {f} | निष्पादन योग्य फ़ाइल बनी: {f} |  |
| `msg.building` | Building native executable {f}... | नेटिव निष्पादन योग्य फ़ाइल {f} बन रही है... |  |
| `msg.compile_ok` | Compilation finished successfully. | कंपाइल सफलतापूर्वक पूरा हुआ। |  |
| `msg.compiling` | Compiling {f}... | {f} कंपाइल हो रहा है... |  |
| `msg.created` | Created {f} | बनाया गया: {f} |  |
| `msg.debug` | Debug ({m}): | डीबग ({m}): |  |
| `msg.done` | Done. | पूर्ण। |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | VS Code एक्सटेंशन इंस्टॉल नहीं हो सका। |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | VS Code एक्सटेंशन {p} में इंस्टॉल हुआ। उपयोग के लिए VS Code फिर से लोड करें। |  |
| `msg.folder_missing` | Folder not found: {f} | फ़ोल्डर नहीं मिला: {f} |  |
| `msg.language` | Display language: {l} | प्रदर्शन भाषा: {l} |  |
| `msg.open_qq` | Open a .qq file first. | पहले एक .qq फ़ाइल खोलें। |  |
| `msg.ready` | Qoqnoos IDE is ready. | Qoqnoos IDE तैयार है। |  |
| `msg.run_ok` | Program finished successfully. | प्रोग्राम सफलतापूर्वक समाप्त हुआ। |  |
| `msg.running` | Running {f}: | {f} चल रहा है: |  |
| `msg.save_failed` | Could not save {f} | {f} सहेजा नहीं जा सका |  |
| `msg.saved` | Saved {f} | सहेजा गया: {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | कमांड प्रोजेक्ट फ़ोल्डर में चलती हैं (10 सेकंड सीमा)। |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | प्रोग्राम 10 सेकंड बाद अपने आप रुक जाते हैं। |  |
| `palette.placeholder` | Type the name of a command to run. | चलाने के लिए कमांड का नाम लिखें। |  |
| `panel.close` | Close Panel | पैनल बंद करें |  |
| `panel.messages` | MESSAGES | संदेश |  |
| `panel.output` | OUTPUT | आउटपुट |  |
| `panel.problems` | PROBLEMS | समस्याएँ |  |
| `panel.terminal` | TERMINAL | टर्मिनल |  |
| `problems.none` | No problems have been detected in the workspace. | कार्यक्षेत्र में कोई समस्या नहीं मिली। |  |
| `quickopen.placeholder` | Search files by name | नाम से फ़ाइलें खोजें |  |
| `search.none` | No results found. | कोई परिणाम नहीं मिला। |  |
| `search.placeholder` | Search | खोज |  |
| `search.results` | Results: {n} (files: {f}) | परिणाम: {n} (फ़ाइलें: {f}) |  |
| `status.errors` | Errors in program | प्रोग्राम में त्रुटियाँ |  |
| `status.ln_col` | Ln {l}, Col {c} | पंक्ति {l}, स्तंभ {c} |  |
| `status.ready` | Ready | तैयार |  |
| `status.spaces` | Spaces: 4 | स्पेस: 4 |  |
| `view.explorer` | EXPLORER | एक्सप्लोरर |  |
| `view.nothing_built` | Nothing has been built yet. | अभी तक कुछ नहीं बनाया गया है। |  |
| `view.outputs` | BUILD OUTPUTS | बिल्ड आउटपुट |  |
| `view.run` | RUN AND BUILD | चलाएँ और बनाएँ |  |
| `view.search` | SEARCH | खोज |  |
