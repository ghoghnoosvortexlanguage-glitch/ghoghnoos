# قابلیت همه‌ی زبان‌ها در ققنوس — بدون کپی (R-086، D-033)

خواسته‌ی صاحب پروژه (2026-11-01): «ققنوس یک زبان **جدید** است که **قابلیت‌های** همه‌ی زبان‌های برنامه‌نویسی دنیا را دارد، نه کپی آن‌ها».

**قاعده:** از هر زبان فقط «چه کاری ممکن می‌کند» برداشته می‌شود. نحو، کلمه‌ی کلیدی، کتابخانه و کدِ آن زبان برداشته نمی‌شود. هر قابلیت
**یک بار** و در یک طراحی یکپارچه پیاده می‌شود (نحو تورفتگی‌محور و انگلیسی ققنوس، D-037). اگر چند زبان یک قابلیت را می‌دهند، یک ردیف کافی است.
شماره‌ی «محور» به `docs/CAPABILITY_MATRIX.md` اشاره می‌کند. وضعیت: ✓ پیاده، ◐ جزئی، ○ برنامه.

## ۱. زبان‌های عمومی (Python، Java، JavaScript، TypeScript، C، C++، C#، Go، Rust، Swift، Kotlin، PHP، Ruby، Dart، Objective-C، Scala، Perl، Lua، R، Julia، MATLAB، Visual Basic، Delphi، Groovy، Elixir، Erlang، Clojure، F#، OCaml، Haskell)
| قابلیت | از کجا آمده (فقط ایده) | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| خوانایی و شروع سریع، اسکریپت بدون تشریفات | Python، Ruby، Lua | دستور سطح بالا در فایل، تورفتگی، `ghoghnoos run` | 46 | ✓ |
| نوع ایستا با استنتاج محلی | Kotlin، Swift، Go، TypeScript | `let x = 5`؛ نوع تابع صریح | 1 | ✓ |
| ایمنی null | Kotlin، Swift، Rust | null وجود ندارد؛ `Option[T]` | 2 | ○ |
| ساختار داده‌ی نام‌دار | C، Go، Swift | `struct` با فیلد نوع‌دار، سازنده‌ی نام‌دار `Point(x: 1, y: 2)` | 8 | ◐ فاز ۰۳ |
| نوع جبری و تطبیق الگو | Haskell، OCaml، F#، Rust، Scala، Elixir | `enum` با داده + `match` با بررسی کامل بودن | 2 | ◐ فاز ۰۳ |
| مجموعه‌ها (لیست، نگاشت) | Python، Java، Go | `[T]` و `Map[K, V]` با متد (`push`، `has`، `keys`) | 19 | ◐ فاز ۰۳ |
| ژنریک و رابط | Java، C#، Rust، Swift، Haskell | پارامتر نوع `[T]` و `trait` بدون وراثت پیاده‌سازی | 3، 8 | ○ |
| مالکیت و حافظه‌ی امن بدون GC | Rust، Swift (ARC) | مالکیت پیش‌فرض، arena، `Gc[T]` اختیاری | 6 | ○ |
| همروندی سبک | Go (goroutine)، Erlang (actor)، Kotlin (coroutine) | `spawn`، `Channel`، `qq.actor` با ناظر | 14، 15، 16 | ○ |
| عملیات ماتریسی و علمی | Julia، MATLAB، R | `Tensor[T, ...]`، عملگر عنصری، broadcasting | 19، 11 | ○ |
| تحمل خطا و راه‌اندازی دوباره | Erlang، Elixir | درخت ناظر در `qq.actor`، hot reload در توسعه | 16، 55 | ○ |
| فرابرنامه‌نویسی | Lisp، Clojure، Julia، Scala، Rust | `comptime` و ماکروی نحوی بهداشتی | 10 | ○ |
| توزیع چندگانه | Julia | توزیع روی `trait` (بدون سربارگذاری مبهم) | 3 | ○ |
| رابط گرافیکی سریع | Delphi، Visual Basic | `qq.ui` (پنجره، رسم، رویداد) | 60 | ◐ (اولیه‌ها ✓) |

## ۲. وب (HTML، CSS، JavaScript، TypeScript، PHP، WebAssembly، Elm، CoffeeScript، Reason، PureScript، Crystal، Hack، QML)
| قابلیت | ایده از | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| اجرا در مرورگر | JavaScript، WebAssembly | backend وب‌اسمبلی + پیوند DOM | 35 | ○ |
| ساختار و ظاهر صفحه | HTML، CSS، Sass، Less، Tailwind، Bootstrap | DSL نوع‌دار HTML/CSS در خود ققنوس، توکن‌های طراحی (نه کلاس‌های آماده‌ی فریم‌ورک دیگر) | 49 | ○ |
| معماری بدون خطای زمان اجرا | Elm | وضعیت + پیام + view در `qq.ui`؛ بدون null و استثنا | 60 | ○ |
| سرور وب | PHP، Hack، Crystal | `qq.http` (فاز ۱۴) | 14 | ○ |
| رابط اعلانی | QML، Elm | درخت رابط اعلانی در `qq.ui` | 60 | ○ |

