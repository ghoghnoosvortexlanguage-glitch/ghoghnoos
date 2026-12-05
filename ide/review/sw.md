# GhOGhNOOS translation review — Kiswahili (sw)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | hitilafu ya ndani: lebo haijafafanuliwa |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | Hoja {1} ya «{2}» lazima iwe {3} lakini ni {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Kitendakazi «{1}»: idadi ya hoja inayotarajiwa: {2}, iliyotolewa: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Haiwezekani kuhifadhi thamani ya {1} katika kigeu cha {2} |  |
| `check.bad_target` | Invalid assignment target | Lengo la ugawaji si sahihi |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Aina za operandi zinatofautiana: {1} na {2} (hakuna ubadilishaji wa kiotomatiki; tumia int() au float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue zinaruhusiwa ndani ya kitanzi tu |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Kitendakazi kilichojengewa ndani «{1}»: idadi ya hoja inayotarajiwa: {2}, iliyotolewa: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | Kigezo cha aina «{1}» hakiwezi kukisiwa kutoka kwa hoja |  |
| `check.comparison` | comparison | ulinganisho |  |
| `check.cond_bool` | The condition must be Bool, not {1} | Sharti lazima liwe Bool, si {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Aina iliyotangazwa {1} hailingani na aina ya thamani {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | Hoja «{1}» imerudiwa |  |
| `check.dup_field` | Field «{1}» is repeated | Sehemu «{1}» imerudiwa |  |
| `check.dup_fn` | Function «{1}» is defined more than once | Kitendakazi «{1}» kimefafanuliwa zaidi ya mara moja |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | Kigeu cha jumla «{1}» kimefafanuliwa zaidi ya mara moja |  |
| `check.dup_param` | Parameter «{1}» is repeated | Kigezo «{1}» kimerudiwa |  |
| `check.dup_type` | Type «{1}» is defined more than once | Aina «{1}» imefafanuliwa zaidi ya mara moja |  |
| `check.dup_variant` | Variant «{1}» is repeated | Kibadala «{1}» kimerudiwa |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | Orodha tupu haina aina; iandike, kwa mfano let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Map tupu haina aina; iandike, kwa mfano {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float huchukua hoja moja ya Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | Mipaka ya safu ya for lazima iwe Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | Kitanzi cha for hakiwezi kupitia aina {1} |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | Kigeu «{1}» hakibadiliki; kitangaze kwa var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | Utekelezaji wa «{1}» kwa {2} unakosa mbinu «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | Mbinu «{1}» katika utekelezaji wa «{2}» hailingani na sahihi ya trait |  |
| `check.index_type` | The index must be Int, not {1} | Faharasa lazima iwe Int, si {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int huchukua hoja moja ya Int/Float/Bool/Str |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | Aina ya kigezo «{1}» haijulikani; iandike, kwa mfano (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len huchukua hoja moja tu ya Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | Sharti la kitanzi lazima liwe Bool, si {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | Ufunguo wa Map lazima uwe Int, Str au Bool, si {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | Ufunguo wa Map lazima uwe {1}, si {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match haijakamilika; vibadala hivi havijashughulikiwa: {1} |  |
| `check.match_type` | match is not possible on type {1} | match haiwezekani kwa aina {1} |  |
| `check.match_wild` | match on {1} needs a _ arm | match juu ya {1} inahitaji tawi la _ |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | Kitendakazi «{1}» lazima kirudishe thamani ya {2} katika kila njia |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | Vipengele vya orodha lazima viwe vya aina moja: {1} na {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» inaweza kutumika tu kwenye kigeu kinachobadilika (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | Struct «{1}» haina sehemu inayoitwa «{2}» |  |
| `check.no_fields` | Type {1} has no fields | Aina {1} haina sehemu |  |
| `check.no_method` | Type {1} has no method named «{2}» | Aina {1} haina mbinu inayoitwa «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | Enum «{1}» haina kibadala kinachoitwa «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | Aina ya None haijulikani; iandike, kwa mfano {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» si kitendakazi na hakiwezi kuitwa |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | Aina {1} haitekelezi trait «{2}» |  |
| `check.not_indexable` | Type {1} cannot be indexed | Aina {1} haiwezi kufikiwa kwa faharasa |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | Opereta {1} haijafafanuliwa kwa aina {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | Kiolezo «{1}» hakilingani na aina {2} |  |
| `check.print_unit` | A Unit value cannot be printed | Thamani ya Unit haiwezi kuchapishwa |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | Kigeu «{1}» tayari kimefafanuliwa katika eneo hili |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | Jina «{1}» limehifadhiwa kwa kitendakazi kilichojengewa ndani |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Aina kamili ya Result haijulikani; iandike, kwa mfano {1} |  |
| `check.return_outside` | return is not allowed outside a function | return hairuhusiwi nje ya kitendakazi |  |
| `check.return_type` | The function must return {1} but returns {2} | Kitendakazi lazima kirudishe {1} lakini kinarudisha {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str huchukua hoja moja tu (isiyo Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? inaruhusiwa tu ndani ya kitendakazi kinachorudisha Option au Result |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | Aina ya hitilafu ya ? ({1}) hailingani na aina ya hitilafu ya kitendakazi ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | ? haiwezi kutumika na aina {1} |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | Aina «{1}»: idadi ya vigezo vya aina inayotarajiwa: {2}, iliyotolewa: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | Opereta haiwezi kutumika na aina {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | Kitendakazi «{1}» hakijafafanuliwa |  |
| `check.undefined_var` | Variable «{1}» is not defined | Kigeu «{1}» hakijafafanuliwa |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Thamani ya Unit haiwezi kuhifadhiwa katika kigeu |  |
| `check.unknown_trait` | Trait «{1}» is not defined | Trait «{1}» haijafafanuliwa |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | Kibadala «{1}»: idadi ya thamani inayotarajiwa: {2}, iliyotolewa: {3} |  |
| `err.prefix` | error [line {1}]: {2} | hitilafu [mstari {1}]: {2} |  |
| `font.invalid` | Invalid font file | Faili la fonti si sahihi |  |
| `font.missing_table` | The font has no {1} table | Fonti haina jedwali la {1} |  |
| `font.no_cmap` | The font has no usable cmap | Fonti haina cmap inayotumika |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Fonti «{1}» haikuweza kusomwa: {2} |  |
| `gen.bool_binary` | Bool binary operator | opereta ya hoja mbili ya Bool |  |
| `gen.break_outside` | break outside a loop | break nje ya kitanzi |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | kitendakazi kilichojengewa ndani «{1}» (kwa sasa katika kifasiri tu) |  |
| `gen.continue_outside` | continue outside a loop | continue nje ya kitanzi |  |
| `gen.float_fn` | the float function | kitendakazi float |  |
| `gen.float_type` | the Float type | aina ya Float |  |
| `gen.fn_missing` | function not found | kitendakazi hakijapatikana |  |
| `gen.globals` | global variables (interpreter only for now) | vigeu vya jumla (kwa sasa katika kifasiri tu) |  |
| `gen.int_binary` | Int binary operator | opereta ya hoja mbili ya Int |  |
| `gen.int_conv` | int() on Float and Str | int() juu ya Float na Str |  |
| `gen.internal` | Internal code generator error: {1} | Hitilafu ya ndani ya kizalishaji msimbo: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len juu ya thamani isiyo Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, orodha na Map (kwa sasa katika kifasiri tu) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, vitendakazi visivyo na jina na \|> (kwa sasa katika kifasiri tu) |  |
| `gen.print_type` | printing this type | kuchapisha aina hii |  |
| `gen.rt_div0` | runtime error: division by zero | hitilafu ya wakati wa kuendesha: kugawanya kwa sifuri |  |
| `gen.rt_oom` | runtime error: out of heap memory | hitilafu ya wakati wa kuendesha: kumbukumbu ya heap imeisha |  |
| `gen.rt_overflow` | runtime error: integer overflow | hitilafu ya wakati wa kuendesha: nambari kamili imefurika |  |
| `gen.str_order` | ordering comparison of strings | ulinganisho wa mpangilio wa mifuatano |  |
| `gen.str_type` | str() on this type | str() juu ya aina hii |  |
| `gen.unary` | unary operator | opereta ya hoja moja |  |
| `gen.unit_op` | operator on Unit | opereta juu ya Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} bado haitumiki na backend asili (tumia amri ya run) |  |
| `gen.unsupported_word` | unsupported | haitumiki |  |
| `gen.var_missing` | variable not found | kigeu hakijapatikana |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Mfuatano wa escape usiojulikana: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Nambari ya desimali si sahihi |  |
| `lex.bad_hex` | Invalid hexadecimal number | Nambari ya heksadesimali si sahihi |  |
| `lex.bang` | '!' alone is not allowed; use not or != | '!' peke yake hairuhusiwi; tumia not au != |  |
| `lex.dot` | A single '.' is not part of the language yet | '.' peke yake bado si sehemu ya lugha |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Mabano ya kufunga yasiyotarajiwa |  |
| `lex.indent` | Indentation does not match any outer level | Ujongezaji haulingani na kiwango chochote cha nje |  |
| `lex.int_too_big` | Integer literal is too large | Nambari kamili ni kubwa mno |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Tarakimu za Kiajemi/Kiarabu haziruhusiwi katika msimbo; tumia 0-9 (zinaruhusiwa ndani ya mifuatano) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» si neno msingi; msimbo wa GhOGhNOOS huandikwa kwa Kiingereza: tumia «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Vibonye vya Tab haviruhusiwi; tumia nafasi |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Mabano hayajafungwa |  |
| `lex.unknown_char` | Unknown character: '{1}' | Herufi isiyojulikana: '{1}' |  |
| `lex.unterminated` | Unterminated string | Mfuatano haujafungwa |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | Kitendakazi kilichojengewa ndani «{1}» hakijatekelezwa |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Kuendesha «{1}» kumeshindwa: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Programu imesimamishwa baada ya ms {1} (kikomo cha muda kimefikiwa) |  |
| `main.built` | Built: {1} ({2} bytes) | Imejengwa: {1} (baiti {2}) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | Moduli «{1}» haikupatikana (faili {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | Moduli «{1}» inaweza kuwa na matamko tu (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | hitilafu: njia ya faili haijatolewa |  |
| `main.ok` | OK: no errors found | SAWA: hakuna hitilafu zilizopatikana |  |
| `main.options` | Options: | Chaguo: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Kusoma ruhusa kumeshindwa: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Kuweka ruhusa ya kuendesha kumeshindwa: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Faili «{1}» haliwezi kusomwa: {2} |  |
| `main.thread` | Could not create a thread | Haikuweza kuunda thread |  |
| `main.u_ast` | show the syntax tree | onyesha mti wa sintaksia |  |
| `main.u_build` | build a native executable (Linux x86-64) | jenga faili tekelezi asili (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | orodhesha vitendakazi vilivyojengewa ndani |  |
| `main.u_check` | check syntax and types only | kagua sintaksia na aina tu |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | chapisha hitilafu kama error:LINE: ujumbe (kwa zana na IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | lugha ya ujumbe: mojawapo ya misimbo 30 ya lugha (chaguo-msingi: QQ_LANG au fa) |  |
| `main.u_run` | type-check and run with the interpreter | kagua aina na uendeshe kwa kifasiri |  |
| `main.u_tokens` | show the tokens | onyesha tokeni |  |
| `main.u_version` | show the version | onyesha toleo |  |
| `main.unknown_cmd` | Unknown command: {1} | Amri isiyojulikana: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | Lugha «{1}» haitumiki; lugha: {2} |  |
| `main.usage` | Usage: | Matumizi: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | Kuandika «{1}» kumeshindwa: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | hitilafu [mstari {1}]: usemi si sahihi: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' baada ya jina la kigezo |  |
| `parse.end_of_line` | end of line | mwisho wa mstari |  |
| `parse.enum_name` | an enum name | jina la enum |  |
| `parse.expected` | Expected {1} but found {2} | Ilitarajiwa {1} lakini imepatikana {2} |  |
| `parse.field_name` | a field name | jina la sehemu |  |
| `parse.fn_name` | a function name | jina la kitendakazi |  |
| `parse.global_name` | a global variable name | jina la kigeu cha jumla |  |
| `parse.indent` | an indented block | kizuizi kilichoongezwa ujongezaji |  |
| `parse.loop_var` | a loop variable name | jina la kigeu cha kitanzi |  |
| `parse.member_name` | a method or field name | jina la mbinu au sehemu |  |
| `parse.module_name` | a module name | jina la moduli |  |
| `parse.newline_after_colon` | a new line after ':' | mstari mpya baada ya ':' |  |
| `parse.param_name` | a parameter name | jina la kigezo |  |
| `parse.pattern` | a pattern | kiolezo |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | Upande wa kulia wa \|> lazima uwe mwito wa kitendakazi |  |
| `parse.struct_name` | a struct name | jina la struct |  |
| `parse.trait_name` | a trait name | jina la trait |  |
| `parse.type_name` | a type name | jina la aina |  |
| `parse.type_param_name` | a type parameter name | jina la kigezo cha aina |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Aina «{1}» haipo (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | jina la kigeu |  |
| `parse.variant_name` | a variant name | jina la kibadala |  |
| `plat.closed` | The display connection was closed | Muunganisho wa skrini umefungwa |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Kuunganisha kwenye skrini {1} kumeshindwa: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Bado hakuna dirisha wala turubai iliyofunguliwa (ita win_open au canvas_open kwanza) |  |
| `plat.no_display` | The DISPLAY variable is not set | Kigeu DISPLAY hakijawekwa |  |
| `plat.no_window` | The window is not open | Dirisha halijafunguliwa |  |
| `plat.refused` | The display refused the connection: {1} | Skrini imekataa muunganisho: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Kutuma kwenye skrini kumeshindwa: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | onyo: dirisha halikuweza kufunguliwa ({1}); inaendelea na turubai iliyo nje ya skrini |  |
| `plat.x11_error` | X11 error code {1} | Msimbo wa hitilafu ya X11 {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Kipande cha PNG kimekatika |  |
| `png.bad_color` | Unknown PNG color type | Aina ya rangi ya PNG haijulikani |  |
| `png.bad_data` | Invalid PNG data | Data ya PNG si sahihi |  |
| `png.bad_filter` | Invalid PNG filter | Kichujio cha PNG si sahihi |  |
| `png.not_png` | Not a PNG file | Si faili la PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | PNG ya biti 8 isiyo na interlace pekee ndiyo inatumika |  |
| `png.short` | Image data is too short | Data ya picha ni fupi mno |  |
| `rt.bad_conv` | invalid conversion | ubadilishaji si sahihi |  |
| `rt.bad_op` | invalid operator (internal error) | opereta si sahihi (hitilafu ya ndani) |  |
| `rt.bad_types` | incompatible types (internal error) | aina zisizooana (hitilafu ya ndani) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | opereta ya hoja moja si sahihi (hitilafu ya ndani) |  |
| `rt.div0` | division by zero | kugawanya kwa sifuri |  |
| `rt.expect_bool` | internal error: expected Bool | hitilafu ya ndani: ilitarajiwa Bool |  |
| `rt.expect_int` | internal error: expected Int | hitilafu ya ndani: ilitarajiwa Int |  |
| `rt.index` | Index {1} is out of range (length {2}) | Faharasa {1} iko nje ya masafa (urefu {2}) |  |
| `rt.len_str` | len only works on Str | len hufanya kazi na Str tu |  |
| `rt.no_key` | Key {1} is not in the Map | Ufunguo {1} haupo kwenye Map |  |
| `rt.overflow` | integer overflow | nambari kamili imefurika |  |
| `rt.pop_empty` | pop is not possible on an empty list | pop haiwezekani kwenye orodha tupu |  |
| `rt.prefix` | runtime error [line {1}]: {2} | hitilafu ya wakati wa kuendesha [mstari {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | salio la kugawanya kwa sifuri |  |
| `rt.stack` | Recursion is too deep (stack overflow) | Urejeshi ni wa kina mno (rafu imefurika) |  |
| `rt.str_to_float` | The string cannot be converted to Float | Mfuatano hauwezi kubadilishwa kuwa Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | Mfuatano hauwezi kubadilishwa kuwa Int |  |
| `rt.undefined_fn` | undefined function | kitendakazi hakijafafanuliwa |  |
| `rt.undefined_var` | undefined variable | kigeu hakijafafanuliwa |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap kwa Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | unwrap haiwezekani kwa None |  |
| `zlib.bad_block` | Invalid block type | Aina ya kizuizi si sahihi |  |
| `zlib.bad_distance` | Invalid distance | Umbali si sahihi |  |
| `zlib.bad_huffman` | Invalid Huffman code | Msimbo wa Huffman si sahihi |  |
| `zlib.bad_length` | Invalid length | Urefu si sahihi |  |
| `zlib.distance_far` | Distance points before the start of the data | Umbali unaelekeza kabla ya mwanzo wa data |  |
| `zlib.repeat` | Repeat code without a previous length | Msimbo wa kurudia bila urefu uliotangulia |  |
| `zlib.stored_short` | Truncated stored block | Kizuizi kilichohifadhiwa kimekatika |  |
| `zlib.truncated` | Compressed data is truncated | Data iliyobanwa imekatika |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | Kikusanyaji cha GhOGhNOOS |  |
| `cmd.about` | About | Kuhusu |  |
| `cmd.ast` | Show Syntax Tree | Onyesha Mti wa Sintaksia |  |
| `cmd.build` | Build Native Executable | Jenga Faili Tekelezi Asili |  |
| `cmd.change_language` | Change Display Language | Badilisha Lugha ya Kuonyesha |  |
| `cmd.clear_terminal` | Clear Terminal | Futa Kituo |  |
| `cmd.close_editor` | Close Editor | Funga Kihariri |  |
| `cmd.command_palette` | Command Palette... | Orodha ya Amri... |  |
| `cmd.compile` | Compile | Kusanya |  |
| `cmd.copy` | Copy | Nakili |  |
| `cmd.cut` | Cut | Kata |  |
| `cmd.delete_line` | Delete Line | Futa Mstari |  |
| `cmd.exit` | Exit | Toka |  |
| `cmd.explorer` | Explorer | Kichunguzi |  |
| `cmd.find` | Find | Tafuta |  |
| `cmd.go_to_line` | Go to Line... | Nenda kwa Mstari... |  |
| `cmd.install_extension` | Install VS Code Extension | Sakinisha Kiendelezi cha VS Code |  |
| `cmd.language_guide` | Language Guide | Mwongozo wa Lugha |  |
| `cmd.maximize` | Maximize Window | Panua Dirisha |  |
| `cmd.move_line_down` | Move Line Down | Hamisha Mstari Chini |  |
| `cmd.move_line_up` | Move Line Up | Hamisha Mstari Juu |  |
| `cmd.new_file` | New File | Faili Mpya |  |
| `cmd.new_terminal` | New Terminal | Kituo Kipya |  |
| `cmd.open_folder` | Open Folder... | Fungua Folda... |  |
| `cmd.paste` | Paste | Bandika |  |
| `cmd.quick_open` | Go to File... | Nenda kwa Faili... |  |
| `cmd.redo` | Redo | Rudia |  |
| `cmd.replace` | Replace | Badilisha |  |
| `cmd.reset_zoom` | Reset Zoom | Weka Upya Ukubwa |  |
| `cmd.run` | Run Program | Endesha Programu |  |
| `cmd.run_view` | Run and Build | Endesha na Jenga |  |
| `cmd.samples` | Sample Code | Mifano ya Msimbo |  |
| `cmd.save` | Save | Hifadhi |  |
| `cmd.save_all` | Save All | Hifadhi Zote |  |
| `cmd.search` | Search | Tafuta |  |
| `cmd.select_all` | Select All | Chagua Zote |  |
| `cmd.settings` | Open Settings File | Fungua Faili la Mipangilio |  |
| `cmd.toggle_comment` | Toggle Line Comment | Washa/Zima Maoni ya Mstari |  |
| `cmd.toggle_minimap` | Toggle Minimap | Onyesha/Ficha Ramani Ndogo |  |
| `cmd.toggle_panel` | Toggle Panel | Onyesha/Ficha Paneli |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Onyesha/Ficha Upau wa Pembeni |  |
| `cmd.tokens` | Show Tokens | Onyesha Tokeni |  |
| `cmd.undo` | Undo | Tendua |  |
| `cmd.zoom_in` | Zoom In | Kuza |  |
| `cmd.zoom_out` | Zoom Out | Punguza |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Fungua faili kutoka Kichunguzi au bonyeza Ctrl+N kuunda mpya. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Kunja Folda katika Kichunguzi |  |
| `explorer.refresh` | Refresh Explorer | Onyesha Upya Kichunguzi |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | Msaada wa lugha ya GhOGhNOOS: uangaziaji wa sintaksia, vijisehemu vya msimbo, mabano na aikoni za faili. |  |
| `find.none` | No results | Hakuna matokeo |  |
| `find.of` | {i} of {n} | {i} kati ya {n} |  |
| `find.placeholder` | Find | Tafuta |  |
| `find.replace_placeholder` | Replace | Badilisha |  |
| `folder.placeholder` | Type a folder path and press Enter. | Andika njia ya folda kisha bonyeza Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Andika nambari ya mstari kati ya 1 na {n}. |  |
| `lang.placeholder` | Select Display Language | Chagua Lugha ya Kuonyesha |  |
| `menu.edit` | Edit | Hariri |  |
| `menu.file` | File | Faili |  |
| `menu.go` | Go | Nenda |  |
| `menu.help` | Help | Msaada |  |
| `menu.run` | Run | Endesha |  |
| `menu.selection` | Selection | Uteuzi |  |
| `menu.terminal` | Terminal | Kituo |  |
| `menu.view` | View | Mwonekano |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS ni lugha ya programu. IDE hii imeandikwa kikamilifu kwa GhOGhNOOS. |  |
| `msg.build_ok` | Executable created: {f} | Faili tekelezi imeundwa: {f} |  |
| `msg.building` | Building native executable {f}... | Inajenga faili tekelezi asili {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | Ukusanyaji umekamilika kwa mafanikio. |  |
| `msg.compiling` | Compiling {f}... | Inakusanya {f}... |  |
| `msg.created` | Created {f} | Imeundwa {f} |  |
| `msg.debug` | Debug ({m}): | Tatua ({m}): |  |
| `msg.done` | Done. | Imekamilika. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | Kusakinisha kiendelezi cha VS Code kumeshindwa. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | Kiendelezi cha VS Code kimesakinishwa katika {p}. Pakia upya VS Code ili kukitumia. |  |
| `msg.folder_missing` | Folder not found: {f} | Folda haikupatikana: {f} |  |
| `msg.language` | Display language: {l} | Lugha ya kuonyesha: {l} |  |
| `msg.open_qq` | Open a .gh file first. | Fungua faili la .gh kwanza. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | IDE ya GhOGhNOOS iko tayari. |  |
| `msg.run_ok` | Program finished successfully. | Programu imemaliza kwa mafanikio. |  |
| `msg.running` | Running {f}: | Inaendesha {f}: |  |
| `msg.save_failed` | Could not save {f} | Imeshindwa kuhifadhi {f} |  |
| `msg.saved` | Saved {f} | Imehifadhiwa {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Amri huendeshwa katika folda ya mradi (kikomo cha sekunde 10). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Programu husimama zenyewe baada ya sekunde 10. |  |
| `palette.placeholder` | Type the name of a command to run. | Andika jina la amri ya kuendesha. |  |
| `panel.close` | Close Panel | Funga Paneli |  |
| `panel.messages` | MESSAGES | UJUMBE |  |
| `panel.output` | OUTPUT | MATOKEO |  |
| `panel.problems` | PROBLEMS | MATATIZO |  |
| `panel.terminal` | TERMINAL | KITUO |  |
| `problems.none` | No problems have been detected in the workspace. | Hakuna matatizo yaliyogunduliwa katika eneo la kazi. |  |
| `quickopen.placeholder` | Search files by name | Tafuta faili kwa jina |  |
| `search.none` | No results found. | Hakuna matokeo yaliyopatikana. |  |
| `search.placeholder` | Search | Tafuta |  |
| `search.results` | Results: {n} (files: {f}) | Matokeo: {n} (faili: {f}) |  |
| `status.errors` | Errors in program | Hitilafu katika programu |  |
| `status.ln_col` | Ln {l}, Col {c} | Mstari {l}, Safu {c} |  |
| `status.ready` | Ready | Tayari |  |
| `status.spaces` | Spaces: 4 | Nafasi: 4 |  |
| `view.explorer` | EXPLORER | KICHUNGUZI |  |
| `view.nothing_built` | Nothing has been built yet. | Hakuna kilichojengwa bado. |  |
| `view.outputs` | BUILD OUTPUTS | MATOKEO YA UJENZI |  |
| `view.run` | RUN AND BUILD | ENDESHA NA JENGA |  |
| `view.search` | SEARCH | TAFUTA |  |
