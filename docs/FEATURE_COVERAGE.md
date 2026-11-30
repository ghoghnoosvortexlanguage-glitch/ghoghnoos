# پوشش قابلیت‌های زبان‌های دیگر (R-082)

منبع: فهرست ۲۲۷ زبان صاحب پروژه. **هدف، تقلید جداگانه‌ی ۲۲۷ زبان نیست**؛ هدف این است که کاربر برای هر نیاز مشروع به زبان دیگری نرود.
چهار ابزار پوشش: (۱) ویژگی‌های خود زبان، (۲) DSL های تعبیه‌شده با comptime، (۳) هدف‌های کامپایل (backend)، (۴) کتابخانه‌ها.

| دسته | نمونه‌ها | سازوکار در ققنوس | محدودیت صادقانه |
|---|---|---|---|
| عمومی | Python، Java، C#، Go، Kotlin، Swift، Ruby، Dart، Scala | هسته‌ی زبان: نوع‌ها، ژنریک، رابط، closure، ماژول، async، تطبیق الگو، کتابخانه‌ی استاندارد | اکوسیستم کتابخانه‌ها سال‌ها طول می‌کشد |
| وب | JavaScript، TypeScript، PHP، Elm، WebAssembly | سرور HTTP در stdlib؛ فرانت‌اند با backend وب‌اسمبلی و اتصال DOM؛ قالب HTML/CSS نوع‌دار با comptime | فریم‌ورک‌ها و جامعه |
| هوش مصنوعی | Python، Julia، R، Mojo، MATLAB، Wolfram | تنسور با شکل زمان‌کامپایل، autograd، کرنل GPU، عملیات آرایه‌ای؛ جبر نمادین (CAS) بعداً | کتابخانه‌های تخصصی بزرگ |
| سیستم و سخت‌افزار | C، C++، Rust، Zig، Ada، D، Fortran، Assembly | لایه‌ی `unsafe`، inline asm، freestanding، comptime، قراردادها (`requires`/`ensures`، برنامه‌ریزی‌شده) | — |
| سخت‌افزار (HDL) | Verilog، VHDL، Chisel | هدف بلندمدت: تولید Verilog از زیرمجموعه‌ی قابل‌سنتز | **تحقیقاتی**؛ معناشناسی سخت‌افزار با نرم‌افزار فرق دارد |
| GPU | CUDA، OpenCL، HLSL، GLSL، ShaderLab | `@gpu` با خروجی SPIR-V، HLSL، MSL، WGSL (فاز ۱۰)، و بعداً PTX | هر API راننده‌ی خودش را دارد |
| eBPF | eBPF | هدف کامپایل برای زیرمجموعه‌ی سازگار با verifier | verifier هسته محدودیت‌های سخت دارد |
| موبایل | Kotlin، Swift، Dart، Objective-C، QML | هدف‌های Android و iOS و اتصال‌ها (فاز ۱۶)، کتابخانه‌ی UI | رابط‌های بومی پلتفرم باید پل زده شوند |
| پایگاه داده و پرس‌وجو | SQL، GraphQL، Cypher، SPARQL، LINQ، Datalog | موتور SQL تعبیه‌شده، پرس‌وجوی نوع‌دار در زبان (مثل LINQ) با بررسی زمان‌کامپایل، کلاینت پروتکل‌های دیتابیس، کتابخانه‌ی Datalog | PL/SQL و T-SQL زبان‌های خود دیتابیس هستند و جایگزین نمی‌شوند |
| علمی و ریاضی | R، MATLAB، Julia، SAS، Stata، Octave | کتابخانه‌ی عددی، دیتافریم، آمار، نمودار، نوع‌های واحد اندازه‌گیری | کتابخانه‌های تخصصی بسیار بزرگ |
| بازی | C++، C#، Lua، GDScript، GML، Verse | کتابخانه‌ی بازی (ECS)، حالت اسکریپت با بارگذاری مجدد داغ، شیدر هم‌زبان | موتورها (مثل UE5) از راه اتصال |
| اسکریپت و اتوماسیون | Bash، PowerShell، Perl، AWK، Tcl | حالت اسکریپت (`ghoghnoos run`)، API پردازه و pipe، regex، پردازش خط‌به‌خط | با سینتکس shell سازگار نیست |
| تابعی | Haskell، OCaml، Clojure، Erlang، Elixir، F# | نوع‌های جبری، تطبیق الگو، closure، تغییرناپذیری پیش‌فرض، رابط‌ها؛ بازیگرها (actor) با `spawn` و کانال و ناظر | نوع‌های وابسته‌ی کامل (Idris، Agda) فعلاً خارج از برنامه |
| منطقی | Prolog، Datalog، miniKanren، CLIPS | کتابخانه‌ی `qq.logic` (یکسان‌سازی، عقب‌گرد، قاعده) | سینتکس بومی Prolog نیست (با ماکرو می‌شود افزود) |
| تاریخی | COBOL، BASIC، Pascal، Smalltalk، APL، Forth، Lisp | کلمات خوانا و فارسی (حس BASIC)، REPL، عملیات آرایه‌ای (APL)، AST به‌عنوان داده در comptime (Lisp)، نوع اعشاری `Decimal` (COBOL) | سازگاری سورس نداریم |
| تخصصی | Solidity، Move، Cairo، Nix، Terraform، Rego، Dhall | هدف WASM برای قراردادهای هوشمند، EVM بعداً، DSL پیکربندی نوع‌دار | هر زنجیره‌ی بلاک VM و runtime خودش را می‌خواهد |
| نشانه‌گذاری و داده | HTML، XML، CSS، JSON، YAML، TOML، Markdown، SVG، LaTeX | تجزیه‌گر و نویسنده‌ی همه در stdlib، قالب نوع‌دار HTML/CSS/SVG | LaTeX خارج از برنامه (شاید کتابخانه‌ی تایپ‌ست بعداً) |
| کوانتومی | Q#، Qiskit، OpenQASM، Quil، Silq، Cirq | کتابخانه‌ی مدار و شبیه‌ساز، خروجی OpenQASM و Quil | سخت‌افزار واقعی فقط با API ابری |