## ۳. هوش مصنوعی و یادگیری ماشین (Python، R، Julia، Lisp، Prolog، Mojo، MATLAB، Wolfram، Chapel، Haskell، Futhark، Halide، Triton، CUDA، OpenCL، SYCL، Taichi، JAX، XLA)
| قابلیت | ایده از | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| تنسور با شکل در نوع | Mojo، Julia، JAX | `Tensor[f32, B, N]`، خطای شکل در زمان کامپایل | 11، 19 | ○ |
| مشتق خودکار | JAX | `grad(f)` با comptime روی AST | 64 | ○ |
| کرنل GPU از همان زبان | CUDA، Triton، OpenCL، SYCL، Taichi | `@gpu fn` و تولید SPIR-V/PTX (فاز ۱۰ و ۱۱) | 17، 39 | ○ |
| جداسازی الگوریتم از زمان‌بندی | Halide | `@schedule` برای کرنل‌ها | 17 | ○ |
| منطق و استنتاج | Prolog، Lisp | `qq.logic` (یکسان‌سازی، backtracking) | 25 | ○ |
| ریاضی نمادین | Wolfram، Mathematica، Maple | `qq.symbolic` (عبارت، ساده‌سازی، مشتق) | 64 | ○ |

## ۴. سیستم و سخت‌افزار (Assembly، C، C++، Rust، Zig، D، Ada، Fortran، V، Nim، Odin، Carbon، Verilog، VHDL، SystemVerilog، Chisel، Bluespec، SystemC، OpenCL C، CUDA C++)
| قابلیت | ایده از | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| کد بومی بدون runtime | C، Zig، Odin | backend x86-64 خودمان؛ ARM64 بعد | 34، 28 | ◐ (x86-64 ✓) |
| کنترل چیدمان و حافظه | C، Zig | `@repr`، `unsafe`، `Allocator` | 26، 29 | ○ |
| اجرای کد در زمان کامپایل | Zig، D، Nim | `comptime` | 10 | ○ |
| درستی اثبات‌پذیر | Ada/SPARK | `requires`/`ensures` و بررسی SMT | 12 | ○ |
| محاسبات عددی سریع | Fortran | آرایه‌ی پیوسته، SIMD | 19، 17 | ○ |
| توصیف سخت‌افزار | Verilog، VHDL، Chisel، Bluespec | زیرمجموعه‌ی `@hardware` که Verilog تولید می‌کند | 41 | ○ تحقیقاتی |

## ۵. موبایل (Kotlin، Java، Swift، Objective-C، Dart، QML، XAML، Xamarin)
| قابلیت | ایده از | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| یک کد برای چند سکو | Dart (Flutter)، Xamarin | `qq.ui` با backend Android/iOS (فاز ۱۶) | 37، 60 | ○ |
| همکاری با API سکو | Kotlin، Swift | FFI با JNI و Objective-C | 30 | ○ |

## ۶. پایگاه داده و پرس‌وجو (SQL، PL/SQL، T-SQL، PL/pgSQL، GraphQL، SPARQL، Cypher، Gremlin، XQuery، Datalog، LINQ، HiveQL، KQL، Flux، PartiQL، PromQL، InfluxQL، CQL، N1QL، DMX، DAX، MDX، Pig Latin)
| قابلیت | ایده از | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| پرس‌وجوی نوع‌دار روی داده | LINQ، SQL | `from x in xs where ... select ...` بررسی‌شده در زمان کامپایل، ترجمه به SQL هدف | 24 | ○ |
| پرس‌وجوی گراف | Cypher، Gremlin، SPARQL | الگوی گراف در همان DSL | 24 | ○ |
| قاعده و بازگشت | Datalog | `qq.logic` | 25 | ○ |
| سری زمانی | Flux، PromQL، KQL | پنجره و تجمیع در `qq.data` | 20 | ○ |

