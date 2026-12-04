# ماتریس قابلیت‌ها (R-086)

**روش:** به‌جای تقلید زبان‌ها، فهرست صدها زبان را به **محور قابلیت** تبدیل می‌کنیم. هر قابلیت فقط **یک‌بار** و یکپارچه در ققنوس پیاده می‌شود.
زبان‌ها در جدول فقط **منبع ایده** هستند، نه چیزی که کپی شود.

وضعیت: **✓** پیاده‌شده، **◐** پیاده‌ی جزئی یا طراحی‌شده در SPEC، **○** برنامه‌ریزی‌شده، **✕** خارج از برنامه.
**وضعیت (T00، 2026-11-03):** ستون آخر هر ردیف وضعیت واقعی است؛ فهرست کارها با شناسه در `prompts/master/CHECKLIST.md`. نگاشت زبان‌به‌زبان: `docs/CAPABILITIES_BY_LANGUAGE.md`.

## الف) هسته‌ی زبان
| # | قابلیت | منبع ایده | طرح در ققنوس | وضعیت |
|---|---|---|---|---|
| 1 | نوع‌های ایستا و استنتاج محلی | ML، Rust، Go، Kotlin، Swift | D-027 | ◐ (نوع پایه ✓) |
| 2 | نوع‌های جبری و تطبیق الگو | Haskell، OCaml، Rust، Scala، Elixir | `enum` و `match` | ✓ (مفسر و بومی) |
| 3 | ژنریک و رابط (typeclass) | Haskell، Rust، Swift | `fn f[T: A]`، `struct S[T]`، `trait`/`impl` | ✓ (مفسر و بومی) |
| 4 | تابع درجه‌یک، closure، pipeline | Lisp، JS، Python، F# | `(a) => expr`، `|>`، map/filter/reduce ✓ (مفسر و بومی)؛ iterator ○ | ◐ |
| 5 | تغییرناپذیری پیش‌فرض | Clojure، Haskell، Elm | `let` و `var` | ✓ |
| 6 | مالکیت بدون GC | Rust، Hylo، Mojo | D-007 و پیشنهاد D-025 | ◐ |
| 7 | نوع پویا (اختیاری، پله‌ی اسکریپت) | Python، Ruby، JS، Lua | `Dynamic` | ○ |
| 8 | شی‌گرایی با ترکیب (بدون وراثت پیاده‌سازی) | Java، C#، Smalltalk | `struct` + متد بدون کلاس ✓؛ `trait`/`impl` ✓ (متد پیش‌فرض trait ○) | ◐ |
| 9 | ارزیابی تنبل (اختیاری) | Haskell | `Lazy[T]`، iterator | ○ |
| 10 | فرابرنامه‌نویسی در زمان کامپایل | Lisp، Zig، Rust، Nim، Julia | `comptime`، AST بهداشتی | ◐ |
| 11 | مقدار در نوع (شکل تنسور) | Idris، Julia، Mojo | `Tensor[f32, 3, 4]` | ◐ |
| 12 | قرارداد و اثبات سبک (SMT) | Ada/SPARK، Dafny، Eiffel | `requires`/`ensures` | ○ |
| 13 | دستیار اثبات کامل | Coq، Lean، Agda | — | ✕ (شاید صادرات بعداً) |

## ب) همروندی و موازی
| # | قابلیت | منبع ایده | طرح | وضعیت |
|---|---|---|---|---|
| 14 | ریسه، atomic، کانال | Go، Rust | `spawn`، `Channel` | ◐ |
| 15 | async/await | JS، C#، Rust | `async` | ◐ |
| 16 | بازیگر و ناظر (supervision) | Erlang، Elixir، Pony | کتابخانه‌ی `qq.actor` | ○ |
| 17 | داده‌موازی، SIMD، GPU | CUDA، Futhark، Halide، Triton، Mojo | `@gpu`، `@simd` | ◐ (SIMD بایت‌ها با SSE2 ✓، D-074: 10GB/s؛ @simd عمومی و GPU ○) |
| 18 | واکنشی و جریان داده | Rx، LabVIEW | کتابخانه | ○ |

