# GhOGhNOOS translation review — Ελληνικά (el)

Status: machine-checked (placeholders, script, completeness); **native review pending**.
Rules: keep `{1}`, `{n}`... placeholders and «» marks; keep code words (fn, Int, print, run) in English.

## Compiler messages (205)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `asm.label` | internal error: undefined label | εσωτερικό σφάλμα: ακαθόριστη ετικέτα |  |
| `check.arg_type` | Argument {1} of «{2}» must be {3} but is {4} | Το όρισμα {1} της «{2}» πρέπει να είναι {3} αλλά είναι {4} |  |
| `check.argc` | Function «{1}»: expected arguments: {2}, given: {3} | Συνάρτηση «{1}»: αναμενόμενο πλήθος ορισμάτων: {2}, δόθηκαν: {3} |  |
| `check.assign_type` | Cannot store a {1} value in a {2} variable | Δεν είναι δυνατή η αποθήκευση τιμής {1} σε μεταβλητή {2} |  |
| `check.bad_target` | Invalid assignment target | Μη έγκυρος στόχος ανάθεσης |  |
| `check.binary_mismatch` | The operand types differ: {1} and {2} (there is no automatic conversion; use int() or float()) | Οι τύποι των τελεστέων διαφέρουν: {1} και {2} (δεν υπάρχει αυτόματη μετατροπή· χρησιμοποιήστε int() ή float()) |  |
| `check.break_outside` | break/continue are only allowed inside a loop | Τα break/continue επιτρέπονται μόνο μέσα σε βρόχο |  |
| `check.builtin_argc` | Built-in function «{1}»: expected arguments: {2}, given: {3} | Ενσωματωμένη συνάρτηση «{1}»: αναμενόμενο πλήθος ορισμάτων: {2}, δόθηκαν: {3} |  |
| `check.cannot_infer` | Type parameter «{1}» cannot be inferred from the arguments | Η παράμετρος τύπου «{1}» δεν μπορεί να συναχθεί από τα ορίσματα |  |
| `check.comparison` | comparison | σύγκριση |  |
| `check.cond_bool` | The condition must be Bool, not {1} | Η συνθήκη πρέπει να είναι Bool, όχι {1} |  |
| `check.decl_mismatch` | The declared type {1} does not match the value type {2} | Ο δηλωμένος τύπος {1} δεν ταιριάζει με τον τύπο της τιμής {2} |  |
| `check.dup_arg` | Argument «{1}» is repeated | Το όρισμα «{1}» επαναλαμβάνεται |  |
| `check.dup_field` | Field «{1}» is repeated | Το πεδίο «{1}» επαναλαμβάνεται |  |
| `check.dup_fn` | Function «{1}» is defined more than once | Η συνάρτηση «{1}» ορίζεται περισσότερες από μία φορές |  |
| `check.dup_global` | Global variable «{1}» is defined more than once | Η καθολική μεταβλητή «{1}» ορίζεται περισσότερες από μία φορές |  |
| `check.dup_param` | Parameter «{1}» is repeated | Η παράμετρος «{1}» επαναλαμβάνεται |  |
| `check.dup_type` | Type «{1}» is defined more than once | Ο τύπος «{1}» ορίζεται περισσότερες από μία φορές |  |
| `check.dup_variant` | Variant «{1}» is repeated | Η παραλλαγή «{1}» επαναλαμβάνεται |  |
| `check.empty_list` | An empty list has no type; write it, e.g. let xs: [Int] = [] | Μια κενή λίστα δεν έχει τύπο· γράψτε τον, π.χ. let xs: [Int] = [] |  |
| `check.empty_map` | An empty Map has no type; write it, e.g. {1} | Ένα κενό Map δεν έχει τύπο· γράψτε τον, π.χ. {1} |  |
| `check.float_arg` | float takes one Int/Float/Str argument | Η float δέχεται ένα όρισμα Int/Float/Str |  |
| `check.for_range` | The bounds of a for range must be Int | Τα όρια ενός εύρους for πρέπει να είναι Int |  |
| `check.for_type` | A for loop cannot iterate over type {1} | Ένας βρόχος for δεν μπορεί να διατρέξει τον τύπο {1} |  |
| `check.immutable` | Variable «{1}» is immutable; declare it with var | Η μεταβλητή «{1}» είναι αμετάβλητη· δηλώστε την με var |  |
| `check.impl_missing` | The «{1}» implementation for {2} is missing method «{3}» | Στην υλοποίηση του «{1}» για {2} λείπει η μέθοδος «{3}» |  |
| `check.impl_signature` | Method «{1}» in the «{2}» implementation does not match the trait signature | Η μέθοδος «{1}» στην υλοποίηση του «{2}» δεν ταιριάζει με την υπογραφή του trait |  |
| `check.index_type` | The index must be Int, not {1} | Ο δείκτης πρέπει να είναι Int, όχι {1} |  |
| `check.int_arg` | int takes one Int/Float/Bool/Str argument | Η int δέχεται ένα όρισμα Int/Float/Bool/Str |  |
| `check.lambda_type` | The type of parameter «{1}» is unknown; write it, e.g. (x: Int) => x | Ο τύπος της παραμέτρου «{1}» είναι άγνωστος· γράψτε τον, π.χ. (x: Int) => x |  |
| `check.len_arg` | len takes exactly one Str argument | Η len δέχεται ακριβώς ένα όρισμα Str |  |
| `check.loop_cond_bool` | The loop condition must be Bool, not {1} | Η συνθήκη του βρόχου πρέπει να είναι Bool, όχι {1} |  |
| `check.map_key` | A Map key must be Int, Str or Bool, not {1} | Το κλειδί ενός Map πρέπει να είναι Int, Str ή Bool, όχι {1} |  |
| `check.map_key_type` | The Map key must be {1}, not {2} | Το κλειδί του Map πρέπει να είναι {1}, όχι {2} |  |
| `check.match_missing` | match is not exhaustive; these variants are not covered: {1} | Το match δεν είναι πλήρες· δεν καλύπτονται οι παραλλαγές: {1} |  |
| `check.match_type` | match is not possible on type {1} | Το match δεν είναι δυνατό στον τύπο {1} |  |
| `check.match_wild` | match on {1} needs a _ arm | Το match σε {1} χρειάζεται κλάδο _ |  |
| `check.missing_return` | Function «{1}» must return a {2} value on every path | Η συνάρτηση «{1}» πρέπει να επιστρέφει τιμή {2} σε κάθε διαδρομή |  |
| `check.mixed_list` | List elements must have the same type: {1} and {2} | Τα στοιχεία της λίστας πρέπει να έχουν τον ίδιο τύπο: {1} και {2} |  |
| `check.need_var` | «{1}» can only be used on a mutable variable (var) | Το «{1}» χρησιμοποιείται μόνο σε μεταβλητή που αλλάζει (var) |  |
| `check.no_field` | Struct «{1}» has no field named «{2}» | Το struct «{1}» δεν έχει πεδίο με όνομα «{2}» |  |
| `check.no_fields` | Type {1} has no fields | Ο τύπος {1} δεν έχει πεδία |  |
| `check.no_method` | Type {1} has no method named «{2}» | Ο τύπος {1} δεν έχει μέθοδο με όνομα «{2}» |  |
| `check.no_variant` | Enum «{1}» has no variant named «{2}» | Το enum «{1}» δεν έχει παραλλαγή με όνομα «{2}» |  |
| `check.none_type` | The type of None is unknown; write it, e.g. {1} | Ο τύπος του None είναι άγνωστος· γράψτε τον, π.χ. {1} |  |
| `check.not_callable` | «{1}» is not a function and cannot be called | Το «{1}» δεν είναι συνάρτηση και δεν μπορεί να κληθεί |  |
| `check.not_impl` | Type {1} does not implement trait «{2}» | Ο τύπος {1} δεν υλοποιεί το trait «{2}» |  |
| `check.not_indexable` | Type {1} cannot be indexed | Ο τύπος {1} δεν υποστηρίζει δείκτες |  |
| `check.op_undefined` | Operator {1} is not defined for type {2} | Ο τελεστής {1} δεν ορίζεται για τον τύπο {2} |  |
| `check.pattern_type` | Pattern «{1}» does not fit type {2} | Το μοτίβο «{1}» δεν ταιριάζει στον τύπο {2} |  |
| `check.print_unit` | A Unit value cannot be printed | Μια τιμή Unit δεν μπορεί να εκτυπωθεί |  |
| `check.redeclare` | Variable «{1}» is already defined in this scope | Η μεταβλητή «{1}» έχει ήδη οριστεί σε αυτή την εμβέλεια |  |
| `check.reserved` | The name «{1}» is reserved for a built-in function | Το όνομα «{1}» είναι δεσμευμένο για ενσωματωμένη συνάρτηση |  |
| `check.result_type` | The full Result type is unknown; write it, e.g. {1} | Ο πλήρης τύπος του Result είναι άγνωστος· γράψτε τον, π.χ. {1} |  |
| `check.return_outside` | return is not allowed outside a function | Το return δεν επιτρέπεται εκτός συνάρτησης |  |
| `check.return_type` | The function must return {1} but returns {2} | Η συνάρτηση πρέπει να επιστρέφει {1} αλλά επιστρέφει {2} |  |
| `check.str_arg` | str takes exactly one non-Unit argument | Η str δέχεται ακριβώς ένα όρισμα (όχι Unit) |  |
| `check.try_ctx` | ? is only allowed inside a function that returns Option or Result | Το ? επιτρέπεται μόνο σε συνάρτηση που επιστρέφει Option ή Result |  |
| `check.try_err` | The error type of ? ({1}) does not match the function's error type ({2}) | Ο τύπος σφάλματος του ? ({1}) δεν ταιριάζει με τον τύπο σφάλματος της συνάρτησης ({2}) |  |
| `check.try_type` | ? cannot be used on type {1} | Το ? δεν μπορεί να χρησιμοποιηθεί στον τύπο {1} |  |
| `check.type_param_count` | Type «{1}»: expected type parameters: {2}, given: {3} | Τύπος «{1}»: αναμενόμενο πλήθος παραμέτρων τύπου: {2}, δόθηκαν: {3} |  |
| `check.unary_type` | The operator cannot be used on type {1} | Ο τελεστής δεν μπορεί να χρησιμοποιηθεί με τον τύπο {1} |  |
| `check.undefined_fn` | Function «{1}» is not defined | Η συνάρτηση «{1}» δεν έχει οριστεί |  |
| `check.undefined_var` | Variable «{1}» is not defined | Η μεταβλητή «{1}» δεν έχει οριστεί |  |
| `check.unit_var` | A Unit value cannot be stored in a variable | Μια τιμή Unit δεν μπορεί να αποθηκευτεί σε μεταβλητή |  |
| `check.unknown_trait` | Trait «{1}» is not defined | Το trait «{1}» δεν έχει οριστεί |  |
| `check.variant_arity` | Variant «{1}»: expected values: {2}, given: {3} | Παραλλαγή «{1}»: αναμενόμενο πλήθος τιμών: {2}, δόθηκαν: {3} |  |
| `err.prefix` | error [line {1}]: {2} | σφάλμα [γραμμή {1}]: {2} |  |
| `font.invalid` | Invalid font file | Μη έγκυρο αρχείο γραμματοσειράς |  |
| `font.missing_table` | The font has no {1} table | Η γραμματοσειρά δεν έχει πίνακα {1} |  |
| `font.no_cmap` | The font has no usable cmap | Η γραμματοσειρά δεν έχει χρησιμοποιήσιμο cmap |  |
| `font.read_failed` | Could not read font «{1}»: {2} | Δεν ήταν δυνατή η ανάγνωση της γραμματοσειράς «{1}»: {2} |  |
| `gen.bool_binary` | Bool binary operator | δυαδικός τελεστής Bool |  |
| `gen.break_outside` | break outside a loop | break εκτός βρόχου |  |
| `gen.builtin` | built-in function «{1}» (interpreter only for now) | ενσωματωμένη συνάρτηση «{1}» (προς το παρόν μόνο στον διερμηνέα) |  |
| `gen.continue_outside` | continue outside a loop | continue εκτός βρόχου |  |
| `gen.float_fn` | the float function | η συνάρτηση float |  |
| `gen.float_type` | the Float type | ο τύπος Float |  |
| `gen.fn_missing` | function not found | η συνάρτηση δεν βρέθηκε |  |
| `gen.globals` | global variables (interpreter only for now) | καθολικές μεταβλητές (προς το παρόν μόνο στον διερμηνέα) |  |
| `gen.int_binary` | Int binary operator | δυαδικός τελεστής Int |  |
| `gen.int_conv` | int() on Float and Str | int() σε Float και Str |  |
| `gen.internal` | Internal code generator error: {1} | Εσωτερικό σφάλμα της γεννήτριας κώδικα: {1} |  |
| `gen.len_non_str` | len on a non-Str value | len σε τιμή που δεν είναι Str |  |
| `gen.phase03` | struct, enum, match, lists and Map (interpreter only for now) | struct, enum, match, λίστες και Map (προς το παρόν μόνο στον διερμηνέα) |  |
| `gen.phase03b` | Option, Result, anonymous functions and \|> (interpreter only for now) | Option, Result, ανώνυμες συναρτήσεις και \|> (προς το παρόν μόνο στον διερμηνέα) |  |
| `gen.print_type` | printing this type | εκτύπωση αυτού του τύπου |  |
| `gen.rt_div0` | runtime error: division by zero | σφάλμα εκτέλεσης: διαίρεση με το μηδέν |  |
| `gen.rt_oom` | runtime error: out of heap memory | σφάλμα εκτέλεσης: εξαντλήθηκε η μνήμη heap |  |
| `gen.rt_overflow` | runtime error: integer overflow | σφάλμα εκτέλεσης: υπερχείλιση ακεραίου |  |
| `gen.str_order` | ordering comparison of strings | σύγκριση σειράς συμβολοσειρών |  |
| `gen.str_type` | str() on this type | str() σε αυτόν τον τύπο |  |
| `gen.unary` | unary operator | μοναδιαίος τελεστής |  |
| `gen.unit_op` | operator on Unit | τελεστής σε Unit |  |
| `gen.unsupported` | {1}: {2} is not supported by the native backend yet (use the run command) | {1}: το {2} δεν υποστηρίζεται ακόμη από το εγγενές backend (χρησιμοποιήστε την εντολή run) |  |
| `gen.unsupported_word` | unsupported | δεν υποστηρίζεται |  |
| `gen.var_missing` | variable not found | η μεταβλητή δεν βρέθηκε |  |
| `lex.bad_escape` | Unknown escape sequence: \{1} | Άγνωστη ακολουθία διαφυγής: \{1} |  |
| `lex.bad_float` | Invalid floating-point number | Μη έγκυρος αριθμός κινητής υποδιαστολής |  |
| `lex.bad_hex` | Invalid hexadecimal number | Μη έγκυρος δεκαεξαδικός αριθμός |  |
| `lex.bang` | '!' alone is not allowed; use not or != | Το '!' μόνο του δεν επιτρέπεται· χρησιμοποιήστε not ή != |  |
| `lex.dot` | A single '.' is not part of the language yet | Μια μεμονωμένη '.' δεν ανήκει ακόμη στη γλώσσα |  |
| `lex.extra_paren` | Unexpected closing parenthesis | Απρόσμενη δεξιά παρένθεση |  |
| `lex.indent` | Indentation does not match any outer level | Η εσοχή δεν ταιριάζει με κανένα εξωτερικό επίπεδο |  |
| `lex.int_too_big` | Integer literal is too large | Ο ακέραιος είναι πολύ μεγάλος |  |
| `lex.persian_digit` | Persian/Arabic digits are not allowed in code; use 0-9 (they are fine inside strings) | Τα περσικά/αραβικά ψηφία δεν επιτρέπονται στον κώδικα· χρησιμοποιήστε 0-9 (επιτρέπονται σε συμβολοσειρές) |  |
| `lex.persian_kw` | «{1}» is not a keyword; GhOGhNOOS code is written in English: use «{2}» | Το «{1}» δεν είναι λέξη-κλειδί· ο κώδικας GhOGhNOOS γράφεται στα αγγλικά: χρησιμοποιήστε «{2}» |  |
| `lex.tab` | Tabs are not allowed; use spaces | Τα tab δεν επιτρέπονται· χρησιμοποιήστε κενά |  |
| `lex.unclosed_paren` | Unclosed parenthesis | Παρένθεση που δεν κλείνει |  |
| `lex.unknown_char` | Unknown character: '{1}' | Άγνωστος χαρακτήρας: '{1}' |  |
| `lex.unterminated` | Unterminated string | Μη τερματισμένη συμβολοσειρά |  |
| `lib.not_impl` | Built-in function «{1}» is not implemented | Η ενσωματωμένη συνάρτηση «{1}» δεν έχει υλοποιηθεί |  |
| `lib.spawn_failed` | Running «{1}» failed: {2} | Η εκτέλεση του «{1}» απέτυχε: {2} |  |
| `lib.timeout` | The program was stopped after {1} ms (time limit reached) | Το πρόγραμμα σταμάτησε μετά από {1} ms (συμπληρώθηκε το χρονικό όριο) |  |
| `main.built` | Built: {1} ({2} bytes) | Δομήθηκε: {1} ({2} byte) |  |
| `main.module_missing` | Module «{1}» not found (file {2}) | Η μονάδα «{1}» δεν βρέθηκε (αρχείο {2}) |  |
| `main.module_stmt` | Module «{1}» may only contain declarations (fn, struct, enum, global, import) | Η μονάδα «{1}» μπορεί να περιέχει μόνο δηλώσεις (fn, struct, enum, global, import) |  |
| `main.no_file` | error: no file path was given | σφάλμα: δεν δόθηκε διαδρομή αρχείου |  |
| `main.ok` | OK: no errors found | OK: δεν βρέθηκαν σφάλματα |  |
| `main.options` | Options: | Επιλογές: |  |
| `main.perm_read` | Reading the permissions failed: {1} | Η ανάγνωση των δικαιωμάτων απέτυχε: {1} |  |
| `main.perm_set` | Setting the execute permission failed: {1} | Ο ορισμός του δικαιώματος εκτέλεσης απέτυχε: {1} |  |
| `main.read_failed` | Cannot read file «{1}»: {2} | Δεν είναι δυνατή η ανάγνωση του αρχείου «{1}»: {2} |  |
| `main.thread` | Could not create a thread | Δεν ήταν δυνατή η δημιουργία νήματος |  |
| `main.u_ast` | show the syntax tree | εμφάνιση του συντακτικού δέντρου |  |
| `main.u_build` | build a native executable (Linux x86-64) | δόμηση εγγενούς εκτελέσιμου (Linux x86-64) |  |
| `main.u_builtins` | list the built-in functions | λίστα των ενσωματωμένων συναρτήσεων |  |
| `main.u_check` | check syntax and types only | έλεγχος μόνο σύνταξης και τύπων |  |
| `main.u_diag` | print errors as error:LINE: message (for tools and the IDE) | εμφάνιση σφαλμάτων ως error:LINE: μήνυμα (για εργαλεία και το IDE) |  |
| `main.u_lang` | message language: one of 30 language codes (default: QQ_LANG or fa) | γλώσσα μηνυμάτων: ένας από τους 30 κωδικούς γλώσσας (προεπιλογή: QQ_LANG ή fa) |  |
| `main.u_run` | type-check and run with the interpreter | έλεγχος τύπων και εκτέλεση με τον διερμηνέα |  |
| `main.u_tokens` | show the tokens | εμφάνιση των διακριτικών |  |
| `main.u_version` | show the version | εμφάνιση της έκδοσης |  |
| `main.unknown_cmd` | Unknown command: {1} | Άγνωστη εντολή: {1} |  |
| `main.unknown_lang` | Language «{1}» is not supported; languages: {2} | Η γλώσσα «{1}» δεν υποστηρίζεται· γλώσσες: {2} |  |
| `main.usage` | Usage: | Χρήση: |  |
| `main.write_failed` | Writing «{1}» failed: {2} | Η εγγραφή του «{1}» απέτυχε: {2} |  |
| `parse.bad_expr` | error [line {1}]: invalid expression: {2} | σφάλμα [γραμμή {1}]: μη έγκυρη έκφραση: {2} |  |
| `parse.colon_after_param` | ':' after the parameter name | ':' μετά το όνομα της παραμέτρου |  |
| `parse.end_of_line` | end of line | τέλος γραμμής |  |
| `parse.enum_name` | an enum name | όνομα enum |  |
| `parse.expected` | Expected {1} but found {2} | Αναμενόταν {1} αλλά βρέθηκε {2} |  |
| `parse.field_name` | a field name | όνομα πεδίου |  |
| `parse.fn_name` | a function name | όνομα συνάρτησης |  |
| `parse.global_name` | a global variable name | όνομα καθολικής μεταβλητής |  |
| `parse.indent` | an indented block | μπλοκ με εσοχή |  |
| `parse.loop_var` | a loop variable name | όνομα μεταβλητής βρόχου |  |
| `parse.member_name` | a method or field name | όνομα μεθόδου ή πεδίου |  |
| `parse.module_name` | a module name | όνομα μονάδας |  |
| `parse.newline_after_colon` | a new line after ':' | νέα γραμμή μετά το ':' |  |
| `parse.param_name` | a parameter name | όνομα παραμέτρου |  |
| `parse.pattern` | a pattern | μοτίβο |  |
| `parse.pipe_rhs` | The right side of \|> must be a function call | Η δεξιά πλευρά του \|> πρέπει να είναι κλήση συνάρτησης |  |
| `parse.struct_name` | a struct name | όνομα struct |  |
| `parse.trait_name` | a trait name | όνομα trait |  |
| `parse.type_name` | a type name | όνομα τύπου |  |
| `parse.type_param_name` | a type parameter name | όνομα παραμέτρου τύπου |  |
| `parse.unknown_type` | Type «{1}» does not exist (Int, Float, Bool, Str, Unit) | Ο τύπος «{1}» δεν υπάρχει (Int, Float, Bool, Str, Unit) |  |
| `parse.var_name` | a variable name | όνομα μεταβλητής |  |
| `parse.variant_name` | a variant name | όνομα παραλλαγής |  |
| `plat.closed` | The display connection was closed | Η σύνδεση με την οθόνη έκλεισε |  |
| `plat.connect_failed` | Connecting to display {1} failed: {2} | Η σύνδεση με την οθόνη {1} απέτυχε: {2} |  |
| `plat.no_canvas` | No window or canvas is open yet (call win_open or canvas_open first) | Δεν έχει ανοίξει ακόμη παράθυρο ή καμβάς (καλέστε πρώτα win_open ή canvas_open) |  |
| `plat.no_display` | The DISPLAY variable is not set | Η μεταβλητή DISPLAY δεν έχει οριστεί |  |
| `plat.no_window` | The window is not open | Το παράθυρο δεν είναι ανοιχτό |  |
| `plat.refused` | The display refused the connection: {1} | Η οθόνη απέρριψε τη σύνδεση: {1} |  |
| `plat.send_failed` | Sending to the display failed: {1} | Η αποστολή στην οθόνη απέτυχε: {1} |  |
| `plat.window_fallback` | warning: could not open a window ({1}); continuing with an off-screen canvas | προειδοποίηση: δεν ήταν δυνατό να ανοίξει παράθυρο ({1})· συνέχεια με καμβά εκτός οθόνης |  |
| `plat.x11_error` | X11 error code {1} | Κωδικός σφάλματος X11 {1} |  |
| `png.bad_chunk` | Truncated PNG chunk | Περικομμένο τμήμα PNG |  |
| `png.bad_color` | Unknown PNG color type | Άγνωστος τύπος χρώματος PNG |  |
| `png.bad_data` | Invalid PNG data | Μη έγκυρα δεδομένα PNG |  |
| `png.bad_filter` | Invalid PNG filter | Μη έγκυρο φίλτρο PNG |  |
| `png.not_png` | Not a PNG file | Δεν είναι αρχείο PNG |  |
| `png.only_8bit` | Only 8-bit non-interlaced PNG is supported | Υποστηρίζεται μόνο PNG 8 bit χωρίς πλεγμάτωση |  |
| `png.short` | Image data is too short | Τα δεδομένα εικόνας είναι πολύ σύντομα |  |
| `rt.bad_conv` | invalid conversion | μη έγκυρη μετατροπή |  |
| `rt.bad_op` | invalid operator (internal error) | μη έγκυρος τελεστής (εσωτερικό σφάλμα) |  |
| `rt.bad_types` | incompatible types (internal error) | ασύμβατοι τύποι (εσωτερικό σφάλμα) |  |
| `rt.bad_unary` | invalid unary operator (internal error) | μη έγκυρος μοναδιαίος τελεστής (εσωτερικό σφάλμα) |  |
| `rt.div0` | division by zero | διαίρεση με το μηδέν |  |
| `rt.expect_bool` | internal error: expected Bool | εσωτερικό σφάλμα: αναμενόταν Bool |  |
| `rt.expect_int` | internal error: expected Int | εσωτερικό σφάλμα: αναμενόταν Int |  |
| `rt.index` | Index {1} is out of range (length {2}) | Ο δείκτης {1} είναι εκτός ορίων (μήκος {2}) |  |
| `rt.len_str` | len only works on Str | η len λειτουργεί μόνο σε Str |  |
| `rt.no_key` | Key {1} is not in the Map | Το κλειδί {1} δεν υπάρχει στο Map |  |
| `rt.overflow` | integer overflow | υπερχείλιση ακεραίου |  |
| `rt.pop_empty` | pop is not possible on an empty list | Το pop δεν είναι δυνατό σε κενή λίστα |  |
| `rt.prefix` | runtime error [line {1}]: {2} | σφάλμα εκτέλεσης [γραμμή {1}]: {2} |  |
| `rt.rem0` | remainder of division by zero | υπόλοιπο διαίρεσης με το μηδέν |  |
| `rt.stack` | Recursion is too deep (stack overflow) | Η αναδρομή είναι πολύ βαθιά (υπερχείλιση στοίβας) |  |
| `rt.str_to_float` | The string cannot be converted to Float | Η συμβολοσειρά δεν μπορεί να μετατραπεί σε Float |  |
| `rt.str_to_int` | The string cannot be converted to Int | Η συμβολοσειρά δεν μπορεί να μετατραπεί σε Int |  |
| `rt.undefined_fn` | undefined function | ακαθόριστη συνάρτηση |  |
| `rt.undefined_var` | undefined variable | ακαθόριστη μεταβλητή |  |
| `rt.unwrap_err` | unwrap on Err: {1} | unwrap σε Err: {1} |  |
| `rt.unwrap_none` | unwrap is not possible on None | Το unwrap δεν είναι δυνατό σε None |  |
| `zlib.bad_block` | Invalid block type | Μη έγκυρος τύπος μπλοκ |  |
| `zlib.bad_distance` | Invalid distance | Μη έγκυρη απόσταση |  |
| `zlib.bad_huffman` | Invalid Huffman code | Μη έγκυρος κώδικας Huffman |  |
| `zlib.bad_length` | Invalid length | Μη έγκυρο μήκος |  |
| `zlib.distance_far` | Distance points before the start of the data | Η απόσταση δείχνει πριν από την αρχή των δεδομένων |  |
| `zlib.repeat` | Repeat code without a previous length | Κώδικας επανάληψης χωρίς προηγούμενο μήκος |  |
| `zlib.stored_short` | Truncated stored block | Περικομμένο αποθηκευμένο μπλοκ |  |
| `zlib.truncated` | Compressed data is truncated | Τα συμπιεσμένα δεδομένα είναι περικομμένα |  |