## ۷. اسکریپت و خودکارسازی (Bash، PowerShell، Zsh، Fish، Batch، Perl، Tcl، AWK، Sed، AutoHotkey، AutoIt، AppleScript، VBScript)
| قابلیت | ایده از | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| اجرای برنامه و لوله | Bash، PowerShell | `run_cmd` (✓)، بعداً `qq.process` با لوله‌ی نوع‌دار | 46 | ◐ |
| پردازش متن خط‌به‌خط | AWK، Sed، Perl | توابع رشته (✓)، regex بعداً | 21 | ◐ |
| شیء در لوله | PowerShell | لوله‌ی ساختارمند در `qq.process` | 46 | ○ |
| خودکارسازی رابط کاربری | AutoHotkey، AutoIt، AppleScript | `qq.automation` (کلید، موس، پنجره) | 46 | ○ |

## ۸. علمی و مهندسی (Fortran، MATLAB، Julia، R، Wolfram، Maple، Mathematica، SAS، Stata، Octave، LabVIEW، Modelica، Simulink، SPICE)
| قابلیت | ایده از | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| ماتریس و جبر خطی | MATLAB، Octave | `Tensor` و `qq.linalg` | 19 | ○ |
| آمار و دیتافریم | R، SAS، Stata | `qq.data` | 20 | ○ |
| مدل‌سازی معادله‌ای (غیرعلّی) | Modelica، Simulink، SPICE | `qq.sim` با معادله‌های اعلانی و حل‌کننده | 61 | ○ |
| برنامه‌نویسی جریان داده‌ی دیداری | LabVIEW | ویرایشگر بلوکی که `.qq` تولید می‌کند | 48، 18 | ○ |
| واحد فیزیکی در نوع | F#، Modelica | `Float[m/s]` و بررسی ابعاد | 22 | ○ |

## ۹. تابعی (Haskell، Lisp، Scheme، Common Lisp، Clojure، F#، OCaml، Elixir، Erlang، Elm، PureScript، Idris، Agda، Coq، Lean، Gleam، Racket، Standard ML)
| قابلیت | ایده از | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| تابع درجه‌یک و بستار | همه | `fn (x: Int) -> Int: ...` به‌عنوان مقدار | 4 | ○ |
| تغییرناپذیری پیش‌فرض | Clojure، Haskell، Elm | `let` ناپذیر، `var` صریح | 5 | ✓ |
| لوله‌ی داده | F#، Elixir | `x |> f |> g` | 4 | ○ |
| تنبلی اختیاری | Haskell | `Lazy[T]` و iterator | 9 | ○ |
| نوع وابسته و اثبات | Idris، Agda، Coq، Lean | قرارداد سبک (12)؛ دستیار اثبات کامل خارج از برنامه | 12، 13 | ○ / ✕ |

## ۱۰. تاریخی (COBOL، FORTRAN، ALGOL، BASIC، Pascal، Ada، PL/I، Smalltalk، Simula، APL، Logo، SNOBOL، BCPL، B، Modula-2، Oberon، Forth)
| قابلیت | ایده از | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| دهدهی دقیق مالی | COBOL، PL/I | `Decimal` | 22 | ○ |
| ماژول با رابط صریح | Modula-2، Oberon، Ada | ماژول = فایل، `pub` صریح | 10 | ○ |
| همه‌چیز پیام است، محیط زنده | Smalltalk | REPL و بارگذاری داغ در توسعه | 43، 55 | ○ |
| آرایه‌ی فشرده و عملگر برداری | APL | عملگرهای عنصری روی `Tensor` | 19 | ○ |
| آموزش کودکان با رسم | Logo | `qq.ui` (✓) + حالت آموزشی | 48 | ◐ |
| پشته‌ای و بسیار کوچک | Forth | هدف `freestanding` برای سخت‌افزار خام | 28 | ○ |
| تطبیق الگوی متن | SNOBOL | الگوهای ترکیبی در `qq.text` | 21 | ○ |

## ۱۱. بازی و گرافیک (C#، C++، GDScript، Lua، GML، AngelScript، HLSL، GLSL، Metal، ShaderLab، WGSL، OpenCL، CUDA)
| قابلیت | ایده از | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| شیدر از همان زبان | HLSL، GLSL، Metal، WGSL | `@gpu` و تولید SPIR-V/WGSL/MSL | 39 | ○ |
| اسکریپت بازی و بارگذاری داغ | GDScript، Lua، AngelScript | `qq.game` با ECS و hot reload | 38، 55 | ○ |
| رسم دوبعدی | GML | `qq.ui` (✓) | 60 | ◐ |

## ۱۲. امنیت و شبکه (Python، C، C++، Rust، Go، Assembly، Bash، PowerShell، eBPF C)
| قابلیت | ایده از | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| ایمنی حافظه | Rust | مالکیت + بررسی مرز آرایه (✓ در مفسر) | 6 | ◐ |
| برنامه‌ی داخل هسته | eBPF C | زیرمجموعه‌ی سازگار با verifier | 33 | ○ |
| رمزنگاری استاندارد | — | `qq.crypto` فقط الگوریتم‌های استاندارد (قاعده‌ی ۴) | 50 | ○ |
| مجوزدهی قابلیت (sandbox) | — | سیستم قابلیت و اثر (S3) | 50 | ○ |