## نتیجه‌ی صادقانه
- **برای اکثریت نیازهای عمومی، وب، بازی، AI، سیستم، موبایل و اسکریپت** یک زبان کافی است.
- **جایگزینی کامل** زبان‌های وابسته به یک پلتفرم یا سخت‌افزار (PL/SQL، Verilog، Solidity) واقع‌بینانه نیست؛ برای آن‌ها هدف و کتابخانه می‌سازیم، نه تقلید زبان.
- هر ردیف در جدول یک **ریسک زمانی** هم دارد؛ ترتیب اجرا در فازهای `prompts/` است.

## دسته‌های فهرست دوم (R-089)
| دسته | نمونه‌ها | سازوکار | محدودیت صادقانه |
|---|---|---|---|
| فریم‌ورک‌های طراحی وب | Bootstrap، Tailwind، Bulma، MUI، Ant Design، shadcn | **این‌ها کتابخانه‌اند، نه زبان.** کتابخانه‌ی UI و توکن‌های طراحی خودمان؛ خروجی HTML و CSS | تقلید یک فریم‌ورک مشخص هدف نیست |
| پیش‌پردازنده‌های CSS | Sass، SCSS، Less، Stylus، PostCSS | DSL نوع‌دار CSS با متغیر، ماژول و ارث‌بری به‌صورت comptime | — |
| نشانه‌گذاری | HTML، XML، SVG، MathML، Markdown، AsciiDoc | تجزیه‌گر و نویسنده و قالب نوع‌دار | — |
| قالب‌های سریال‌سازی | JSON، YAML، TOML، INI، Protobuf، Avro، MessagePack، CBOR | `@derive(Serialize)` با comptime برای همه | بعضی قالب‌ها schema جدا می‌خواهند |
| پیکربندی و زیرساخت | Dockerfile، Terraform، Ansible، Kubernetes، Helm، Nix، CUE، Jsonnet، Dhall، Starlark | **DSL پیکربندی نوع‌دار در خود ققنوس** که JSON/YAML تولید می‌کند | خود این ابزارها (Docker، Kubernetes) همچنان لازم‌اند؛ فقط زبان نوشتن‌شان یکی می‌شود |
| سیستم‌های بیلد | Make، CMake، Meson، Bazel، Gradle | `build.qq` نوع‌دار؛ ساخت C/C++ فقط از راه FFI و فراخوانی کامپایلر | CMake و Gradle را جایگزین نمی‌کنیم، دور می‌زنیم |
| PLC و صنعتی | Ladder Logic، Structured Text، IL، FBD، LabVIEW، Simulink، Modelica | تولید ST از زیرمجموعه‌ی قابل‌اثبات؛ شبیه‌ساز | **تحقیقاتی**؛ نیاز به استانداردها و سخت‌افزار واقعی دارد |
| پرس‌وجوی بیشتر | HiveQL، KQL، PromQL، InfluxQL، DAX، MDX، CQL، N1QL، PartiQL، Gremlin | DSL پرس‌وجوی نوع‌دار + مولد رشته‌ی پرس‌وجو | هر موتور داده پروتکل خودش را دارد |
| بلاکچین | Solidity، Vyper، Move، Cairo، Clarity، Michelson، Yul | هدف WASM، EVM بعداً | هر زنجیره VM خودش را دارد |
| امنیت و شبکه | Assembly، eBPF C، Python، Go | لایه‌ی D3 و D4، هدف eBPF، sandbox | — |
| دستیار اثبات | Coq، Lean، Agda، Idris | نوع‌های مقداری و قرارداد SMT | اثبات کامل خارج از برنامه |
| زبان‌های داده‌موازی | Futhark، Halide، Triton، SYCL، Taichi، Chapel | `@gpu`، `@simd`، تنسور، زمان‌بندی (schedule) جدا با comptime | — |
| آموزشی و بلوکی | Scratch، Blockly، Processing، Logo | ویرایشگر بلوکی که `.qq` تولید می‌کند | — |
| قدیمی و بازار خاص | ABAP، Apex، ColdFusion، ActionScript | **جایگزین نمی‌شوند** (وابسته به پلتفرم فروشنده) | — |