## پ) داده و متن
| # | قابلیت | منبع ایده | طرح | وضعیت |
|---|---|---|---|---|
| 19 | آرایه و تنسور (برنامه‌نویسی آرایه‌ای) | APL، J، BQN، MATLAB، Julia | فهرست `[T]` و `Map` ✓؛ تنسور و عملیات عنصری ○ | ◐ |
| 20 | دیتافریم و آمار | R، Pandas، SAS، Stata | `qq.data` | ○ |
| 21 | رشته‌ی یونیکد، regex، bidi، فارسی | Perl، Raku، Python | `Str` UTF-8، `qq.unicode` | ◐ (رشته ✓، توابع رشته ✓، خوشهٔ گرافیمی/مرز واژه و جمله با UAX #29 ✓، نرمال‌سازی NFC/NFD/NFKC/NFKD ✓، bidi کامل ✓ (UAX #9، BidiTest/BidiCharacterTest)، regex ✗) |
| 22 | دهدهی ثابت و واحدها | COBOL، Ada، F# | `Decimal`، نوع‌های واحد | ○ |
| 23 | سریال‌سازی (JSON، YAML، TOML، XML، Protobuf، Avro، MessagePack، CBOR) | — | `@derive` با comptime | ○ |
| 24 | پرس‌وجوی تعبیه‌شده (SQL، LINQ، GraphQL، Cypher، SPARQL، PromQL، KQL، DAX) | — | DSL نوع‌دار با comptime | ○ |
| 25 | منطق و قاعده | Prolog، miniKanren، CLIPS، MiniZinc | `qq.logic` | ○ |

## ت) سیستم و سخت‌افزار (عمق: `docs/DEPTH_AND_SAFETY.md`)
| # | قابلیت | منبع ایده | طرح | وضعیت |
|---|---|---|---|---|
| 26 | اشاره‌گر خام، چیدمان، union، bitfield | C، Rust، Zig، Ada | `unsafe`، `@repr` | ◐ |
| 27 | inline assembly و intrinsics | C، Rust، Zig | `asm` | ○ |
| 28 | بدون runtime، سخت‌افزار خام، MMIO، وقفه | C، Rust embedded، Ada، Forth | `freestanding`، `@interrupt` | ○ |
| 29 | تخصیص‌دهنده‌ی سفارشی و arena | Zig، Odin، C | `Allocator` | ◐ |
| 30 | FFI با C و C++ و ObjC و JVM و WASM | همه | `extern`، `@export` | ○ |
| 31 | بلادرنگ و قطعی | Ada، Rust RTIC | بدون تخصیص در مسیر بحرانی | ○ |
| 32 | نوشتن هسته‌ی سیستم‌عامل و درایور | C، Rust | سطح عمق D5 | ○ |
| 33 | هدف eBPF | eBPF C | زیرمجموعه‌ی سازگار با verifier | ○ |

## ث) هدف‌ها و پلتفرم‌ها
| # | قابلیت | طرح | وضعیت |
|---|---|---|---|
| 34 | کد بومی x86-64 و ARM64 | backend خودمان (فاز ۰۴ و ۰۵) | ◐ (x86-64 ✓) |
| 35 | WebAssembly و DOM | backend وب‌اسمبلی | ○ |
| 36 | همکاری با JVM و .NET | فقط FFI | ○ |
| 37 | موبایل | فاز ۱۶ | ○ |
| 38 | بازی: ECS و hot reload | `qq.game` | ○ |
| 39 | زبان‌های شیدر (HLSL، GLSL، MSL، WGSL، SPIR-V) | `@gpu` (فاز ۱۰) | ○ |
| 40 | قرارداد هوشمند | هدف WASM، بعداً EVM | ○ |
| 41 | سخت‌افزار (Verilog، VHDL) و PLC (ST، LD، FBD، IL) | تولید Verilog و ST از زیرمجموعه | ○ تحقیقاتی |
| 42 | مدار کوانتومی | کتابخانه و خروجی OpenQASM | ○ |

## ج) ابزار و عملیات
| # | قابلیت | طرح | وضعیت |
|---|---|---|---|
| 43 | REPL و نوت‌بوک | `ghoghnoos repl`، playground | ○ |
| 44 | پکیج‌منیجر و بیلد تکرارپذیر | `ashiyan` | ○ |
| 45 | زبان‌های بیلد و پیکربندی (Make، CMake، Bazel، Gradle، Docker، Terraform، Nix، CUE، Jsonnet، Dhall) | **یک فایل `build.qq` نوع‌دار و DSL پیکربندی نوع‌دار به‌جای ده‌ها زبان** | ○ |
| 46 | اسکریپت و پوسته (Bash، PowerShell، AWK) | حالت اسکریپت، API پردازه | ◐ (`ghoghnoos run` با کش ۱۴ms، `run_cmd`، `exec`، فایل و پوشه ✓؛ shebang و حالت تعاملی ○) |
| 47 | مستندسازی (Markdown، AsciiDoc، reST) | کامنت مستند و `.qq.md` ادبی | ○ |
| 48 | زبان بلوکی آموزشی (Scratch، Blockly) | ویرایشگر بلوکی در playground که `.qq` تولید می‌کند | ○ |
| 49 | نشانه‌گذاری و استایل (HTML، CSS، Sass، Less، Tailwind، Bootstrap) | DSL نوع‌دار HTML و CSS، توکن‌های طراحی، کتابخانه‌ی UI (فریم‌ورک‌های CSS «کتابخانه‌اند»، نه زبان) | ○ |
| 50 | ایمنی: sandbox و مجوزدهی قابلیت | `docs/DEPTH_AND_SAFETY.md` | ○ |
| 51 | رشته‌ی درون‌یابی‌شده | Python، Kotlin، Swift | `"x = \{x}"` | ✓ (مفسر و بومی) |
| 52 | iterator و generator | Python، Lua، C# | `yield` | ○ |
| 53 | نوع ساختاری اختیاری | TypeScript، Go | تطبیق شکل برای `trait` | ○ |
| 54 | مقایسه/ترتیب/چاپ خودکار | Haskell، Rust | `@derive(Eq, Ord, Show)` | ○ |
| 55 | بارگذاری داغ کد در توسعه | Erlang، Smalltalk، GDScript | محیط و REPL | ○ |
| 56 | خطای ساختاریافته و `?` | Rust، Swift | `Option`، `Result[T, E]`، `?` | ✓ (مفسر و بومی) |
| 57 | بازه و برش | Python، Go | `a[1..3]` | ○ |
| 58 | تاپل و بازکردن | Python، ML | `let (a, b) = pair` | ○ |
| 59 | آرگومان نام‌دار و پیش‌فرض | Python، Kotlin، Swift | `f(x: 1)` | ◐ (سازنده‌ی struct) |
| 60 | رابط کاربری اعلانی | Elm، QML، Flutter | `qq.ui` | ◐ (اولیه‌ها و محیط ✓) |
| 61 | مدل‌سازی معادله‌ای | Modelica، Simulink، SPICE | `qq.sim` | ○ |
| 62 | قالب متنی امن | — | HTML بدون تزریق | ○ |
| 63 | زمان و تقویم (شمسی/میلادی) | — | `qq.time` | ○ |
| 64 | مشتق خودکار و ریاضی نمادین | JAX، Wolfram، Maple | `grad`، `qq.symbolic` | ○ |
| 65 | عملگرهای بیتی | C، Rust، Go، Java | `& | ^ ~ << >>` روی Int، شمار شیفت بررسی‌شده | ✓ (مفسر و بومی) |
| 66 | شبکه: TCP و کلاینت/سرور HTTP | Go، Erlang، Node | `tcp_connect/listen/accept/send/recv/close`، `http_request` (D-071)؛ فقط با system call | ◐ (TCP/UDP IPv4 و IPv6، DNS A/AAAA، HTTP/1.1، https با `qq.web` ✓؛ X.509 شامل SAN/KU/EKU، اعمال EKU/pathLen و DNS nameConstraints؛ GeneralNameهای غیر-DNS و حدود پشتیبانی‌نشده fail-closed رد می‌شوند؛ https غیرمسدود در محیط و پراکسی سیستم `https_proxy` با CONNECT (D-092) ✓؛ قابلیت‌های دیگر مانده‌اند) |
| 67a | کلیدسازی از گذرواژه و هش‌های افزوده: PBKDF2، scrypt، Argon2d/i/id، BLAKE2b/s، BLAKE3، SHA-3/SHAKE | RFC 7914، 9106، 7693، FIPS 202 و توضیح الگوریتم BLAKE3 | `qq.kdf`، `qq.argon2`، `qq.blake2`، `qq.blake3`، `qq.sha3` (D-108، D-110، D-111، D-113) | ◐ (بردارهای رسمی ✓ و در `ci.sh` برای KDF/BLAKE2/Argon2/SHA-3/BLAKE3؛ BLAKE3 با همه‌ی ۳۵ بردار رسمی و آزمون دائمی `vectors_blake3.qq`/`blake3-test.sh` در `ci.sh` ✓؛ سرعت Argon2 با حافظه‌ی بزرگ اندازه‌گیری نشده) |
| 67b | دوربین و تصویر: V4L2 با YUYV و MJPEG، رمزگشای JPEG پایه | Linux V4L2 و T.81 (فقط مشخصات) | `camera_*` و `yuyv_to_rgb` در prelude، `qq.jpeg` (D-106، D-107، D-109) | ◐ (آزمون بدون دوربین ✓؛ دوربین واقعی و مسیر AC و رنگ سه‌مؤلفه‌ای آزموده نشده؛ پنل محیط نیست) |
| 67c | ECDH روی P-256 با حساب ثابت‌زمان و HelloRetryRequest | RFC 8446، 5903، SP 800-56A | `qq.p256`، `tls.qq` (D-105) | ◐ (بردارهای RFC 5903، CAVS و Wycheproof ✓؛ ثابت‌زمان بودن فقط در سطح الگوریتم، زمان‌سنجی نشده) |
| 67 | رمزنگاری استاندارد (هش، MAC، AEAD، تبادل کلید) | Go crypto، libsodium (فقط ایده) | SHA-256، HMAC، HKDF، ChaCha20-Poly1305، X25519 (D-075) | ◐ (بردارهای رسمی ✓؛ TLS 1.3 با ECDSA و RSA ✓ (D-076، D-077، D-087)؛ AES-GCM سخت‌افزاری/نرم‌افزاری (D-095/D-097)، TLS_AES_128_GCM_SHA256 و AES_256_GCM_SHA384 (D-099)، PCLMULQDQ (D-104)، P-256/HRR، KeyUpdate و close_notify/fatal alert، بردارهای NIST CAVS و Wycheproof (G107) ✓؛ Ed25519 (D-115، RFC 8032) ✓ و امضای کاربر در TLS ○؛ nameConstraints فقط برای DNS پیاده شده و فرم‌های دیگر fail-closed رد می‌شوند) |
| 68 | صدا: ضبط و پخش، WAV | Web Audio، PortAudio (فقط ایده) | `qq.audio`: پروتکل بومی سرور صدای سیستم روی سوکت یونیکس، پخش و ضبط بی‌انتظار، `pcm_from_wav`/`wav_from_pcm` (D-092) | ◐ (لینوکس با PulseAudio/PipeWire ✓ زنده؛ ALSA مستقیم، ویندوز WASAPI، مک CoreAudio ○؛ کدک‌های فشرده ○) |

| 69 | فشرده‌سازی (DEFLATE، gzip، zlib، zstd، brotli) | zlib، zstd، brotli | `qq.deflate` با رمزگذار و رمزگشای مستقل، `qq.zstd` رمزگشا | ◐ (DEFLATE/gzip/zlib ✓ با هر ۱۰ سطح و ۱۹۰ بررسی؛ zstd ✓ رمزگشا با ۲۵۲ نمونهٔ ابزار سیستم و ۱۱ بررسی دائمی، رمزگذار ○؛ brotli ○) |

## تعارض‌ها: اجتماع همه‌ی ویژگی‌ها سازگار نیست
بعضی ویژگی‌ها هم‌دیگر را نقض می‌کنند. پس **یک هسته‌ی منسجم** انتخاب می‌کنیم و بقیه را به لایه، کتابخانه یا DSL می‌سپاریم:
| تعارض | راه‌حل |
|---|---|
| GC یا مالکیت | مالکیت پیش‌فرض، arena، و `Gc[T]` اختیاری و صریح؛ بدون GC سراسری |
| نوع ایستا یا پویا | ایستا پیش‌فرض؛ `Dynamic` اختیاری در پله‌ی اسکریپت |
| استثنا یا Result | `Result` و `Option` و `panic`؛ بدون استثنا |
| وراثت یا ترکیب | ترکیب و رابط با متد پیش‌فرض؛ بدون وراثت پیاده‌سازی |
| تنبل یا مشتاق | مشتاق پیش‌فرض؛ تنبل با `Lazy[T]` و iterator |
| تغییرپذیر یا ناپذیر | ناپذیر پیش‌فرض (`let`)، `var` صریح |
| null | ندارد؛ `Option` |
| سربارگذاری تابع | ندارد؛ توزیع با رابط (وضوح و سرعت کامپایل) |
| تبدیل ضمنی | ممنوع (D-022) |
| ماکرو متنی یا نحوی | فقط ماکروی نحوی بهداشتی (comptime) |
| بازتاب زمان اجرا | بازتاب در زمان کامپایل؛ اطلاعات نوع زمان اجرا اختیاری |
| `eval` و monkey patching | فقط در مفسر و REPL و درون sandbox؛ نه در کد کامپایل‌شده |
| وضعیت سراسری | ناپسند؛ زمینه (context) و قابلیت‌ها صریح پاس داده می‌شوند |
