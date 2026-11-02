# Qoqnoos translation review — Español (es)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (150)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | error interno: etiqueta sin definir |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | El argumento {1} de «{2}» debe ser {3} pero es {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Función «{1}»: argumentos esperados: {2}, recibidos: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | No se puede guardar un valor {1} en una variable {2} |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Los tipos de los operandos difieren: {1} y {2} (no hay conversión automática; use int() o float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | break/continue solo se permiten dentro de un bucle |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Función integrada «{1}»: argumentos esperados: {2}, recibidos: {3} |  |
| `check.comparison` | comparison | comparación |  |
| `check.cond_bool` | The condition must be Bool, not {1} | La condición debe ser Bool, no {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | El tipo declarado {1} no coincide con el tipo del valor {2} |  |
| `check.dup_fn` | Function «{1}» is defined more than once | La función «{1}» está definida más de una vez |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | La variable global «{1}» está definida más de una vez |  |
| `check.dup_param` | Parameter «{1}» is repeated | El parámetro «{1}» está repetido |  |
| `check.float_arg` | float takes one Int/Float/Str argument | float recibe un argumento Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | Los límites de un rango for deben ser Int |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | La variable «{1}» es inmutable; declárela con var |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | int recibe un argumento Int/Float/Bool/Str |  |
| `check.len_arg` | len takes exactly one Str argument | len recibe exactamente un argumento Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | La condición del bucle debe ser Bool, no {1} |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | La función «{1}» debe devolver un valor {2} en todas las rutas |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | El operador {1} no está definido para el tipo {2} |  |
| `check.print_unit` | A Unit value cannot be printed | No se puede imprimir un valor Unit |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | La variable «{1}» ya está definida en este ámbito |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | El nombre «{1}» está reservado para una función integrada |  |
| `check.return_outside` | return is not allowed outside a function | return no está permitido fuera de una función |  |
| `check.return_type` | The function must return {1} but returns {2} | La función debe devolver {1} pero devuelve {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | str recibe exactamente un argumento (que no sea Unit) |  |
| `check.unary_type` | The operator cannot be used on type {1} | El operador no se puede usar con el tipo {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | La función «{1}» no está definida |  |
| `check.undefined_var` | Variable «{1}» is not defined | La variable «{1}» no está definida |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Un valor Unit no se puede guardar en una variable |  |
| `err.prefix` | error [line {1}]: {2} | error [línea {1}]: {2} |  |
| `font.invalid` | Invalid font file | Archivo de fuente no válido |  |
| `font.missing_table` | The font has no {1} table | La fuente no tiene la tabla {1} |  |
| `font.no_cmap` | The font has no usable cmap | La fuente no tiene un cmap utilizable |  |
| `font.read_failed` | Could not read font «{1}»: {2} | No se pudo leer la fuente «{1}»: {2} |  |
| `gen.bool_binary` | Bool binary operator | operador binario Bool |  |
| `gen.break_outside` | break outside a loop | break fuera de un bucle |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | función integrada «{1}» (por ahora solo en el intérprete) |  |
| `gen.continue_outside` | continue outside a loop | continue fuera de un bucle |  |
| `gen.float_fn` | the float function | la función float |  |
| `gen.float_type` | the Float type | el tipo Float |  |
| `gen.fn_missing` | function not found | función no encontrada |  |
| `gen.globals` | global variables (interpreter only for now) | variables globales (por ahora solo en el intérprete) |  |
| `gen.int_binary` | Int binary operator | operador binario Int |  |
| `gen.int_conv` | int() on Float and Str | int() sobre Float y Str |  |
| `gen.internal` | Internal code generator error: {1} | Error interno del generador de código: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len sobre un valor que no es Str |  |
| `gen.print_type` | printing this type | imprimir este tipo |  |
| `gen.rt_div0` | runtime error: division by zero | error en tiempo de ejecución: división por cero |  |
| `gen.rt_oom` | runtime error: out of heap memory | error en tiempo de ejecución: memoria heap agotada |  |
| `gen.rt_overflow` | runtime error: integer overflow | error en tiempo de ejecución: desbordamiento de entero |  |
| `gen.str_order` | ordering comparison of strings | comparación de orden de cadenas |  |
| `gen.str_type` | str() on this type | str() sobre este tipo |  |
| `gen.unary` | unary operator | operador unario |  |
| `gen.unit_op` | operator on Unit | operador sobre Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: {2} aún no es compatible con el backend nativo (use el comando run) |  |
| `gen.unsupported_word` | unsupported | no compatible |  |
| `gen.var_missing` | variable not found | variable no encontrada |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Secuencia de escape desconocida: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Número de coma flotante no válido |  |
| `lex.bad_hex` | Invalid hexadecimal number | Número hexadecimal no válido |  |
| `lex.bang` | '!' alone is not allowed; use not or != | '!' solo no está permitido; use not o != |  |
| `lex.dot` | A single '.' is not part of the language yet | Un '.' aislado todavía no forma parte del lenguaje |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Paréntesis de cierre inesperado |  |
| `lex.indent` | Indentation does not match any outer level | La sangría no coincide con ningún nivel exterior |  |
| `lex.int_too_big` | Integer literal is too large | El literal entero es demasiado grande |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | No se permiten dígitos persas/árabes en el código; use 0-9 (se permiten dentro de cadenas) |  |
| `lex.persian_kw` | «{1}» is not a keyword; Qoqnoos code is written in English: use «{2}» | «{1}» no es una palabra clave; el código Qoqnoos se escribe en inglés: use «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | No se permiten tabulaciones; use espacios |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Paréntesis sin cerrar |  |
| `lex.unknown_char` | Unknown character: '{1}' | Carácter desconocido: '{1}' |  |
| `lex.unterminated` | Unterminated string | Cadena sin cerrar |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | La función integrada «{1}» no está implementada |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | No se pudo ejecutar «{1}»: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | El programa se detuvo después de {1} ms (se alcanzó el límite de tiempo) |  |
| `main.built` | Built: {1} ({2} bytes) | Compilado: {1} ({2} bytes) |  |
| `main.no_file` | error: no file path was given | error: no se indicó la ruta de un archivo |  |
| `main.ok` | OK: no errors found | Correcto: no se encontraron errores |  |
| `main.options` | Options: | Opciones: |  |
| `main.perm_read` | Reading the permissions failed: {1} | No se pudieron leer los permisos: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | No se pudo establecer el permiso de ejecución: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | No se puede leer el archivo «{1}»: {2} |  |
| `main.thread` | Could not create a thread | No se pudo crear un hilo |  |
| `main.u_ast` | show the syntax tree | mostrar el árbol sintáctico |  |
| `main.u_build` | build a native executable (Linux x86-64) | compilar un ejecutable nativo (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | listar las funciones integradas |  |
| `main.u_check` | check syntax and types only | comprobar solo sintaxis y tipos |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | mostrar los errores como error:LINE: mensaje (para herramientas y el IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | idioma de los mensajes: uno de los 30 códigos de idioma (predeterminado: QQ_LANG o fa) |  |
| `main.u_run` | type-check and run with the interpreter | comprobar tipos y ejecutar con el intérprete |  |
| `main.u_tokens` | show the tokens | mostrar los tokens |  |
| `main.u_version` | show the version | mostrar la versión |  |
| `main.unknown_cmd` | Unknown command: {1} | Comando desconocido: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | El idioma «{1}» no es compatible; idiomas: {2} |  |
| `main.usage` | Usage: | Uso: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | No se pudo escribir «{1}»: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | error [línea {1}]: expresión no válida: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' después del nombre del parámetro |  |
| `parse.end_of_line` | end of line | fin de línea |  |
| `parse.expected` | Expected {1} but found {2} | Se esperaba {1} pero se encontró {2} |  |
| `parse.fn_name` | a function name | un nombre de función |  |
| `parse.global_name` | a global variable name | un nombre de variable global |  |
| `parse.indent` | an indented block | un bloque con sangría |  |
| `parse.loop_var` | a loop variable name | un nombre de variable de bucle |  |
| `parse.newline_after_colon` | a new line after ':' | una línea nueva después de ':' |  |
| `parse.param_name` | a parameter name | un nombre de parámetro |  |
| `parse.type_name` | a type name | un nombre de tipo |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | El tipo «{1}» no existe (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | un nombre de variable |  |
| `plat.closed` | The display connection was closed | Se cerró la conexión con la pantalla |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Error al conectar con la pantalla {1}: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Todavía no hay ninguna ventana ni lienzo abierto (llame primero a win_open o canvas_open) |  |
| `plat.no_display` | The DISPLAY variable is not set | La variable DISPLAY no está definida |  |
| `plat.no_window` | The window is not open | La ventana no está abierta |  |
| `plat.refused` | The display refused the connection: {1} | La pantalla rechazó la conexión: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Error al enviar a la pantalla: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | advertencia: no se pudo abrir una ventana ({1}); se continúa con un lienzo fuera de pantalla |  |
| `plat.x11_error` | X11 error code {1} | Error de X11 con código {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Fragmento PNG truncado |  |
| `png.bad_color` | Unknown PNG color type | Tipo de color PNG desconocido |  |
| `png.bad_data` | Invalid PNG data | Datos PNG no válidos |  |
| `png.bad_filter` | Invalid PNG filter | Filtro PNG no válido |  |
| `png.not_png` | Not a PNG file | No es un archivo PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Solo se admite PNG de 8 bits sin entrelazado |  |
| `png.short` | Image data is too short | Los datos de la imagen son demasiado cortos |  |
| `rt.bad_conv` | invalid conversion | conversión no válida |  |
| `rt.bad_op` | invalid operator (internal error) | operador no válido (error interno) |  |
| `rt.bad_types` | incompatible types (internal error) | tipos incompatibles (error interno) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | operador unario no válido (error interno) |  |
| `rt.div0` | division by zero | división por cero |  |
| `rt.expect_bool` | internal error: expected Bool | error interno: se esperaba Bool |  |
| `rt.expect_int` | internal error: expected Int | error interno: se esperaba Int |  |
| `rt.len_str` | len only works on Str | len solo funciona con Str |  |
| `rt.overflow` | integer overflow | desbordamiento de entero |  |
| `rt.prefix` | runtime error [line {1}]: {2} | error en tiempo de ejecución [línea {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | resto de una división por cero |  |
| `rt.stack` | Recursion is too deep (stack overflow) | La recursión es demasiado profunda (desbordamiento de pila) |  |
| `rt.str_to_float` | The string cannot be converted to Float | La cadena no se puede convertir a Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | La cadena no se puede convertir a Int |  |
| `rt.undefined_fn` | undefined function | función no definida |  |
| `rt.undefined_var` | undefined variable | variable no definida |  |
| `zlib.bad_block` | Invalid block type | Tipo de bloque no válido |  |
| `zlib.bad_distance` | Invalid distance | Distancia no válida |  |
| `zlib.bad_huffman` | Invalid Huffman code | Código Huffman no válido |  |
| `zlib.bad_length` | Invalid length | Longitud no válida |  |
| `zlib.distance_far` | Distance points before the start of the data | La distancia apunta antes del inicio de los datos |  |
| `zlib.repeat` | Repeat code without a previous length | Código de repetición sin longitud anterior |  |
| `zlib.stored_short` | Truncated stored block | Bloque almacenado truncado |  |
| `zlib.truncated` | Compressed data is truncated | Los datos comprimidos están truncados |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | Qoqnoos Compiler | Compilador Qoqnoos |  |
| `cmd.about` | About | Acerca de |  |
| `cmd.ast` | Show Syntax Tree | Mostrar árbol sintáctico |  |
| `cmd.build` | Build Native Executable | Compilar ejecutable nativo |  |
| `cmd.change_language` | Change Display Language | Cambiar idioma de visualización |  |
| `cmd.clear_terminal` | Clear Terminal | Borrar terminal |  |
| `cmd.close_editor` | Close Editor | Cerrar editor |  |
| `cmd.command_palette` | Command Palette... | Paleta de comandos... |  |
| `cmd.compile` | Compile | Compilar |  |
| `cmd.copy` | Copy | Copiar |  |
| `cmd.cut` | Cut | Cortar |  |
| `cmd.delete_line` | Delete Line | Eliminar línea |  |
| `cmd.exit` | Exit | Salir |  |
| `cmd.explorer` | Explorer | Explorador |  |
| `cmd.find` | Find | Buscar |  |
| `cmd.go_to_line` | Go to Line... | Ir a la línea... |  |
| `cmd.install_extension` | Install VS Code Extension | Instalar extensión de VS Code |  |
| `cmd.language_guide` | Language Guide | Guía del lenguaje |  |
| `cmd.maximize` | Maximize Window | Maximizar ventana |  |
| `cmd.move_line_down` | Move Line Down | Mover línea hacia abajo |  |
| `cmd.move_line_up` | Move Line Up | Mover línea hacia arriba |  |
| `cmd.new_file` | New File | Nuevo archivo |  |
| `cmd.new_terminal` | New Terminal | Nuevo terminal |  |
| `cmd.open_folder` | Open Folder... | Abrir carpeta... |  |
| `cmd.paste` | Paste | Pegar |  |
| `cmd.quick_open` | Go to File... | Ir al archivo... |  |
| `cmd.redo` | Redo | Rehacer |  |
| `cmd.replace` | Replace | Reemplazar |  |
| `cmd.reset_zoom` | Reset Zoom | Restablecer zoom |  |
| `cmd.run` | Run Program | Ejecutar programa |  |
| `cmd.run_view` | Run and Build | Ejecutar y compilar |  |
| `cmd.samples` | Sample Code | Código de ejemplo |  |
| `cmd.save` | Save | Guardar |  |
| `cmd.save_all` | Save All | Guardar todo |  |
| `cmd.search` | Search | Buscar |  |
| `cmd.select_all` | Select All | Seleccionar todo |  |
| `cmd.settings` | Open Settings File | Abrir archivo de configuración |  |
| `cmd.toggle_comment` | Toggle Line Comment | Alternar comentario de línea |  |
| `cmd.toggle_minimap` | Toggle Minimap | Alternar minimapa |  |
| `cmd.toggle_panel` | Toggle Panel | Alternar panel |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Alternar barra lateral principal |  |
| `cmd.tokens` | Show Tokens | Mostrar tokens |  |
| `cmd.undo` | Undo | Deshacer |  |
| `cmd.zoom_in` | Zoom In | Acercar |  |
| `cmd.zoom_out` | Zoom Out | Alejar |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Abra un archivo desde el explorador o pulse Ctrl+N para crear uno. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Contraer carpetas en el explorador |  |
| `explorer.refresh` | Refresh Explorer | Actualizar explorador |  |
| `ext.description` | Qoqnoos language support: syntax highlighting, snippets, brackets and file icons. | Compatibilidad con el lenguaje Qoqnoos: resaltado de sintaxis, fragmentos, corchetes e iconos de archivo. |  |
| `find.none` | No results | Sin resultados |  |
| `find.of` | {i} of {n} | {i} de {n} |  |
| `find.placeholder` | Find | Buscar |  |
| `find.replace_placeholder` | Replace | Reemplazar |  |
| `folder.placeholder` | Type a folder path and press Enter. | Escriba la ruta de una carpeta y pulse Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Escriba un número de línea entre 1 y {n}. |  |
| `lang.placeholder` | Select Display Language | Seleccionar idioma de visualización |  |
| `menu.edit` | Edit | Editar |  |
| `menu.file` | File | Archivo |  |
| `menu.go` | Go | Ir |  |
| `menu.help` | Help | Ayuda |  |
| `menu.run` | Run | Ejecutar |  |
| `menu.selection` | Selection | Selección |  |
| `menu.terminal` | Terminal | Terminal |  |
| `menu.view` | View | Ver |  |
| `msg.about` | Qoqnoos is a programming language. This IDE is written entirely in Qoqnoos. | Qoqnoos es un lenguaje de programación. Este IDE está escrito completamente en Qoqnoos. |  |
| `msg.build_ok` | Executable created: {f} | Ejecutable creado: {f} |  |
| `msg.building` | Building native executable {f}... | Compilando el ejecutable nativo {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | La compilación finalizó correctamente. |  |
| `msg.compiling` | Compiling {f}... | Compilando {f}... |  |
| `msg.created` | Created {f} | Creado {f} |  |
| `msg.debug` | Debug ({m}): | Depurar ({m}): |  |
| `msg.done` | Done. | Hecho. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | No se pudo instalar la extensión de VS Code. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | Extensión de VS Code instalada en {p}. Recargue VS Code para usarla. |  |
| `msg.folder_missing` | Folder not found: {f} | Carpeta no encontrada: {f} |  |
| `msg.language` | Display language: {l} | Idioma de visualización: {l} |  |
| `msg.open_qq` | Open a .qq file first. | Abra primero un archivo .qq. |  |
| `msg.ready` | Qoqnoos IDE is ready. | El IDE de Qoqnoos está listo. |  |
| `msg.run_ok` | Program finished successfully. | El programa finalizó correctamente. |  |
| `msg.running` | Running {f}: | Ejecutando {f}: |  |
| `msg.save_failed` | Could not save {f} | No se pudo guardar {f} |  |
| `msg.saved` | Saved {f} | Guardado {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Los comandos se ejecutan en la carpeta del proyecto (límite de 10 segundos). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Los programas se detienen automáticamente tras 10 segundos. |  |
| `palette.placeholder` | Type the name of a command to run. | Escriba el nombre de un comando para ejecutarlo. |  |
| `panel.close` | Close Panel | Cerrar panel |  |
| `panel.messages` | MESSAGES | MENSAJES |  |
| `panel.output` | OUTPUT | SALIDA |  |
| `panel.problems` | PROBLEMS | PROBLEMAS |  |
| `panel.terminal` | TERMINAL | TERMINAL |  |
| `problems.none` | No problems have been detected in the workspace. | No se han detectado problemas en el área de trabajo. |  |
| `quickopen.placeholder` | Search files by name | Buscar archivos por nombre |  |
| `search.none` | No results found. | No se encontraron resultados. |  |
| `search.placeholder` | Search | Buscar |  |
| `search.results` | Results: {n} (files: {f}) | Resultados: {n} (archivos: {f}) |  |
| `status.errors` | Errors in program | Errores en el programa |  |
| `status.ln_col` | Ln {l}, Col {c} | Lín. {l}, col. {c} |  |
| `status.ready` | Ready | Listo |  |
| `status.spaces` | Spaces: 4 | Espacios: 4 |  |
| `view.explorer` | EXPLORER | EXPLORADOR |  |
| `view.nothing_built` | Nothing has been built yet. | Todavía no se ha compilado nada. |  |
| `view.outputs` | BUILD OUTPUTS | SALIDAS DE COMPILACIÓN |  |
| `view.run` | RUN AND BUILD | EJECUTAR Y COMPILAR |  |
| `view.search` | SEARCH | BUSCAR |  |
