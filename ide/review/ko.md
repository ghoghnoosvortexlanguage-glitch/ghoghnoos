# GhOGhNOOS translation review — 한국어 (ko)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | 내부 오류: 정의되지 않은 레이블 |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | «{2}»의 인수 {1}은(는) {3}이어야 하지만 {4}입니다 |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | 함수 «{1}»: 필요한 인수 수: {2}, 지정된 수: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | {1} 값을 {2} 변수에 저장할 수 없습니다 |  |
| `check.bad_target` | Invalid assignment target | 잘못된 할당 대상입니다 |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | 피연산자 형식이 다릅니다: {1}과(와) {2} (자동 변환이 없습니다. int() 또는 float()를 사용하세요) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue는 루프 안에서만 사용할 수 있습니다 |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | 기본 제공 함수 «{1}»: 필요한 인수 수: {2}, 지정된 수: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | 인수에서 형식 매개 변수 «{1}»을(를) 유추할 수 없습니다 |  |
| `check.comparison` | comparison | 비교 |  |
| `check.cond_bool` | The condition must be Bool, not {1} | 조건은 {1}이(가) 아니라 Bool이어야 합니다 |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | 선언된 형식 {1}이(가) 값 형식 {2}과(와) 일치하지 않습니다 |  |
| `check.dup_arg` | Argument «{1}» is repeated | 인수 «{1}»이(가) 중복됩니다 |  |
| `check.dup_field` | Field «{1}» is repeated | 필드 «{1}»이(가) 중복됩니다 |  |
| `check.dup_fn` | Function «{1}» is defined more than once | 함수 «{1}»이(가) 두 번 이상 정의되었습니다 |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | 전역 변수 «{1}»이(가) 두 번 이상 정의되었습니다 |  |
| `check.dup_param` | Parameter «{1}» is repeated | 매개 변수 «{1}»이(가) 중복됩니다 |  |
| `check.dup_type` | Type «{1}» is defined more than once | 형식 «{1}»이(가) 두 번 이상 정의되었습니다 |  |
| `check.dup_variant` | Variant «{1}» is repeated | 변형 «{1}»이(가) 중복됩니다 |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | 빈 목록에는 형식이 없습니다. 형식을 쓰세요(예: let xs: [Int] = []) |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | 빈 Map에는 형식이 없습니다. 형식을 쓰세요(예: {1}) |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float는 Int/Float/Str 인수 하나를 받습니다 |  |
| `check.for_range` | The bounds of a for range must be Int | for 범위의 경계는 Int여야 합니다 |  |
| `check.for_type` | A for loop cannot iterate over type {1} | for 루프로 형식 {1}을(를) 반복할 수 없습니다 |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | 변수 «{1}»은(는) 변경할 수 없습니다. var로 선언하세요 |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | {2}에 대한 «{1}» 구현에 메서드 «{3}»이(가) 없습니다 |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | «{2}» 구현의 메서드 «{1}»이(가) trait 시그니처와 맞지 않습니다 |  |
| `check.index_type` | The index must be Int, not {1} | 인덱스는 {1}이(가) 아니라 Int여야 합니다 |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int는 Int/Float/Bool/Str 인수 하나를 받습니다 |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | 매개 변수 «{1}»의 형식을 알 수 없습니다. 형식을 쓰세요(예: (x: Int) => x) |  |
| `check.len_arg` | len takes exactly one Str argument | len은 Str 인수 하나만 받습니다 |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | 루프 조건은 {1}이(가) 아니라 Bool이어야 합니다 |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | Map 키는 {1}이(가) 아니라 Int, Str, Bool 중 하나여야 합니다 |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | Map 키는 {2}이(가) 아니라 {1}이어야 합니다 |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | match가 완전하지 않습니다. 다음 변형이 처리되지 않았습니다: {1} |  |
| `check.match_type` | match is not possible on type {1} | 형식 {1}에는 match를 사용할 수 없습니다 |  |
| `check.match_wild` | match on {1} needs a _ arm | {1}에 대한 match에는 _ 분기가 필요합니다 |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | 함수 «{1}»은(는) 모든 경로에서 {2} 값을 반환해야 합니다 |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | 목록 요소의 형식이 같아야 합니다: {1}, {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}»은(는) 변경 가능한 변수(var)에서만 사용할 수 있습니다 |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | struct «{1}»에 «{2}»라는 필드가 없습니다 |  |
| `check.no_fields` | Type {1} has no fields | 형식 {1}에는 필드가 없습니다 |  |
| `check.no_method` | Type {1} has no method named «{2}» | 형식 {1}에 «{2}»라는 메서드가 없습니다 |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | enum «{1}»에 «{2}»라는 변형이 없습니다 |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | None의 형식을 알 수 없습니다. 형식을 쓰세요(예: {1}) |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}»은(는) 함수가 아니므로 호출할 수 없습니다 |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | 형식 {1}은(는) trait «{2}»을(를) 구현하지 않습니다 |  |
| `check.not_indexable` | Type {1} cannot be indexed | 형식 {1}은(는) 인덱싱할 수 없습니다 |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | 연산자 {1}은(는) 형식 {2}에 대해 정의되지 않았습니다 |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | 패턴 «{1}»이(가) 형식 {2}과(와) 맞지 않습니다 |  |
| `check.print_unit` | A Unit value cannot be printed | Unit 값은 출력할 수 없습니다 |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | 변수 «{1}»은(는) 이 범위에 이미 정의되어 있습니다 |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | 이름 «{1}»은(는) 기본 제공 함수용으로 예약되어 있습니다 |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Result의 전체 형식을 알 수 없습니다. 형식을 쓰세요(예: {1}) |  |
| `check.return_outside` | return is not allowed outside a function | 함수 밖에서는 return을 사용할 수 없습니다 |  |
| `check.return_type` | The function must return {1} but returns {2} | 함수는 {1}을(를) 반환해야 하지만 {2}을(를) 반환합니다 |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str은 Unit이 아닌 인수 하나만 받습니다 |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ?는 Option 또는 Result를 반환하는 함수 안에서만 사용할 수 있습니다 |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | ?의 오류 형식({1})이 함수의 오류 형식({2})과 맞지 않습니다 |  |
| `check.try_type` | ? cannot be used on type {1} | 형식 {1}에는 ?를 사용할 수 없습니다 |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | 형식 «{1}»: 필요한 형식 매개 변수 수: {2}, 지정된 수: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | 연산자를 형식 {1}에 사용할 수 없습니다 |  |
| `check.undefined_fn` | Function «{1}» is not defined | 함수 «{1}»이(가) 정의되지 않았습니다 |  |
| `check.undefined_var` | Variable «{1}» is not defined | 변수 «{1}»이(가) 정의되지 않았습니다 |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Unit 값은 변수에 저장할 수 없습니다 |  |
| `check.unknown_trait` | Trait «{1}» is not defined | trait «{1}»이(가) 정의되지 않았습니다 |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | 변형 «{1}»: 필요한 값 수: {2}, 지정된 수: {3} |  |
| `err.prefix` | error [line {1}]: {2} | 오류 [{1}줄]: {2} |  |
| `font.invalid` | Invalid font file | 잘못된 글꼴 파일 |  |
| `font.missing_table` | The font has no {1} table | 글꼴에 {1} 테이블이 없습니다 |  |
| `font.no_cmap` | The font has no usable cmap | 글꼴에 사용할 수 있는 cmap이 없습니다 |  |
| `font.read_failed` | Could not read font «{1}»: {2} | 글꼴 «{1}»을(를) 읽을 수 없습니다: {2} |  |
| `gen.bool_binary` | Bool binary operator | Bool 이항 연산자 |  |
| `gen.break_outside` | break outside a loop | 루프 밖의 break |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | 기본 제공 함수 «{1}»(현재 인터프리터 전용) |  |
| `gen.continue_outside` | continue outside a loop | 루프 밖의 continue |  |
| `gen.float_fn` | the float function | float 함수 |  |
| `gen.float_type` | the Float type | Float 형식 |  |
| `gen.fn_missing` | function not found | 함수를 찾을 수 없음 |  |
| `gen.globals` | global variables (interpreter only for now) | 전역 변수(현재 인터프리터 전용) |  |
| `gen.int_binary` | Int binary operator | Int 이항 연산자 |  |
| `gen.int_conv` | int() on Float and Str | Float와 Str에 대한 int() |  |
| `gen.internal` | Internal code generator error: {1} | 코드 생성기 내부 오류: {1} |  |
| `gen.len_non_str` | len on a non-Str value | Str이 아닌 값에 대한 len |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, 목록 및 Map(현재 인터프리터 전용) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, 익명 함수 및 \|>(현재 인터프리터 전용) |  |
| `gen.print_type` | printing this type | 이 형식 출력 |  |
| `gen.rt_div0` | runtime error: division by zero | 런타임 오류: 0으로 나누기 |  |
| `gen.rt_oom` | runtime error: out of heap memory | 런타임 오류: heap 메모리가 부족합니다 |  |
| `gen.rt_overflow` | runtime error: integer overflow | 런타임 오류: 정수 오버플로 |  |
| `gen.str_order` | ordering comparison of strings | 문자열 순서 비교 |  |
| `gen.str_type` | str() on this type | 이 형식에 대한 str() |  |
| `gen.unary` | unary operator | 단항 연산자 |  |
| `gen.unit_op` | operator on Unit | Unit에 대한 연산 |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2}은(는) 아직 네이티브 백엔드에서 지원되지 않습니다(run 명령을 사용하세요) |  |
| `gen.unsupported_word` | unsupported | 지원되지 않음 |  |
| `gen.var_missing` | variable not found | 변수를 찾을 수 없음 |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | 알 수 없는 이스케이프 시퀀스: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | 잘못된 부동 소수점 수입니다 |  |
| `lex.bad_hex` | Invalid hexadecimal number | 잘못된 16진수입니다 |  |
| `lex.bang` | '!' alone is not allowed; use not or != | '!'만 단독으로 사용할 수 없습니다. not 또는 !=를 사용하세요 |  |
| `lex.dot` | A single '.' is not part of the language yet | 단독 '.'은 아직 언어에 포함되지 않습니다 |  |
| `lex.extra_paren` | Unexpected closing parenthesis | 예기치 않은 닫는 괄호 |  |
| `lex.indent` | Indentation does not match any outer level | 들여쓰기가 바깥 수준과 일치하지 않습니다 |  |
| `lex.int_too_big` | Integer literal is too large | 정수 리터럴이 너무 큽니다 |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | 코드에서는 페르시아어/아랍어 숫자를 사용할 수 없습니다. 0-9를 사용하세요(문자열 안에서는 가능) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}»은(는) 키워드가 아닙니다. GhOGhNOOS 코드는 영어로 작성합니다: «{2}»을(를) 사용하세요 |  |
| `lex.tab` | Tabs are not allowed; use spaces | 탭은 사용할 수 없습니다. 공백을 사용하세요 |  |
| `lex.unclosed_paren` | Unclosed parenthesis | 괄호가 닫히지 않았습니다 |  |
| `lex.unknown_char` | Unknown character: '{1}' | 알 수 없는 문자: '{1}' |  |
| `lex.unterminated` | Unterminated string | 문자열이 닫히지 않았습니다 |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | 기본 제공 함수 «{1}»이(가) 구현되지 않았습니다 |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | «{1}» 실행 실패: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | 프로그램이 {1}ms 후에 중지되었습니다(시간 제한 도달) |  |
| `main.built` | Built: {1} ({2} bytes) | 빌드됨: {1} ({2}바이트) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | 모듈 «{1}»을(를) 찾을 수 없습니다(파일 {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | 모듈 «{1}»에는 선언(fn, struct, enum, global, import)만 있을 수 있습니다 |  |
| `main.no_file` | error: no file path was given | 오류: 파일 경로가 지정되지 않았습니다 |  |
| `main.ok` | OK: no errors found | 확인: 오류가 없습니다 |  |
| `main.options` | Options: | 옵션: |  |
| `main.perm_read` | Reading the permissions failed: {1} | 권한 읽기 실패: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | 실행 권한 설정 실패: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | 파일 «{1}»을(를) 읽을 수 없습니다: {2} |  |
| `main.thread` | Could not create a thread | 스레드를 만들 수 없습니다 |  |
| `main.u_ast` | show the syntax tree | 구문 트리 표시 |  |
| `main.u_build` | build a native executable (Linux x86-64) | 네이티브 실행 파일 빌드 (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | 기본 제공 함수 목록 |  |
| `main.u_check` | check syntax and types only | 구문과 형식만 검사 |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | 오류를 error:LINE: 메시지 형식으로 출력(도구와 IDE용) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | 메시지 언어: 30개 언어 코드 중 하나(기본값: QQ_LANG 또는 fa) |  |
| `main.u_run` | type-check and run with the interpreter | 형식 검사 후 인터프리터로 실행 |  |
| `main.u_tokens` | show the tokens | 토큰 표시 |  |
| `main.u_version` | show the version | 버전 표시 |  |
| `main.unknown_cmd` | Unknown command: {1} | 알 수 없는 명령: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | 언어 «{1}»은(는) 지원되지 않습니다. 언어: {2} |  |
| `main.usage` | Usage: | 사용법: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | «{1}» 쓰기 실패: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | 오류 [{1}줄]: 잘못된 식: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | 매개 변수 이름 뒤의 ':' |  |
| `parse.end_of_line` | end of line | 줄 끝 |  |
| `parse.enum_name` | an enum name | enum 이름 |  |
| `parse.expected` | Expected {1} but found {2} | {1}이(가) 필요하지만 {2}이(가) 있습니다 |  |
| `parse.field_name` | a field name | 필드 이름 |  |
| `parse.fn_name` | a function name | 함수 이름 |  |
| `parse.global_name` | a global variable name | 전역 변수 이름 |  |
| `parse.indent` | an indented block | 들여쓴 블록 |  |
| `parse.loop_var` | a loop variable name | 루프 변수 이름 |  |
| `parse.member_name` | a method or field name | 메서드 또는 필드 이름 |  |
| `parse.module_name` | a module name | 모듈 이름 |  |
| `parse.newline_after_colon` | a new line after ':' | ':' 뒤의 새 줄 |  |
| `parse.param_name` | a parameter name | 매개 변수 이름 |  |
| `parse.pattern` | a pattern | 패턴 |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | \|>의 오른쪽은 함수 호출이어야 합니다 |  |
| `parse.struct_name` | a struct name | struct 이름 |  |
| `parse.trait_name` | a trait name | trait 이름 |  |
| `parse.type_name` | a type name | 형식 이름 |  |
| `parse.type_param_name` | a type parameter name | 형식 매개 변수 이름 |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | 형식 «{1}»이(가) 없습니다 (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | 변수 이름 |  |
| `parse.variant_name` | a variant name | 변형 이름 |  |
| `plat.closed` | The display connection was closed | 디스플레이 연결이 닫혔습니다 |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | 디스플레이 {1} 연결 실패: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | 아직 창이나 캔버스가 열리지 않았습니다(먼저 win_open 또는 canvas_open을 호출하세요) |  |
| `plat.no_display` | The DISPLAY variable is not set | DISPLAY 변수가 설정되지 않았습니다 |  |
| `plat.no_window` | The window is not open | 창이 열려 있지 않습니다 |  |
| `plat.refused` | The display refused the connection: {1} | 디스플레이가 연결을 거부했습니다: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | 디스플레이로 보내기 실패: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | 경고: 창을 열 수 없습니다({1}). 오프스크린 캔버스로 계속합니다 |  |
| `plat.x11_error` | X11 error code {1} | X11 오류 코드 {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | 잘린 PNG 청크 |  |
| `png.bad_color` | Unknown PNG color type | 알 수 없는 PNG 색 형식 |  |
| `png.bad_data` | Invalid PNG data | 잘못된 PNG 데이터 |  |
| `png.bad_filter` | Invalid PNG filter | 잘못된 PNG 필터 |  |
| `png.not_png` | Not a PNG file | PNG 파일이 아닙니다 |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | 8비트 비인터레이스 PNG만 지원됩니다 |  |
| `png.short` | Image data is too short | 이미지 데이터가 너무 짧습니다 |  |
| `rt.bad_conv` | invalid conversion | 잘못된 변환 |  |
| `rt.bad_op` | invalid operator (internal error) | 잘못된 연산자(내부 오류) |  |
| `rt.bad_types` | incompatible types (internal error) | 호환되지 않는 형식(내부 오류) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | 잘못된 단항 연산자(내부 오류) |  |
| `rt.div0` | division by zero | 0으로 나누기 |  |
| `rt.expect_bool` | internal error: expected Bool | 내부 오류: Bool이 필요합니다 |  |
| `rt.expect_int` | internal error: expected Int | 내부 오류: Int가 필요합니다 |  |
| `rt.index` | Index {1} is out of range (length {2}) | 인덱스 {1}이(가) 범위를 벗어났습니다(길이 {2}) |  |
| `rt.len_str` | len only works on Str | len은 Str에만 사용할 수 있습니다 |  |
| `rt.no_key` | Key {1} is not in the Map | 키 {1}이(가) Map에 없습니다 |  |
| `rt.overflow` | integer overflow | 정수 오버플로 |  |
| `rt.pop_empty` | pop is not possible on an empty list | 빈 목록에는 pop을 사용할 수 없습니다 |  |
| `rt.prefix` | runtime error [line {1}]: {2} | 런타임 오류 [{1}줄]: {2} |  |
| `rt.rem0` | remainder of division by zero | 0으로 나눈 나머지 |  |
| `rt.stack` | Recursion is too deep (stack overflow) | 재귀가 너무 깊습니다(스택 오버플로) |  |
| `rt.str_to_float` | The string cannot be converted to Float | 문자열을 Float로 변환할 수 없습니다 |  |
| `rt.str_to_int` | The string cannot be converted to Int | 문자열을 Int로 변환할 수 없습니다 |  |
| `rt.undefined_fn` | undefined function | 정의되지 않은 함수 |  |
| `rt.undefined_var` | undefined variable | 정의되지 않은 변수 |  |
| `rt.unwrap_err` | unwrap on Err: {1} | Err에 대한 unwrap: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | None에는 unwrap을 사용할 수 없습니다 |  |
| `zlib.bad_block` | Invalid block type | 잘못된 블록 형식 |  |
| `zlib.bad_distance` | Invalid distance | 잘못된 거리 |  |
| `zlib.bad_huffman` | Invalid Huffman code | 잘못된 허프만 코드 |  |
| `zlib.bad_length` | Invalid length | 잘못된 길이 |  |
| `zlib.distance_far` | Distance points before the start of the data | 거리가 데이터 시작 이전을 가리킵니다 |  |
| `zlib.repeat` | Repeat code without a previous length | 이전 길이가 없는 반복 코드 |  |
| `zlib.stored_short` | Truncated stored block | 잘린 저장 블록 |  |
| `zlib.truncated` | Compressed data is truncated | 압축 데이터가 잘렸습니다 |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | GhOGhNOOS 컴파일러 |  |
| `cmd.about` | About | 정보 |  |
| `cmd.ast` | Show Syntax Tree | 구문 트리 표시 |  |
| `cmd.build` | Build Native Executable | 네이티브 실행 파일 빌드 |  |
| `cmd.change_language` | Change Display Language | 표시 언어 변경 |  |
| `cmd.clear_terminal` | Clear Terminal | 터미널 지우기 |  |
| `cmd.close_editor` | Close Editor | 편집기 닫기 |  |
| `cmd.command_palette` | Command Palette... | 명령 팔레트... |  |
| `cmd.compile` | Compile | 컴파일 |  |
| `cmd.copy` | Copy | 복사 |  |
| `cmd.cut` | Cut | 잘라내기 |  |
| `cmd.delete_line` | Delete Line | 줄 삭제 |  |
| `cmd.exit` | Exit | 끝내기 |  |
| `cmd.explorer` | Explorer | 탐색기 |  |
| `cmd.find` | Find | 찾기 |  |
| `cmd.go_to_line` | Go to Line... | 줄로 이동... |  |
| `cmd.install_extension` | Install VS Code Extension | VS Code 확장 설치 |  |
| `cmd.language_guide` | Language Guide | 언어 가이드 |  |
| `cmd.maximize` | Maximize Window | 창 최대화 |  |
| `cmd.move_line_down` | Move Line Down | 줄 아래로 이동 |  |
| `cmd.move_line_up` | Move Line Up | 줄 위로 이동 |  |
| `cmd.new_file` | New File | 새 파일 |  |
| `cmd.new_terminal` | New Terminal | 새 터미널 |  |
| `cmd.open_folder` | Open Folder... | 폴더 열기... |  |
| `cmd.paste` | Paste | 붙여넣기 |  |
| `cmd.quick_open` | Go to File... | 파일로 이동... |  |
| `cmd.redo` | Redo | 다시 실행 |  |
| `cmd.replace` | Replace | 바꾸기 |  |
| `cmd.reset_zoom` | Reset Zoom | 확대/축소 다시 설정 |  |
| `cmd.run` | Run Program | 프로그램 실행 |  |
| `cmd.run_view` | Run and Build | 실행 및 빌드 |  |
| `cmd.samples` | Sample Code | 샘플 코드 |  |
| `cmd.save` | Save | 저장 |  |
| `cmd.save_all` | Save All | 모두 저장 |  |
| `cmd.search` | Search | 검색 |  |
| `cmd.select_all` | Select All | 모두 선택 |  |
| `cmd.settings` | Open Settings File | 설정 파일 열기 |  |
| `cmd.toggle_comment` | Toggle Line Comment | 줄 주석 설정/해제 |  |
| `cmd.toggle_minimap` | Toggle Minimap | 미니맵 설정/해제 |  |
| `cmd.toggle_panel` | Toggle Panel | 패널 설정/해제 |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | 기본 사이드바 설정/해제 |  |
| `cmd.tokens` | Show Tokens | 토큰 표시 |  |
| `cmd.undo` | Undo | 실행 취소 |  |
| `cmd.zoom_in` | Zoom In | 확대 |  |
| `cmd.zoom_out` | Zoom Out | 축소 |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | 탐색기에서 파일을 열거나 Ctrl+N을 눌러 새로 만드세요. |  |
| `explorer.collapse` | Collapse Folders in Explorer | 탐색기에서 폴더 축소 |  |
| `explorer.refresh` | Refresh Explorer | 탐색기 새로 고침 |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | GhOGhNOOS 언어 지원: 구문 강조, 코드 조각, 괄호 및 파일 아이콘. |  |
| `find.none` | No results | 결과 없음 |  |
| `find.of` | {i} of {n} | {n}개 중 {i}번째 |  |
| `find.placeholder` | Find | 찾기 |  |
| `find.replace_placeholder` | Replace | 바꾸기 |  |
| `folder.placeholder` | Type a folder path and press Enter. | 폴더 경로를 입력하고 Enter 키를 누르세요. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | 1에서 {n} 사이의 줄 번호를 입력하세요. |  |
| `lang.placeholder` | Select Display Language | 표시 언어 선택 |  |
| `menu.edit` | Edit | 편집 |  |
| `menu.file` | File | 파일 |  |
| `menu.go` | Go | 이동 |  |
| `menu.help` | Help | 도움말 |  |
| `menu.run` | Run | 실행 |  |
| `menu.selection` | Selection | 선택 영역 |  |
| `menu.terminal` | Terminal | 터미널 |  |
| `menu.view` | View | 보기 |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS는 프로그래밍 언어입니다. 이 IDE는 전부 GhOGhNOOS로 작성되었습니다. |  |
| `msg.build_ok` | Executable created: {f} | 실행 파일이 생성됨: {f} |  |
| `msg.building` | Building native executable {f}... | 네이티브 실행 파일 {f} 빌드 중... |  |
| `msg.compile_ok` | Compilation finished successfully. | 컴파일이 완료되었습니다. |  |
| `msg.compiling` | Compiling {f}... | {f} 컴파일 중... |  |
| `msg.created` | Created {f} | 생성됨: {f} |  |
| `msg.debug` | Debug ({m}): | 디버그 ({m}): |  |
| `msg.done` | Done. | 완료. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | VS Code 확장 설치에 실패했습니다. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | VS Code 확장이 {p}에 설치되었습니다. 사용하려면 VS Code를 다시 로드하세요. |  |
| `msg.folder_missing` | Folder not found: {f} | 폴더를 찾을 수 없음: {f} |  |
| `msg.language` | Display language: {l} | 표시 언어: {l} |  |
| `msg.open_qq` | Open a .gh file first. | 먼저 .gh 파일을 여세요. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | GhOGhNOOS IDE가 준비되었습니다. |  |
| `msg.run_ok` | Program finished successfully. | 프로그램이 정상적으로 종료되었습니다. |  |
| `msg.running` | Running {f}: | {f} 실행 중: |  |
| `msg.save_failed` | Could not save {f} | {f}을(를) 저장할 수 없습니다 |  |
| `msg.saved` | Saved {f} | 저장됨: {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | 명령은 프로젝트 폴더에서 실행됩니다(10초 제한). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | 프로그램은 10초 후 자동으로 중지됩니다. |  |
| `palette.placeholder` | Type the name of a command to run. | 실행할 명령의 이름을 입력하세요. |  |
| `panel.close` | Close Panel | 패널 닫기 |  |
| `panel.messages` | MESSAGES | 메시지 |  |
| `panel.output` | OUTPUT | 출력 |  |
| `panel.problems` | PROBLEMS | 문제 |  |
| `panel.terminal` | TERMINAL | 터미널 |  |
| `problems.none` | No problems have been detected in the workspace. | 작업 영역에서 문제가 발견되지 않았습니다. |  |
| `quickopen.placeholder` | Search files by name | 이름으로 파일 검색 |  |
| `search.none` | No results found. | 결과가 없습니다. |  |
| `search.placeholder` | Search | 검색 |  |
| `search.results` | Results: {n} (files: {f}) | 결과: {n}(파일: {f}) |  |
| `status.errors` | Errors in program | 프로그램에 오류가 있음 |  |
| `status.ln_col` | Ln {l}, Col {c} | 줄 {l}, 열 {c} |  |
| `status.ready` | Ready | 준비 |  |
| `status.spaces` | Spaces: 4 | 공백: 4 |  |
| `view.explorer` | EXPLORER | 탐색기 |  |
| `view.nothing_built` | Nothing has been built yet. | 아직 빌드된 항목이 없습니다. |  |
| `view.outputs` | BUILD OUTPUTS | 빌드 출력 |  |
| `view.run` | RUN AND BUILD | 실행 및 빌드 |  |
| `view.search` | SEARCH | 검색 |  |
