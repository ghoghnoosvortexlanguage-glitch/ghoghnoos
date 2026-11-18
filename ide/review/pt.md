# GhOGhNOOS translation review — Português (pt)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | erro interno: rótulo não definido |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | O argumento {1} de «{2}» deve ser {3}, mas é {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Função «{1}»: número de argumentos esperado: {2}, fornecido: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Não é possível armazenar um valor {1} em uma variável {2} |  |
| `check.bad_target` | Invalid assignment target | Destino de atribuição inválido |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Os tipos dos operandos são diferentes: {1} e {2} (não há conversão automática; use int() ou float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue só são permitidos dentro de um laço |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Função interna «{1}»: número de argumentos esperado: {2}, fornecido: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | Não é possível inferir o parâmetro de tipo «{1}» a partir dos argumentos |  |
| `check.comparison` | comparison | comparação |  |
| `check.cond_bool` | The condition must be Bool, not {1} | A condição deve ser Bool, não {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | O tipo declarado {1} não corresponde ao tipo do valor {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | O argumento «{1}» está repetido |  |
| `check.dup_field` | Field «{1}» is repeated | O campo «{1}» está repetido |  |
| `check.dup_fn` | Function «{1}» is defined more than once | A função «{1}» está definida mais de uma vez |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | A variável global «{1}» está definida mais de uma vez |  |
| `check.dup_param` | Parameter «{1}» is repeated | O parâmetro «{1}» está repetido |  |
| `check.dup_type` | Type «{1}» is defined more than once | O tipo «{1}» está definido mais de uma vez |  |
| `check.dup_variant` | Variant «{1}» is repeated | A variante «{1}» está repetida |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | Uma lista vazia não tem tipo; escreva-o, por exemplo let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Um Map vazio não tem tipo; escreva-o, por exemplo {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float recebe um argumento Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | Os limites de um intervalo for devem ser Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | Um laço for não pode percorrer o tipo {1} |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | A variável «{1}» é imutável; declare-a com var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | Falta o método «{3}» na implementação de «{1}» para {2} |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | O método «{1}» na implementação de «{2}» não corresponde à assinatura do trait |  |
| `check.index_type` | The index must be Int, not {1} | O índice deve ser Int, não {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int recebe um argumento Int/Float/Bool/Str |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | O tipo do parâmetro «{1}» é desconhecido; escreva-o, por exemplo (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | len recebe exatamente um argumento Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | A condição do laço deve ser Bool, não {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | A chave de um Map deve ser Int, Str ou Bool, não {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | A chave do Map deve ser {1}, não {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | O match não é exaustivo; variantes não cobertas: {1} |  |
| `check.match_type` | match is not possible on type {1} | match não é possível no tipo {1} |  |
| `check.match_wild` | match on {1} needs a _ arm | Um match sobre {1} precisa de um ramo _ |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | A função «{1}» deve retornar um valor {2} em todos os caminhos |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | Os elementos da lista devem ter o mesmo tipo: {1} e {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | «{1}» só pode ser usado em uma variável mutável (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | O struct «{1}» não tem campo chamado «{2}» |  |
| `check.no_fields` | Type {1} has no fields | O tipo {1} não tem campos |  |
| `check.no_method` | Type {1} has no method named «{2}» | O tipo {1} não tem método chamado «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | O enum «{1}» não tem variante chamada «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | O tipo de None é desconhecido; escreva-o, por exemplo {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | «{1}» não é uma função e não pode ser chamado |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | O tipo {1} não implementa o trait «{2}» |  |
| `check.not_indexable` | Type {1} cannot be indexed | O tipo {1} não pode ser indexado |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | O operador {1} não está definido para o tipo {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | O padrão «{1}» não corresponde ao tipo {2} |  |
| `check.print_unit` | A Unit value cannot be printed | Um valor Unit não pode ser impresso |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | A variável «{1}» já está definida neste escopo |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | O nome «{1}» é reservado para uma função interna |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | O tipo completo de Result é desconhecido; escreva-o, por exemplo {1} |  |
| `check.return_outside` | return is not allowed outside a function | return não é permitido fora de uma função |  |
| `check.return_type` | The function must return {1} but returns {2} | A função deve retornar {1}, mas retorna {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str recebe exatamente um argumento (não Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | ? só é permitido dentro de uma função que retorna Option ou Result |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | O tipo de erro de ? ({1}) não corresponde ao da função ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | ? não pode ser usado no tipo {1} |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | Tipo «{1}»: número de parâmetros de tipo esperado: {2}, fornecido: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | O operador não pode ser usado com o tipo {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | A função «{1}» não está definida |  |
| `check.undefined_var` | Variable «{1}» is not defined | A variável «{1}» não está definida |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Um valor Unit não pode ser armazenado em uma variável |  |
| `check.unknown_trait` | Trait «{1}» is not defined | O trait «{1}» não está definido |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | Variante «{1}»: número de valores esperado: {2}, fornecido: {3} |  |
| `err.prefix` | error [line {1}]: {2} | erro [linha {1}]: {2} |  |
| `font.invalid` | Invalid font file | Arquivo de fonte inválido |  |
| `font.missing_table` | The font has no {1} table | A fonte não tem a tabela {1} |  |
| `font.no_cmap` | The font has no usable cmap | A fonte não tem um cmap utilizável |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Não foi possível ler a fonte «{1}»: {2} |  |
| `gen.bool_binary` | Bool binary operator | operador binário Bool |  |
| `gen.break_outside` | break outside a loop | break fora de um laço |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | função interna «{1}» (por enquanto só no interpretador) |  |
| `gen.continue_outside` | continue outside a loop | continue fora de um laço |  |
| `gen.float_fn` | the float function | a função float |  |
| `gen.float_type` | the Float type | o tipo Float |  |
| `gen.fn_missing` | function not found | função não encontrada |  |
| `gen.globals` | global variables (interpreter only for now) | variáveis globais (por enquanto só no interpretador) |  |
| `gen.int_binary` | Int binary operator | operador binário Int |  |
| `gen.int_conv` | int() on Float and Str | int() em Float e Str |  |
| `gen.internal` | Internal code generator error: {1} | Erro interno do gerador de código: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len em um valor que não é Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, listas e Map (por enquanto só no interpretador) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, funções anônimas e \|> (por enquanto só no interpretador) |  |
| `gen.print_type` | printing this type | impressão deste tipo |  |
| `gen.rt_div0` | runtime error: division by zero | erro em tempo de execução: divisão por zero |  |
| `gen.rt_oom` | runtime error: out of heap memory | erro em tempo de execução: memória heap esgotada |  |
| `gen.rt_overflow` | runtime error: integer overflow | erro em tempo de execução: estouro de inteiro |  |
| `gen.str_order` | ordering comparison of strings | comparação de ordem de strings |  |
| `gen.str_type` | str() on this type | str() neste tipo |  |
| `gen.unary` | unary operator | operador unário |  |
| `gen.unit_op` | operator on Unit | operador sobre Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} ainda não é suportado pelo backend nativo (use o comando run) |  |
| `gen.unsupported_word` | unsupported | não suportado |  |
| `gen.var_missing` | variable not found | variável não encontrada |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Sequência de escape desconhecida: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Número de ponto flutuante inválido |  |
| `lex.bad_hex` | Invalid hexadecimal number | Número hexadecimal inválido |  |
| `lex.bang` | '!' alone is not allowed; use not or != | '!' sozinho não é permitido; use not ou != |  |
| `lex.dot` | A single '.' is not part of the language yet | Um '.' isolado ainda não faz parte da linguagem |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Parêntese de fechamento inesperado |  |
| `lex.indent` | Indentation does not match any outer level | A indentação não corresponde a nenhum nível externo |  |
| `lex.int_too_big` | Integer literal is too large | O literal inteiro é grande demais |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Dígitos persas/árabes não são permitidos no código; use 0-9 (são permitidos dentro de strings) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | «{1}» não é uma palavra-chave; o código GhOGhNOOS é escrito em inglês: use «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Tabulações não são permitidas; use espaços |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Parêntese não fechado |  |
| `lex.unknown_char` | Unknown character: '{1}' | Caractere desconhecido: '{1}' |  |
| `lex.unterminated` | Unterminated string | String não terminada |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | A função interna «{1}» não está implementada |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Falha ao executar «{1}»: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | O programa foi interrompido após {1} ms (limite de tempo atingido) |  |
| `main.built` | Built: {1} ({2} bytes) | Gerado: {1} ({2} bytes) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | Módulo «{1}» não encontrado (arquivo {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | O módulo «{1}» só pode conter declarações (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | erro: nenhum caminho de arquivo foi informado |  |
| `main.ok` | OK: no errors found | OK: nenhum erro encontrado |  |
| `main.options` | Options: | Opções: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Falha ao ler as permissões: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Falha ao definir a permissão de execução: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Não é possível ler o arquivo «{1}»: {2} |  |
| `main.thread` | Could not create a thread | Não foi possível criar uma thread |  |
| `main.u_ast` | show the syntax tree | mostrar a árvore sintática |  |
| `main.u_build` | build a native executable (Linux x86-64) | gerar um executável nativo (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | listar as funções internas |  |
| `main.u_check` | check syntax and types only | verificar apenas sintaxe e tipos |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | mostrar erros como error:LINE: mensagem (para ferramentas e o IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | idioma das mensagens: um dos 30 códigos de idioma (padrão: QQ_LANG ou fa) |  |
| `main.u_run` | type-check and run with the interpreter | verificar tipos e executar com o interpretador |  |
| `main.u_tokens` | show the tokens | mostrar os tokens |  |
| `main.u_version` | show the version | mostrar a versão |  |
| `main.unknown_cmd` | Unknown command: {1} | Comando desconhecido: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | O idioma «{1}» não é suportado; idiomas: {2} |  |
| `main.usage` | Usage: | Uso: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | Falha ao gravar «{1}»: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | erro [linha {1}]: expressão inválida: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' após o nome do parâmetro |  |
| `parse.end_of_line` | end of line | fim de linha |  |
| `parse.enum_name` | an enum name | um nome de enum |  |
| `parse.expected` | Expected {1} but found {2} | Era esperado {1}, mas foi encontrado {2} |  |
| `parse.field_name` | a field name | um nome de campo |  |
| `parse.fn_name` | a function name | um nome de função |  |
| `parse.global_name` | a global variable name | um nome de variável global |  |
| `parse.indent` | an indented block | um bloco indentado |  |
| `parse.loop_var` | a loop variable name | um nome de variável de laço |  |
| `parse.member_name` | a method or field name | um nome de método ou campo |  |
| `parse.module_name` | a module name | um nome de módulo |  |
| `parse.newline_after_colon` | a new line after ':' | uma nova linha após ':' |  |
| `parse.param_name` | a parameter name | um nome de parâmetro |  |
| `parse.pattern` | a pattern | um padrão |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | O lado direito de \|> deve ser uma chamada de função |  |
| `parse.struct_name` | a struct name | um nome de struct |  |
| `parse.trait_name` | a trait name | um nome de trait |  |
| `parse.type_name` | a type name | um nome de tipo |  |
| `parse.type_param_name` | a type parameter name | um nome de parâmetro de tipo |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | O tipo «{1}» não existe (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | um nome de variável |  |
| `parse.variant_name` | a variant name | um nome de variante |  |
| `plat.closed` | The display connection was closed | A conexão com o display foi fechada |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Falha ao conectar ao display {1}: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Nenhuma janela ou tela está aberta ainda (chame win_open ou canvas_open primeiro) |  |
| `plat.no_display` | The DISPLAY variable is not set | A variável DISPLAY não está definida |  |
| `plat.no_window` | The window is not open | A janela não está aberta |  |
| `plat.refused` | The display refused the connection: {1} | O display recusou a conexão: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Falha ao enviar para o display: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | aviso: não foi possível abrir uma janela ({1}); continuando com uma tela fora da tela visível |  |
| `plat.x11_error` | X11 error code {1} | Erro X11 código {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Bloco PNG truncado |  |
| `png.bad_color` | Unknown PNG color type | Tipo de cor PNG desconhecido |  |
| `png.bad_data` | Invalid PNG data | Dados PNG inválidos |  |
| `png.bad_filter` | Invalid PNG filter | Filtro PNG inválido |  |
| `png.not_png` | Not a PNG file | Não é um arquivo PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Somente PNG de 8 bits não entrelaçado é suportado |  |
| `png.short` | Image data is too short | Os dados da imagem são curtos demais |  |
| `rt.bad_conv` | invalid conversion | conversão inválida |  |
| `rt.bad_op` | invalid operator (internal error) | operador inválido (erro interno) |  |
| `rt.bad_types` | incompatible types (internal error) | tipos incompatíveis (erro interno) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | operador unário inválido (erro interno) |  |
| `rt.div0` | division by zero | divisão por zero |  |
| `rt.expect_bool` | internal error: expected Bool | erro interno: esperado Bool |  |
| `rt.expect_int` | internal error: expected Int | erro interno: esperado Int |  |
| `rt.index` | Index {1} is out of range (length {2}) | O índice {1} está fora do intervalo (comprimento {2}) |  |
| `rt.len_str` | len only works on Str | len só funciona com Str |  |
| `rt.no_key` | Key {1} is not in the Map | A chave {1} não está no Map |  |
| `rt.overflow` | integer overflow | estouro de inteiro |  |
| `rt.pop_empty` | pop is not possible on an empty list | pop não é possível em uma lista vazia |  |
| `rt.prefix` | runtime error [line {1}]: {2} | erro em tempo de execução [linha {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | resto de divisão por zero |  |
| `rt.stack` | Recursion is too deep (stack overflow) | A recursão é profunda demais (estouro de pilha) |  |
| `rt.str_to_float` | The string cannot be converted to Float | A string não pode ser convertida para Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | A string não pode ser convertida para Int |  |
| `rt.undefined_fn` | undefined function | função não definida |  |
| `rt.undefined_var` | undefined variable | variável não definida |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap em Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | unwrap não é possível em None |  |
| `zlib.bad_block` | Invalid block type | Tipo de bloco inválido |  |
| `zlib.bad_distance` | Invalid distance | Distância inválida |  |
| `zlib.bad_huffman` | Invalid Huffman code | Código de Huffman inválido |  |
| `zlib.bad_length` | Invalid length | Comprimento inválido |  |
| `zlib.distance_far` | Distance points before the start of the data | A distância aponta para antes do início dos dados |  |
| `zlib.repeat` | Repeat code without a previous length | Código de repetição sem comprimento anterior |  |
| `zlib.stored_short` | Truncated stored block | Bloco armazenado truncado |  |
| `zlib.truncated` | Compressed data is truncated | Os dados compactados estão truncados |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | Compilador GhOGhNOOS |  |
| `cmd.about` | About | Sobre |  |
| `cmd.ast` | Show Syntax Tree | Mostrar árvore sintática |  |
| `cmd.build` | Build Native Executable | Gerar executável nativo |  |
| `cmd.change_language` | Change Display Language | Alterar idioma de exibição |  |
| `cmd.clear_terminal` | Clear Terminal | Limpar terminal |  |
| `cmd.close_editor` | Close Editor | Fechar editor |  |
| `cmd.command_palette` | Command Palette... | Paleta de comandos... |  |
| `cmd.compile` | Compile | Compilar |  |
| `cmd.copy` | Copy | Copiar |  |
| `cmd.cut` | Cut | Recortar |  |
| `cmd.delete_line` | Delete Line | Excluir linha |  |
| `cmd.exit` | Exit | Sair |  |
| `cmd.explorer` | Explorer | Explorador |  |
| `cmd.find` | Find | Localizar |  |
| `cmd.go_to_line` | Go to Line... | Ir para linha... |  |
| `cmd.install_extension` | Install VS Code Extension | Instalar extensão do VS Code |  |
| `cmd.language_guide` | Language Guide | Guia da linguagem |  |
| `cmd.maximize` | Maximize Window | Maximizar janela |  |
| `cmd.move_line_down` | Move Line Down | Mover linha para baixo |  |
| `cmd.move_line_up` | Move Line Up | Mover linha para cima |  |
| `cmd.new_file` | New File | Novo arquivo |  |
| `cmd.new_terminal` | New Terminal | Novo terminal |  |
| `cmd.open_folder` | Open Folder... | Abrir pasta... |  |
| `cmd.paste` | Paste | Colar |  |
| `cmd.quick_open` | Go to File... | Ir para arquivo... |  |
| `cmd.redo` | Redo | Refazer |  |
| `cmd.replace` | Replace | Substituir |  |
| `cmd.reset_zoom` | Reset Zoom | Redefinir zoom |  |
| `cmd.run` | Run Program | Executar programa |  |
| `cmd.run_view` | Run and Build | Executar e compilar |  |
| `cmd.samples` | Sample Code | Código de exemplo |  |
| `cmd.save` | Save | Salvar |  |
| `cmd.save_all` | Save All | Salvar tudo |  |
| `cmd.search` | Search | Pesquisar |  |
| `cmd.select_all` | Select All | Selecionar tudo |  |
| `cmd.settings` | Open Settings File | Abrir arquivo de configurações |  |
| `cmd.toggle_comment` | Toggle Line Comment | Alternar comentário de linha |  |
| `cmd.toggle_minimap` | Toggle Minimap | Alternar minimapa |  |
| `cmd.toggle_panel` | Toggle Panel | Alternar painel |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Alternar barra lateral principal |  |
| `cmd.tokens` | Show Tokens | Mostrar tokens |  |
| `cmd.undo` | Undo | Desfazer |  |
| `cmd.zoom_in` | Zoom In | Ampliar |  |
| `cmd.zoom_out` | Zoom Out | Reduzir |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Abra um arquivo no explorador ou pressione Ctrl+N para criar um. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Recolher pastas no explorador |  |
| `explorer.refresh` | Refresh Explorer | Atualizar explorador |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | Suporte à linguagem GhOGhNOOS: realce de sintaxe, snippets, colchetes e ícones de arquivo. |  |
| `find.none` | No results | Nenhum resultado |  |
| `find.of` | {i} of {n} | {i} de {n} |  |
| `find.placeholder` | Find | Localizar |  |
| `find.replace_placeholder` | Replace | Substituir |  |
| `folder.placeholder` | Type a folder path and press Enter. | Digite o caminho de uma pasta e pressione Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Digite um número de linha entre 1 e {n}. |  |
| `lang.placeholder` | Select Display Language | Selecionar idioma de exibição |  |
| `menu.edit` | Edit | Editar |  |
| `menu.file` | File | Arquivo |  |
| `menu.go` | Go | Ir |  |
| `menu.help` | Help | Ajuda |  |
| `menu.run` | Run | Executar |  |
| `menu.selection` | Selection | Seleção |  |
| `menu.terminal` | Terminal | Terminal |  |
| `menu.view` | View | Exibir |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | GhOGhNOOS é uma linguagem de programação. Este IDE foi escrito inteiramente em GhOGhNOOS. |  |
| `msg.build_ok` | Executable created: {f} | Executável criado: {f} |  |
| `msg.building` | Building native executable {f}... | Gerando o executável nativo {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | Compilação concluída com sucesso. |  |
| `msg.compiling` | Compiling {f}... | Compilando {f}... |  |
| `msg.created` | Created {f} | {f} criado |  |
| `msg.debug` | Debug ({m}): | Depurar ({m}): |  |
| `msg.done` | Done. | Concluído. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | Falha ao instalar a extensão do VS Code. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | Extensão do VS Code instalada em {p}. Recarregue o VS Code para usá-la. |  |
| `msg.folder_missing` | Folder not found: {f} | Pasta não encontrada: {f} |  |
| `msg.language` | Display language: {l} | Idioma de exibição: {l} |  |
| `msg.open_qq` | Open a .qq file first. | Abra primeiro um arquivo .qq. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | O IDE GhOGhNOOS está pronto. |  |
| `msg.run_ok` | Program finished successfully. | O programa terminou com sucesso. |  |
| `msg.running` | Running {f}: | Executando {f}: |  |
| `msg.save_failed` | Could not save {f} | Não foi possível salvar {f} |  |
| `msg.saved` | Saved {f} | {f} salvo |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Os comandos são executados na pasta do projeto (limite de 10 segundos). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Os programas param automaticamente após 10 segundos. |  |
| `palette.placeholder` | Type the name of a command to run. | Digite o nome de um comando para executar. |  |
| `panel.close` | Close Panel | Fechar painel |  |
| `panel.messages` | MESSAGES | MENSAGENS |  |
| `panel.output` | OUTPUT | SAÍDA |  |
| `panel.problems` | PROBLEMS | PROBLEMAS |  |
| `panel.terminal` | TERMINAL | TERMINAL |  |
| `problems.none` | No problems have been detected in the workspace. | Nenhum problema foi detectado no espaço de trabalho. |  |
| `quickopen.placeholder` | Search files by name | Pesquisar arquivos por nome |  |
| `search.none` | No results found. | Nenhum resultado encontrado. |  |
| `search.placeholder` | Search | Pesquisar |  |
| `search.results` | Results: {n} (files: {f}) | Resultados: {n} (arquivos: {f}) |  |
| `status.errors` | Errors in program | Erros no programa |  |
| `status.ln_col` | Ln {l}, Col {c} | Ln {l}, Col {c} |  |
| `status.ready` | Ready | Pronto |  |
| `status.spaces` | Spaces: 4 | Espaços: 4 |  |
| `view.explorer` | EXPLORER | EXPLORADOR |  |
| `view.nothing_built` | Nothing has been built yet. | Nada foi compilado ainda. |  |
| `view.outputs` | BUILD OUTPUTS | SAÍDAS DE COMPILAÇÃO |  |
| `view.run` | RUN AND BUILD | EXECUTAR E COMPILAR |  |
| `view.search` | SEARCH | PESQUISAR |  |