## ۱۳. بلاکچین (Solidity، Vyper، Move، Cairo، Clarity، Michelson، Pact، Scilla، Yul)
| قابلیت | ایده از | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| دارایی به‌عنوان منبع غیرقابل‌کپی | Move | نوع خطی (مالکیت بدون کپی) | 6، 40 | ○ |
| قرارداد قابل‌تصمیم و بدون حلقه‌ی بی‌پایان | Clarity | زیرمجموعه‌ی `@contract` بدون بازگشت نامحدود | 40 | ○ |
| اثبات‌پذیری | Cairo، Michelson | قرارداد سبک (12) | 12، 40 | ○ |

## ۱۴. تخصصی (ReScript، ReasonML، Pony، Red، Rebol، Factor، Mercury، ATS، Chapel، Janet، Raku، Unison، Ballerina، Roc، Vale، Hare)
| قابلیت | ایده از | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| قابلیت ارجاع برای همروندی بی‌رقابت | Pony | ارجاع‌های «فقط‌خواندنی/یکتا» در مدل مالکیت | 6، 14 | ○ |
| کد با شناسه‌ی محتوایی | Unison | کش افزایشی بر اساس هش AST (سرعت کامپایل، D-026) | 44 | ○ |
| یکپارچگی شبکه در زبان | Ballerina | `qq.http` نوع‌دار و دیاگرام توالی از کد | 14 | ○ |
| مدیریت اثرهای جانبی | Roc، Koka | سیستم قابلیت و اثر (S3) | 50 | ○ |
| موازی‌سازی سراسری | Chapel | `parallel for` روی هسته‌ها و GPU | 17 | ○ |
| گرامر و parser داخل زبان | Raku | `qq.grammar` برای ساخت parser | 21 | ○ |

## ۱۵. نشانه‌گذاری، داده و پیکربندی (XML، JSON، YAML، TOML، INI، HCL، Protobuf، Avro، MessagePack، CBOR، Markdown، AsciiDoc، reST، SVG، MathML، Dockerfile، Nix، Terraform، Ansible، Kubernetes، Helm، Dhall، CUE، Jsonnet، Starlark، Make، CMake، Meson، Bazel، Gradle، Puppet، Chef)
| قابلیت | ایده از | طراحی ققنوس | محور | وضعیت |
|---|---|---|---|---|
| خواندن/نوشتن قالب‌های داده | JSON، YAML، TOML، XML، Protobuf... | `@derive(Serialize)` با comptime برای همه‌ی قالب‌ها | 23 | ○ |
| پیکربندی نوع‌دار با اعتبارسنجی | CUE، Dhall، Jsonnet، Nix | فایل `config.qq` با نوع و قید | 45 | ○ |
| بیلد تکرارپذیر | Make، Bazel، Nix | `build.qq` + `ashiyan` | 44، 45 | ○ |
| مستند و نوت‌بوک | Markdown، Mathematica | کامنت مستند و `.qq.md` اجرایی | 47، 43 | ○ |

## محورهای تازه که به ماتریس اضافه شدند
51 رشته‌ی درون‌یابی‌شده (`"x = {x}"`)، 52 iterator و generator (`yield`)، 53 نوع ساختاری اختیاری (شکل به‌جای نام)، 54 مقایسه و ترتیب خودکار
(`@derive(Eq, Ord)`)، 55 بارگذاری داغ کد در توسعه، 56 خطای ساختاریافته با `?` روی `Result`، 57 بازه و برش (`a[1..3]`)، 58 تاپل و بازکردن
(`let (a, b) = pair`)، 59 مقدار پیش‌فرض و آرگومان نام‌دار، 60 رابط کاربری اعلانی (`qq.ui`)، 61 مدل‌سازی معادله‌ای (`qq.sim`)، 62 قالب متنی
امن (HTML بدون تزریق)، 63 زمان‌بندی و تقویم (شمسی و میلادی)، 64 مشتق خودکار و ریاضی نمادین.

## ترتیب پیاده‌سازی
فاز ۰۳ (همین حالا): `struct`، `enum` + `match`، آرایه `[T]`، `Map[K, V]`، حلقه روی مجموعه، متد روی مقدار (`xs.push(1)`).
بعد: `Option`/`Result` و `?`، بستار و `|>`، ژنریک و `trait`، رشته‌ی درون‌یابی‌شده، ماژول. سپس backend بومی همین‌ها، LSP، و خودمیزبانی.
