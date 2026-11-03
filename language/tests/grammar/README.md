# نمونه‌های هدف زبان

این برنامه‌ها ویژگی‌های **طراحی‌شده** را نشان می‌دهند. هر وقت ویژگی‌های یک نمونه پیاده شد، به `language/tests/ok/` (با نام `grammar_…` و
فایل `.out`، برابر در مفسر و کد بومی) منتقل می‌شود. هدف: ۴۰ نمونه (G222). نحو همه با تصمیم‌های امروز یکی شد (D-078).

| فایل | ویژگی‌هایی که لازم دارد | شناسه در CHECKLIST | وضعیت |
|---|---|---|---|
| 01_hello | درون‌یابی `\{}` | — | ✓ اجرا می‌شود → `tests/ok/grammar_01_hello.qq` (T00) |
| 02_struct_impl | `sqrt` در کتابخانه‌ی ریاضی | G804 | منتظر |
| 03_enum_match | enum، match | — | ✓ → `tests/ok/grammar_03_enum_match.qq` (T00) |
| 04_trait_generic | trait، impl روی Int، generic با محدودیت | — | ✓ → `tests/ok/grammar_04_trait_generic.qq` (T00) |
| 05_result | `Result`، `?` | — | ✓ → `tests/ok/grammar_05_result.qq` (T00) |
| 06_ownership | پارامتر `sink` و خطای استفاده پس از انتقال | G304، G302 | منتظر |
| 07_closures | lambda، `filter`/`map` | — | ✓ → `tests/ok/grammar_07_closures.qq` (T00) |
| 08_comptime | `comptime fn`، `const` | G205، G701 | منتظر |
| 09_unsafe_ffi | `extern`، اشاره‌گر خام، `unsafe`، اعداد اندازه‌دار، `@export` | G401، G404، G202، G213 | منتظر |
| 10_concurrency | `spawn`، `Channel` | G601، G602 | منتظر |
| 11_gpu_kernel | `@gpu`، `Tensor[f32, N]`، پارامتر `inout` | G213، G702، G1602، G304، G1501 | منتظر |
| 12_web_server | `import … as`، `async`/`await`، `qq.net.http` | G211، G606، G110 | منتظر |
| 13_persian_strings | `sqrt` در کتابخانه‌ی ریاضی | G804 | منتظر |