## IDE interface (104)

| key | English | translation | reviewer: ok / fix |
|---|---|---|---|
| `app.title` | GhOGhNOOS Compiler | Μεταγλωττιστής GhOGhNOOS |  |
| `cmd.about` | About | Πληροφορίες |  |
| `cmd.ast` | Show Syntax Tree | Εμφάνιση συντακτικού δέντρου |  |
| `cmd.build` | Build Native Executable | Δόμηση εγγενούς εκτελέσιμου |  |
| `cmd.change_language` | Change Display Language | Αλλαγή γλώσσας εμφάνισης |  |
| `cmd.clear_terminal` | Clear Terminal | Εκκαθάριση τερματικού |  |
| `cmd.close_editor` | Close Editor | Κλείσιμο επεξεργαστή |  |
| `cmd.command_palette` | Command Palette... | Παλέτα εντολών... |  |
| `cmd.compile` | Compile | Μεταγλώττιση |  |
| `cmd.copy` | Copy | Αντιγραφή |  |
| `cmd.cut` | Cut | Αποκοπή |  |
| `cmd.delete_line` | Delete Line | Διαγραφή γραμμής |  |
| `cmd.exit` | Exit | Έξοδος |  |
| `cmd.explorer` | Explorer | Εξερεύνηση |  |
| `cmd.find` | Find | Εύρεση |  |
| `cmd.go_to_line` | Go to Line... | Μετάβαση σε γραμμή... |  |
| `cmd.install_extension` | Install VS Code Extension | Εγκατάσταση επέκτασης VS Code |  |
| `cmd.language_guide` | Language Guide | Οδηγός γλώσσας |  |
| `cmd.maximize` | Maximize Window | Μεγιστοποίηση παραθύρου |  |
| `cmd.move_line_down` | Move Line Down | Μετακίνηση γραμμής κάτω |  |
| `cmd.move_line_up` | Move Line Up | Μετακίνηση γραμμής πάνω |  |
| `cmd.new_file` | New File | Νέο αρχείο |  |
| `cmd.new_terminal` | New Terminal | Νέο τερματικό |  |
| `cmd.open_folder` | Open Folder... | Άνοιγμα φακέλου... |  |
| `cmd.paste` | Paste | Επικόλληση |  |
| `cmd.quick_open` | Go to File... | Μετάβαση σε αρχείο... |  |
| `cmd.redo` | Redo | Επανάληψη |  |
| `cmd.replace` | Replace | Αντικατάσταση |  |
| `cmd.reset_zoom` | Reset Zoom | Επαναφορά ζουμ |  |
| `cmd.run` | Run Program | Εκτέλεση προγράμματος |  |
| `cmd.run_view` | Run and Build | Εκτέλεση και δόμηση |  |
| `cmd.samples` | Sample Code | Δείγμα κώδικα |  |
| `cmd.save` | Save | Αποθήκευση |  |
| `cmd.save_all` | Save All | Αποθήκευση όλων |  |
| `cmd.search` | Search | Αναζήτηση |  |
| `cmd.select_all` | Select All | Επιλογή όλων |  |
| `cmd.settings` | Open Settings File | Άνοιγμα αρχείου ρυθμίσεων |  |
| `cmd.toggle_comment` | Toggle Line Comment | Εναλλαγή σχολίου γραμμής |  |
| `cmd.toggle_minimap` | Toggle Minimap | Εναλλαγή μικροχάρτη |  |
| `cmd.toggle_panel` | Toggle Panel | Εναλλαγή πίνακα |  |
| `cmd.toggle_sidebar` | Toggle Primary Side Bar | Εναλλαγή κύριας πλευρικής γραμμής |  |
| `cmd.tokens` | Show Tokens | Εμφάνιση διακριτικών |  |
| `cmd.undo` | Undo | Αναίρεση |  |
| `cmd.zoom_in` | Zoom In | Μεγέθυνση |  |
| `cmd.zoom_out` | Zoom Out | Σμίκρυνση |  |
| `editor.empty` | Open a file from the Explorer or press Ctrl+N to create one. | Ανοίξτε ένα αρχείο από την εξερεύνηση ή πατήστε Ctrl+N για νέο. |  |
| `explorer.collapse` | Collapse Folders in Explorer | Σύμπτυξη φακέλων στην εξερεύνηση |  |
| `explorer.refresh` | Refresh Explorer | Ανανέωση εξερεύνησης |  |
| `ext.description` | GhOGhNOOS language support: syntax highlighting, snippets, brackets and file icons. | Υποστήριξη γλώσσας GhOGhNOOS: επισήμανση σύνταξης, αποσπάσματα, αγκύλες και εικονίδια αρχείων. |  |
| `find.none` | No results | Κανένα αποτέλεσμα |  |
| `find.of` | {i} of {n} | {i} από {n} |  |
| `find.placeholder` | Find | Εύρεση |  |
| `find.replace_placeholder` | Replace | Αντικατάσταση |  |
| `folder.placeholder` | Type a folder path and press Enter. | Πληκτρολογήστε διαδρομή φακέλου και πατήστε Enter. |  |
| `goto.placeholder` | Type a line number between 1 and {n}. | Πληκτρολογήστε αριθμό γραμμής από 1 έως {n}. |  |
| `lang.placeholder` | Select Display Language | Επιλογή γλώσσας εμφάνισης |  |
| `menu.edit` | Edit | Επεξεργασία |  |
| `menu.file` | File | Αρχείο |  |
| `menu.go` | Go | Μετάβαση |  |
| `menu.help` | Help | Βοήθεια |  |
| `menu.run` | Run | Εκτέλεση |  |
| `menu.selection` | Selection | Επιλογή |  |
| `menu.terminal` | Terminal | Τερματικό |  |
| `menu.view` | View | Προβολή |  |
| `msg.about` | GhOGhNOOS is a programming language. This IDE is written entirely in GhOGhNOOS. | Η GhOGhNOOS είναι γλώσσα προγραμματισμού. Αυτό το IDE είναι γραμμένο εξ ολοκλήρου σε GhOGhNOOS. |  |
| `msg.build_ok` | Executable created: {f} | Δημιουργήθηκε εκτελέσιμο: {f} |  |
| `msg.building` | Building native executable {f}... | Δόμηση εγγενούς εκτελέσιμου {f}... |  |
| `msg.compile_ok` | Compilation finished successfully. | Η μεταγλώττιση ολοκληρώθηκε με επιτυχία. |  |
| `msg.compiling` | Compiling {f}... | Μεταγλώττιση {f}... |  |
| `msg.created` | Created {f} | Δημιουργήθηκε το {f} |  |
| `msg.debug` | Debug ({m}): | Αποσφαλμάτωση ({m}): |  |
| `msg.done` | Done. | Ολοκληρώθηκε. |  |
| `msg.ext_fail` | Installing the VS Code extension failed. | Η εγκατάσταση της επέκτασης VS Code απέτυχε. |  |
| `msg.ext_ok` | VS Code extension installed in {p}. Reload VS Code to use it. | Η επέκταση VS Code εγκαταστάθηκε στο {p}. Φορτώστε ξανά το VS Code. |  |
| `msg.folder_missing` | Folder not found: {f} | Ο φάκελος δεν βρέθηκε: {f} |  |
| `msg.language` | Display language: {l} | Γλώσσα εμφάνισης: {l} |  |
| `msg.open_qq` | Open a .gh file first. | Ανοίξτε πρώτα ένα αρχείο .gh. |  |
| `msg.ready` | GhOGhNOOS IDE is ready. | Το IDE GhOGhNOOS είναι έτοιμο. |  |
| `msg.run_ok` | Program finished successfully. | Το πρόγραμμα ολοκληρώθηκε με επιτυχία. |  |
| `msg.running` | Running {f}: | Εκτέλεση {f}: |  |
| `msg.save_failed` | Could not save {f} | Δεν ήταν δυνατή η αποθήκευση του {f} |  |
| `msg.saved` | Saved {f} | Αποθηκεύτηκε το {f} |  |
| `msg.terminal` | Commands run in the project folder (10 second limit). | Οι εντολές εκτελούνται στον φάκελο του έργου (όριο 10 δευτερολέπτων). |  |
| `msg.timeout` | Programs stop automatically after 10 seconds. | Τα προγράμματα σταματούν αυτόματα μετά από 10 δευτερόλεπτα. |  |
| `palette.placeholder` | Type the name of a command to run. | Πληκτρολογήστε το όνομα μιας εντολής. |  |
| `panel.close` | Close Panel | Κλείσιμο πίνακα |  |
| `panel.messages` | MESSAGES | ΜΗΝΥΜΑΤΑ |  |
| `panel.output` | OUTPUT | ΕΞΟΔΟΣ |  |
| `panel.problems` | PROBLEMS | ΠΡΟΒΛΗΜΑΤΑ |  |
| `panel.terminal` | TERMINAL | ΤΕΡΜΑΤΙΚΟ |  |
| `problems.none` | No problems have been detected in the workspace. | Δεν εντοπίστηκαν προβλήματα στον χώρο εργασίας. |  |
| `quickopen.placeholder` | Search files by name | Αναζήτηση αρχείων κατά όνομα |  |
| `search.none` | No results found. | Δεν βρέθηκαν αποτελέσματα. |  |
| `search.placeholder` | Search | Αναζήτηση |  |
| `search.results` | Results: {n} (files: {f}) | Αποτελέσματα: {n} (αρχεία: {f}) |  |
| `status.errors` | Errors in program | Σφάλματα στο πρόγραμμα |  |
| `status.ln_col` | Ln {l}, Col {c} | Γρ. {l}, Στ. {c} |  |
| `status.ready` | Ready | Έτοιμο |  |
| `status.spaces` | Spaces: 4 | Κενά: 4 |  |
| `view.explorer` | EXPLORER | ΕΞΕΡΕΥΝΗΣΗ |  |
| `view.nothing_built` | Nothing has been built yet. | Δεν έχει δομηθεί τίποτα ακόμη. |  |
| `view.outputs` | BUILD OUTPUTS | ΑΠΟΤΕΛΕΣΜΑΤΑ ΔΟΜΗΣΗΣ |  |
| `view.run` | RUN AND BUILD | ΕΚΤΕΛΕΣΗ ΚΑΙ ΔΟΜΗΣΗ |  |
| `view.search` | SEARCH | ΑΝΑΖΗΤΗΣΗ |  |
