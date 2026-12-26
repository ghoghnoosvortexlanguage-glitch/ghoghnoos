# GhOghNOOS from zero to one hundred for students

This file is written for someone who **knows nothing about programming**. It starts from "how do I type" and reaches the point
where you can write a real program, write tests, and use the language's own libraries. The page has two parts:
**Part 1 — Learning path** (from the first program to `unsafe`, pointers, shared memory and `gh.os_linux`, with exercises and a glossary) and **Part 2 — Advanced reference** (direct contact with
the system kernel and the low-level libraries). Both with executed samples.

**How can I trust this file?** Every code sample in this tutorial **has been run** and its output is exactly what you see under the code.
`scripts/tutorial-check.sh` runs all the samples with the real compiler, and if the language changes and a sample breaks,
CI turns red. That means: **if this page is green, the samples run.**

All samples are written so that their output is the same on every machine and for every user: where the
result depends on the user, the kernel or the machine (file ownership, identity, scheduler, clock, CPU count)
only the **comparison result** is printed, not the raw number. One exception is named in the text itself: the behaviour of
`ptimer_arm` with a zero tick (reference 73), which depends on the kernel.

> Project rule: every time the language changes, this file is updated in the same step. Its automated test is that same CI.

---
# Part 1 — Learning path

## Contents


**Part 1 — Learning path (68 steps)**

1. [Step 1 — Before starting: build and run](#step-1--before-starting-build-and-run)
2. [Step 2 — How to read errors](#step-2--how-to-read-errors)
3. [Step 3 — Tools (command line)](#step-3--tools-command-line)
4. [Step 4 — First program](#step-4--first-program)
5. [Step 5 — Variable, condition, loop](#step-5--variable-condition-loop)
6. [Step 6 — Function](#step-6--function)
7. [Step 7 — Global constant: const](#step-7--global-constant-const)
8. [Step 8 — if and match as a value](#step-8--if-and-match-as-a-value)
9. [Step 9 — Character: Char](#step-9--character-char)
10. [Step 10 — Tuple: tuple](#step-10--tuple-tuple)
11. [Step 11 — Slice: xs[a..b]](#step-11--slice-xsab)
12. [Step 12 — Type conversion: as](#step-12--type-conversion-as)
13. [Step 13 — Multi-line anonymous function](#step-13--multi-line-anonymous-function)
14. [Step 14 — String formatting: width, precision, base and separator](#step-14--string-formatting-width-precision-base-and-separator)
15. [Step 15 — Bytes and text: `Bytes` and `Str`](#step-15--bytes-and-text-bytes-and-str)
16. [Step 16 — Structured data](#step-16--structured-data)
17. [Step 17 — enum, match and Option](#step-17--enum-match-and-option)
18. [Step 18 — Result and `?`](#step-18--result-and-)
19. [Step 19 — Splitting text: `split` and the division remainder: `%=`](#step-19--splitting-text-split-and-the-division-remainder-)
20. [Step 20 — Text lines and joining: `lines` and `join`](#step-20--text-lines-and-joining-lines-and-join)
21. [Step 21 — Loop with index: `for i, v in xs`](#step-21--loop-with-index-for-i-v-in-xs)
22. [Step 22 — Unwrapping in one statement: `if x is Some(v)`](#step-22--unwrapping-in-one-statement-if-x-is-somev)
23. [Step 23 — Lists of lists: `gh.lists`](#step-23--lists-of-lists-ghlists)
24. [Step 24 — Empty or not: `is_empty`](#step-24--empty-or-not-is_empty)
25. [Step 25 — First and last member: `first()` and `last()`](#step-25--first-and-last-element-first-and-last)
26. [Step 26 — Safe index: `get(i)`](#step-26--safe-index-geti)
27. [Step 27 — struct and impl with a type parameter](#step-27--struct-and-impl-with-a-type-parameter)
28. [Step 28 — Advanced patterns: guard, range and `|`](#step-28--advanced-patterns-guard-range-and-)
29. [Step 29 — enum with a type parameter](#step-29--enum-with-a-type-parameter)
30. [Step 30 — Trait with a default method](#step-30--traits-with-a-default-method)
31. [Step 31 — Loop with a label](#step-31--loops-with-a-label)
32. [Step 32 — A new name for a type (`type`)](#step-32--a-fresh-name-for-a-type-type)
33. [Step 33 — A new zero-cost type: newtype](#step-33--a-fresh-type-at-zero-cost-newtype)
34. [Step 34 — Dynamic value with an explicit boundary: Dynamic](#step-34--a-dynamic-value-with-an-explicit-boundary-dynamic)
35. [Step 35 — What is still missing](#step-35--what-is-not-there-yet)
36. [Step 36 — Files](#step-36--file)
37. [Step 37 — Libraries: hashing](#step-37--libraries-hash)
38. [Step 38 — Libraries: JSON](#step-38--libraries-json)
39. [Step 39 — Library map](#step-39--map-of-the-libraries)
40. [Step 40 — Libraries: value containers](#step-40--libraries-value-based-containers)
41. [Step 41 — Compression: zlib and zstd](#step-41--compression-zlib-and-zstd)
42. [Step 42 — Writing tests](#step-42--writing-tests)
43. [Step 43 — Multi-file project](#step-43--a-multi-file-project)
44. [Step 44 — Iterating anything: `for x in it` and the `next` protocol](#step-44--iterating-over-any-type-for-x-in-it-and-the-next-protocol)
45. [Step 45 — `pub` and importing specific names](#step-45--pub-and-importing-specific-names)
46. [Step 46 — Data: JSON and directories](#step-46--data-json-and-folders)
47. [Step 47 — Speed: interpreter and native](#step-47--speed-interpreter-and-native)
48. [Step 48 — Cryptography: keyed hash, KDF and digital signature](#step-48--cryptography-keyed-hash-kdf-and-digital-signature)
49. [Step 49 — Writing impl automatically with `@derive`](#step-49--writing-impl-automatically-with-derive)
50. [Step 50 — Attributes with `@`](#step-50--attributes-with-)
51. [Step 51 — Exact numbers: BigInt and Decimal](#step-51--exact-numbers-bigint-and-decimal)
52. [Step 52 — Units of measure: meter, second, gram](#step-52--units-of-measurement-meter-second-gram)
53. [Step 53 — Guaranteed cleanup with `defer`](#step-53--certain-cleanup-with-defer)
54. [Step 54 — `panic` and the stack trace](#step-54--panic-and-the-stack-trace)
55. [Step 55 — Floating-point math: `gh.math`](#step-55--floating-point-arithmetic-ghmath)
56. [Step 56 — Random numbers: `gh.rand`](#step-56--random-numbers-ghrand)
57. [Step 57 — Time and calendar: `gh.time`](#step-57--time-and-calendar-ghtime)
58. [Step 58 — Testing: `gh.test`](#step-58--testing-ghtest)
59. [Step 59 — Unicode text: `gh.unicode`](#step-59--unicode-text-ghunicode)
60. [Step 60 — Ownership transfer with `sink`](#step-60--transferring-ownership-with-sink)
61. [Step 61 — Explicit ownership: `Box[T]` and `Cell[T]`](#step-61--explicit-ownership-boxt-and-cellt)
62. [Step 62 — End of a value's life: `Drop`](#step-62--the-end-of-a-values-life-drop)
63. [Step 63 — The `unsafe` block and `unsafe fn`](#step-63--the-unsafe-block-and-unsafe-fn)
64. [Step 64 — Typed pointer: `*T` and `*mut T`](#step-64--the-typed-pointer-t-and-mut-t)
65. [Step 65 — Shared memory: `gh.shared`](#step-65--shared-memory-ghshared)
66. [Step 66 — First contact with the system: `gh.os_linux`](#step-66--first-contact-with-the-system-ghos_linux)
67. [Step 67 — Exercises with answers](#step-67--exercises-with-answers)
68. [Step 68 — Glossary](#step-68--glossary)

**Part 2 — Advanced reference (101 references)**

1. [Reference 1 — Entering `gh.os_linux`: writing, files and directories](#reference-1--entering-ghos_linux-writing-files-and-folders)
2. [Reference 2 — Reading and writing part of a file](#reference-2--reading-and-writing-a-piece-of-a-file)
3. [Reference 3 — Directory descriptor and relative path](#reference-3--folder-descriptor-and-relative-path)
4. [Reference 4 — Process id, user and environment](#reference-4--process-id-user-and-environment)
5. [Reference 5 — Mode, size and file time](#reference-5--bits-numbers-and-file-time)
6. [Reference 6 — Socket, network and waiting](#reference-6--socket-network-and-waiting)
7. [Reference 7 — Named pipe, scattered IO and tree watching](#reference-7--named-pipe-scatter-io-and-tree-watch)
8. [Reference 8 — System state, resources and signals](#reference-8--system-state-resources-and-signals)
9. [Reference 9 — Memory, unnamed file and scheduling](#reference-9--memory-anonymous-file-and-scheduling)
10. [Reference 10 — Child, execution and file identity](#reference-10--child-exec-and-file-identity)
11. [Reference 11 — Kernel operation queue: `io_uring`](#reference-11--kernel-operation-queue-io_uring)
12. [Reference 12 — Socket again: waiting, sender and handle](#reference-12--sockets-again-wait-sender-and-batch)
13. [Reference 13 — Descriptor, CPU and process sections](#reference-13--descriptors-processor-and-process-parts)
14. [Reference 14 — Environment, access and command](#reference-14--environment-access-and-command)
15. [Reference 15 — Pattern matching in linear time: `gh.regex`](#reference-15--pattern-in-linear-time-ghregex)
16. [Reference 16 — Kernel pipes: `tee` and `syncfs`](#reference-16--kernel-pipes-tee-and-syncfs)
17. [Reference 17 — Nanosecond waiting: `poll_ready_ns` and `timer_left`](#reference-17--nanosecond-waiting-poll_ready_ns-and-timer_left)
18. [Reference 18 — Durability on disk: `fsync_fd`, `fdatasync_fd` and `sync_range`](#reference-18--durability-on-disk-fsync_fd-fdatasync_fd-and-sync_range)
19. [Reference 19 — Copying and reserving space: `copy_range_at` and `reserve_range`](#reference-19--copy-and-allocation-copy_range_at-and-reserve_range)
20. [Reference 20 — Memory page control: `advise_map`, `page_lock` and `page_unlock`](#reference-20--controlling-memory-pages-advise_map-page_lock-and-page_unlock)
21. [Reference 21 — Allowed CPUs: `allowed_cpus` and `pin_cpu`](#reference-21--allowed-processors-allowed_cpus-and-pin_cpu)
22. [Reference 22 — Growing a mapping and an unnamed buffer: `map_grow` and `mmap_anon`](#reference-22--map-growth-and-anonymous-buffer-map_grow-and-mmap_anon)
23. [Reference 23 — Locking all memory: `lock_all` and `unlock_all`](#reference-23--locking-all-memory-lock_all-and-unlock_all)
24. [Reference 24 — Process name in the kernel: `set_task_name` and `task_name`](#reference-24--process-name-in-the-kernel-set_task_name-and-task_name)
25. [Reference 25 — Scattered reading and writing: `write_parts_at` and `read_part_at`](#reference-25--scattered-reading-and-writing-write_parts_at-and-read_part_at)
26. [Reference 26 — Scheduling priority: `get_priority` and `set_priority`](#reference-26--scheduling-priority-get_priority-and-set_priority)
27. [Reference 27 — User and group ids: `user_ids` and `group_ids`](#reference-27--user-and-group-ids-user_ids-and-group_ids)
28. [Reference 28 — Which pages are resident: `map_resident`](#reference-28--which-page-is-in-memory-map_resident)
29. [Reference 29 — Process interval timer: `interval_set` and `interval_left`](#reference-29--process-interval-timer-interval_set-and-interval_left)
30. [Reference 30 — Waiting with a signal mask: `poll_ready_mask`](#reference-30--waiting-with-a-signal-mask-poll_ready_mask)
31. [Reference 31 — Process group and session: `process_group`, `session_of` and `group_list`](#reference-31--process-group-and-session-process_group-session_of-and-group_list)
32. [Reference 32 — Page access: `protect`](#reference-32--page-access-protect)
33. [Reference 33 — Clocks: `clock_ns` and `clock_res_ns`](#reference-33--clocks-clock_ns-and-clock_res_ns)
34. [Reference 34 — Duplicating a descriptor with a flag: `dup3_fd`](#reference-34--duplicating-a-descriptor-with-flags-dup3_fd)
35. [Reference 35 — Resource limits: `limit_get` and `limit_set`](#reference-35--resource-limits-limit_get-and-limit_set)
36. [Reference 36 — Scheduling policy: `scheduler_of` and `set_scheduler`](#reference-36--scheduling-policy-scheduler_of-and-set_scheduler)
37. [Reference 37 — Memory fence: `memory_barrier`](#reference-37--memory-barrier-memory_barrier)
38. [Reference 38 — Priority range: `prio_max`, `prio_min` and `rr_interval`](#reference-38--priority-range-prio_max-prio_min-and-rr_interval)
39. [Reference 39 — Process capabilities: `capabilities`](#reference-39--process-capabilities-capabilities)
40. [Reference 40 — Shared memory: `shm_new`, `shm_attach`, `shm_detach` and `shm_control`](#reference-40--shared-memory-shm_new-shm_attach-shm_detach-and-shm_control)
41. [Reference 41 — Signal stack: `alt_stack_set` and `alt_stack_get`](#reference-41--signal-stack-alt_stack_set-and-alt_stack_get)
42. [Reference 42 — Thread id: `thread_id` and `set_tid_address`](#reference-42--thread-id-thread_id-and-set_tid_address)
43. [Reference 43 — Semaphore: `sem_new`, `sem_control` and `sem_change`](#reference-43--semaphore-sem_new-sem_control-and-sem_change)
44. [Reference 44 — Message queue: `msg_queue`, `msg_send`, `msg_recv` and `msg_control`](#reference-44--message-queue-msg_queue-msg_send-msg_recv-and-msg_control)
45. [Reference 45 — Changing identity: `set_uid`, `set_gid`, `set_all_uids` and `set_all_gids`](#reference-45--changing-ids-set_uid-set_gid-set_all_uids-and-set_all_gids)
46. [Reference 46 — Wall clock and ticks: `wall_ms` and `cpu_ticks`](#reference-46--wall-clock-and-ticks-wall_ms-and-cpu_ticks)
47. [Reference 47 — Process control: `dumpable`, `parent_death_signal` and `persona`](#reference-47--restraining-the-process-dumpable-parent_death_signal-and-persona)
48. [Reference 48 — Setting the clock: `set_time` and `clock_set_ns`](#reference-48--setting-the-clock-set_time-and-clock_set_ns)
49. [Reference 49 — Syncing to disk: `sync_fd` and `sync_files`](#reference-49--syncing-with-disk-sync_fd-and-sync_files)
50. [Reference 50 — Signal behaviour: `signal_handle`](#reference-50--signal-behavior-signal_handle)
51. [Reference 51 — Catching a signal: `signal_wait`](#reference-51--taking-a-signal-signal_wait)
52. [Reference 52 — Waiting for readable: `wait_readable`](#reference-52--readable-wait-wait_readable)
53. [Reference 53 — Host name: `host_name` and `set_host_name`](#reference-53--host-name-host_name-and-set_host_name)
54. [Reference 54 — Scheduler priority: `sched_priority` and `set_sched_priority`](#reference-54--scheduler-priority-sched_priority-and-set_sched_priority)
55. [Reference 55 — Signal with data: `queue_signal` and `signal_wait_value`](#reference-55--signal-with-data-queue_signal-and-signal_wait_value)
56. [Reference 56 — Kernel clock state: `clock_state` and `clock_shift`](#reference-56--kernel-clock-state-clock_state-and-clock_shift)
57. [Reference 57 — Signal to one thread: `queue_thread_signal`](#reference-57--signal-to-one-thread-queue_thread_signal)
58. [Reference 58 — Current CPU: `current_cpu`](#reference-58--current-processor-current_cpu)
59. [Reference 59 — File cache advice: `advise_file` and `read_ahead`](#reference-59--file-cache-hint-advise_file-and-read_ahead)
60. [Reference 60 — Whether two descriptors are the same: `fds_same`](#reference-60--same-descriptor-fds_same)
61. [Reference 61 — Symbolic link and permissions: `make_link`, `link_target`, `set_mode`](#reference-61--symbolic-link-and-mode-make_link-link_target-set_mode)
62. [Reference 62 — File ownership: `set_owner` and `set_link_owner`](#reference-62--file-ownership-set_owner-and-set_link_owner)
63. [Reference 63 — Nanosecond waiting: `epoll_wait_ns`](#reference-63--nanosecond-waiting-epoll_wait_ns)
64. [Reference 64 — Accepting a connection with a flag: `accept_fd_flags`](#reference-64--accepting-with-flags-accept_fd_flags)
65. [Reference 65 — Descriptor from another process and permission with a flag](#reference-65--descriptor-from-another-process-and-mode-with-flags)
66. [Reference 66 — Naming and linking with a relative path: `link_at`, `symlink_at`, `rename_at2`](#reference-66--name-and-link-with-relative-path-link_at-symlink_at-rename_at2)
67. [Reference 67 — Directory and removing a name with a flag: `make_dir_at`, `unlink_at`](#reference-67--directory-and-removing-a-name-with-flags-make_dir_at-unlink_at)
68. [Reference 68 — Disk priority: `io_priority`, `set_io_priority`](#reference-68--disk-priority-io_priority-set_io_priority)
69. [Reference 69 — Named pipe node: `make_node_at`](#reference-69--named-pipe-node-make_node_at)
70. [Reference 70 — Integer math: `gcd`, `lcm`, `ipow`, `isqrt`, `sign_i`](#reference-70--integer-arithmetic-gcd-lcm-ipow-isqrt-sign_i)
71. [Reference 71 — Post-quantum key: `gh.mlkem`](#reference-71--post-quantum-key-ghmlkem)
72. [Reference 72 — File system type and space: `fs_type`, `disk_space_fd`](#reference-72--filesystem-type-and-space-fs_type-disk_space_fd)
73. [Reference 73 — Signal-free timer: `ptimer_open`, `ptimer_arm`, `ptimer_left`, `ptimer_remove`](#reference-73--signal-free-timer-ptimer_open-ptimer_arm-ptimer_left-ptimer_remove)
74. [Reference 74 — Changing identities: `set_real_eff_uid` and the `set_fs_*` family](#reference-74--changing-ids-set_real_eff_uid-and-the-set_fs_-family)
75. [Reference 75 — Owner with a relative path: `set_owner_at`](#reference-75--owner-with-relative-path-set_owner_at)
76. [Reference 76 — Locking with a flag and warming the cache: `page_lock_flags`, `prefetch_range`](#reference-76--lock-with-flags-and-cache-warming-page_lock_flags-prefetch_range)
77. [Reference 77 — Scheduling attributes in one structure: `sched_attr_of` and `set_sched_attr`](#reference-77--scheduling-attributes-in-one-structure-sched_attr_of-and-set_sched_attr)
78. [Reference 78 — `gh.mikhi`: the cuneiform script](#reference-78--ghmikhi-the-mikhi-role)
79. [Reference 79 — Changes in compiler message wording](#reference-79--compiler-message-vocabulary-changes)
80. [Reference 80 — Random bytes from the kernel: `random_hex` and `random_below`](#reference-80--random-bytes-from-the-kernel-random_hex-and-random_below)
81. [Reference 81 — Heap end and file advice: `heap_end` and `advise_fd`](#reference-81--heap-boundary-and-file-hint-heap_end-and-advise_fd)
82. [Reference 82 — Peer identity and socket kind: `peer_cred` and `socket_kind`](#reference-82--peer-identity-and-socket-kind-peer_cred-and-socket_kind)
83. [Reference 83 — Second name and access check: `hard_link` and `access_at`](#reference-83--a-second-name-and-asking-access-hard_link-and-access_at)
84. [Reference 84 — Signal to one thread: `signal_thread` and `thread_alive`](#reference-84--a-signal-to-one-thread-signal_thread-and-thread_alive)
85. [Reference 85 — Semaphore with a deadline: `sem_change_timed`](#reference-85--a-semaphore-with-a-deadline-sem_change_timed)
86. [Reference 86 — Secret in the keyring: `key_add`, `key_read` and `key_unlink`](#reference-86--a-secret-in-the-keyring-key_add-key_read-and-key_unlink)
87. [Reference 87 — Process with `clone3` and the futex list: `clone_child3` and `robust_list_of`](#reference-87--a-process-with-clone3-and-the-futex-list-clone_child3-and-robust_list_of)
88. [Reference 88 — Rootless seccomp: `no_new_privs`, `bpf_insn` and `seccomp_filter`](#reference-88--rootless-seccomp-no_new_privs-bpf_insn-and-seccomp_filter)
89. [Reference 89 — Raw file reading: `read_raw_at`](#reference-89--raw-file-reading-read_raw_at)
90. [Reference 90 — Process persona: `persona`, `persona_set` and `exec_pages_readable`](#reference-90--the-personality-of-a-process-persona-persona_set-and-exec_pages_readable)
91. [Reference 91 — Sealing a mapping and the file cache: `seal_map` and `cache_stat`](#reference-91--the-map-seal-and-the-file-cache-seal_map-and-cache_stat)
92. [Reference 92 — Multi-wait, another process's memory and a secret file](#reference-92--multi-sleep-the-memory-of-another-process-and-a-secret-file-futex_wait_many-advise_process-mem_fd_secret)
93. [Reference 93 — In-program file sandbox: `landlock_abi`, `landlock_ruleset`, `landlock_allow`, `landlock_restrict`](#reference-93--a-file-sandbox-inside-the-program-landlock_abi-landlock_ruleset-landlock_allow-landlock_restrict)
94. [Reference 94 — Extended attributes with a descriptor: `fd_set_xattr`, `fd_get_xattr`, `fd_list_xattr`, `fd_del_xattr`](#reference-94--extended-attributes-with-a-descriptor-fd_set_xattr-fd_get_xattr-fd_list_xattr-fd_del_xattr)
95. [Reference 95 — Extended attributes on the link itself: `set_link_xattr`, `get_link_xattr`, `list_link_xattr`, `del_link_xattr`](#reference-95--extended-attributes-on-the-link-itself-set_link_xattr-get_link_xattr-list_link_xattr-del_link_xattr)
96. [Reference 96 — Memory protection key: `memory_key`, `protect_key` and `free_memory_key`](#reference-96--the-memory-protection-key-memory_key-protect_key-and-free_memory_key)
97. [Reference 97 — Several messages in one call: `recv_many`](#reference-97--several-messages-in-one-call-recv_many)
98. [Reference 98 — Stable file id: `file_handle`](#reference-98--the-stable-id-of-a-file-file_handle)
99. [Reference 99 — Setting the robust futex list: `set_robust_list`](#reference-99--installing-the-list-of-stable-futexes-set_robust_list)
100. [Reference 100 — Waiting on several descriptors with `epoll`](#reference-100--waiting-on-several-descriptors-with-epoll)
101. [Reference 101 — Copy-free writing into a pipe with `vmsplice`](#reference-101--copyless-writing-in-a-pipe-with-vmsplice)

## Step 1 — Before starting: build and run

GhOGhNOOS builds itself; apart from the system shell for running the commands below it needs no other tool. On Linux x86-64:

```bash
bash scripts/build.sh        # ساخت bin/ghoghnoos
bin/ghoghnoos run hello.gh   # اجرا
bin/ghoghnoos check hello.gh # فقط بررسی: آیا برنامه درست است؟
```

A program file has the `.gh` extension. Every line that starts with `#` is a **comment**: the computer ignores it, a human reads it.

---

## Step 2 — How to read errors

The error message gives the exact place (line), the reason, and the right way. Three real samples:

```ghoghnoos
let n = 3
print(m)
```
```text
error [line 2]: Variable «m» is not defined
```

This error says that on line 2 you used a name that is defined nowhere (here `m`). The right way: `print(n)`.

On text you write both a method and a function: `t.len()` and `len(t)` both give the character count and `byte_len(t)` the byte count; `t.is_empty()` also says whether the text is empty.

```ghoghnoos
fn greet(mark: Str = "!", name: Str) -> Str:
    return name + mark
```
```text
error [line 1]: A parameter without a default cannot follow a parameter with a default
```

That means a default parameter must come last; the right order is `fn greet(name: Str, mark: Str = "!")` (reference 365).

```ghoghnoos
let pi = 3.14
print(pi * 2)
```
```text
error [line 2]: The operand types differ: Float and Int (there is no automatic conversion; use int() or float())
```

The message itself gives the fix: `pi * float(2)`.

If you want the messages in English pass `--lang en`, and for tools `--diag=lines` so the error comes as `error:LINE: message`.

---

## Step 3 — Tools (command line)

| Command | What it does |
|---|---|
| `ghoghnoos run f.gh` | Type check, build code and run |
| `ghoghnoos interp f.gh` | Run with the interpreter (no code build) |
| `ghoghnoos check f.gh` | Syntax and type check only |
| `ghoghnoos build f.gh` | Build a native executable (machine code) |
| `ghoghnoos watch f.gh -o out` | Watch the main file and modules; rebuilds on every change |
| `ghoghnoos tokens f.gh` | Show tokens (for understanding the syntax) |
| `ghoghnoos ast f.gh` | Show the syntax tree |
| `ghoghnoos builtins` | List builtin functions |
| `ghoghnoos version` | Version |

When everything is right `check` says: `درست است: خطایی پیدا نشد` and returns code 0.

`run` and `build` both use the native code generator (machine code); `interp` uses the interpreter. So anything the native code generator does not support does not run with `run` either: the "unsupported" message appears and the exit code is 3. Today the only such thing is `Dynamic` (step 34).

---

## Step 4 — First program

A program runs from top to bottom. `print` writes something on the screen and puts several values side by side with a space.

```ghoghnoos
# اولین برنامهٔ من
print("سلام، ققنوس!")
let name = "دانشجو"
print("خوش آمدی", name)
for i in 1..4:
    print(i, "×", i, "=", i * i)
```
```text
سلام، ققنوس!
خوش آمدی دانشجو
1 × 1 = 1
2 × 2 = 4
3 × 3 = 9
```

Three important things in these 6 lines:

1. **Indentation is meaningful.** The `print(...)` line under `for` is four spaces further in, meaning it is the "loop body". Without indentation you get an error.
2. `1..4` means 1 up to before 4: **1, 2, 3**. The last number is not inside the range.
3. `print` glues several things with a space; you do not need to add the space yourself.

---

## Step 5 — Variable, condition, loop

`let` makes a name that **cannot change again**; `var` a name that can be changed. This split helps you
not accidentally change something that should not change.

```ghoghnoos
let age = 20          # ثابت
var score = 10        # متغیر
score = score + 5

if score > 12:
    print("قبول")
elif score > 5:
    print("مرزی")
else:
    print("رد")

var n = 3
while n > 0:
    print("شمارش", n)
    n = n - 1

let xs = [3, 1, 4]
for x in xs:
    print("عضو", x)

let text = "ققنوس"
print(len(text), byte_len(text))
```
```text
قبول
شمارش 3
شمارش 2
شمارش 1
عضو 3
عضو 1
عضو 4
5 10
```

- `len(text)` gives the **character** count (5), `byte_len(text)` the **byte** count (10): each Persian character is 2 bytes.
- `if` / `elif` / `else` and `while` are what you know from mathematics: a condition, then a nested body.
- You can loop over strings too: `for ch in text:` gives one character each time.

Types in GhOGhNOOS are explicit and there is no automatic conversion:

| Type | Example | Conversion |
|---|---|---|
| `Int` | `42`, `-7` | `int("123")` |
| `Float` | `3.14` | `float(2)` |
| `Str` | `"سلام"` | `str(7)` |
| `Bool` | `true`, `false` | — |

```ghoghnoos
let pi = 3.14
print(pi, pi * float(2), int(pi))
print(7 / 2, 7 % 2, float(7) / float(2))
```
```text
3.14 6.28 3
3 1 3.5
```

`7 / 2` on integers is integer division (3); for a floating-point result both sides must be `Float`.

---

## Step 6 — Function

A function is "work that has a name". It takes input, does its work, and gives output. A function can call itself (recursion).

```ghoghnoos
fn square(x: Int) -> Int:
    return x * x

fn fact(n: Int) -> Int:
    if n <= 1:
        return 1
    return n * fact(n - 1)

print(square(7))
print(fact(5))
```
```text
49
120
```

- `fn` defines the function; `x: Int` means "an input named x of type integer"; `-> Int` means the output is an integer.
- `return` ends the function's work and returns a value.
- The last parameter can have a default value: `fn greet(name: Str, mark: Str = "!")`; then `greet("علی")` uses the default, and `greet("علی", "؟")` or `greet("علی", mark: "؟")` gives a new value (reference 365).

---

## Step 7 — Global constant: const

`const` creates a **constant** value; once defined, no one can change it. The difference from `global` is this:

| Keyword | Mutable? | Where it is useful |
|---|---|---|
| `const` | No; reassigning is a compile error | The program's fixed numbers and strings: a limit, a version, a name |
| `global` | Yes | Counters and state that all functions see |

```ghoghnoos
const PI2: Int = 314
const app = "ققنوس"
const greeting: Str = app + " " + "خوش آمدی"

fn radius_box(r: Int) -> Int:
    return r * PI2

print(greeting)
print(radius_box(2))
```
```text
ققنوس خوش آمدی
628
```

- You can write the type (`PI2: Int`) or leave it out (`app`), in which case it is inferred from the value.
- The value of `const` must be a **constant expression**: a number, a string, a bool, or a combination of them with operators — for example `3 * 4` or `"gh" + "-" + "205"`.
  Calling a function in a `const` value is not allowed yet (`comptime` is on the roadmap and not implemented yet).
- A `const` can rely on an earlier `const` of its own, but not on a constant defined **after** it.
- `N = 4` on a `const` is a compile error: "the global constant 'N' cannot be changed".

---

## Step 8 — if and match as a value

In GhOGhNOOS `if` and `match` are not only statements; they also **produce a value**. That means you can put their result directly in a `let`,
in a `return`, or inside `+`, and write one readable expression instead of several assignment lines.

Shape rule: branches are written with `:` and indentation, and **the value of each branch is its last expression**.

```ghoghnoos
enum Light:
    Red
    Yellow
    Green

fn wait_time(l: Light) -> Int:
    return match l:
        Red:
            30
        Yellow:
            3
        Green:
            0

fn label(n: Int) -> Str:
    let word = if n < 0:
        "منفی"
    elif n == 0:
        "صفر"
    else:
        "مثبت"
    return word

print(wait_time(Light.Red), wait_time(Light.Yellow), wait_time(Light.Green))
print(label(-5), label(0), label(7))
```
```text
30 3 0
منفی صفر مثبت
```

- `enum Light` in the sample only creates a few variants for opening the `match`; we see `enum` and its variants in full in step 17.
- `if` in value position must have an `else`; otherwise the compiler says "if in expression position must have an else branch".
- All branches must be **of the same type**: `1` and `"s"` in two branches give the error "if branches must have the same type".
- `match` in value position must be exhaustive like the statement form; either all variants or `_`.
- `return` and `break` are not allowed inside a value branch; use the statement form of `if`/`match` for that.
- Since the branch ends by indentation, do not write the expression form **inside parentheses** (`f(if ...)` does not work); first bind it in a `let`, then pass it.

---

## Step 9 — Character: Char

A single character is not a string: the type is `Char`. It comes in single quotes and is **always a Unicode scalar**, so a Persian letter is a full character too.

```ghoghnoos
let letter = 'ق'
let quote = '\''
let heart = '\u{2764}'
print(letter, quote, heart)
print(ord(letter), chr(65))
```
```text
ق ' ❤
1602 A
```

- `ord(c)` gives the character's Unicode code and `chr(n)` builds a character from a code.
- Special characters in single quotes: `'\n'`, `'\t'`, `'\''`, `'\\'`, and the form `'\u{2764}'` for any code you like. A code outside the Unicode range or a surrogate half is a compile error.

A string is a list of characters; `s[i]` gives a character (not a byte), and `for c in s` walks it character by character:

```ghoghnoos
let word = "ققنوس"
print(len(word), word[0], word[4])

for c in word:
    print(ord(c))
```
```text
5 ق س
1602
1602
1606
1608
1587
```

- `len` on a string counts characters, not bytes; `"ققنوس"` has five characters although it takes more bytes on disk.
- `match` works on characters too, so telling a character class is simple. String + character is also a string:

```ghoghnoos
let word = "ققنوس"
match word[0]:
    'ق':
        print("حرف اول قاف است")
    _:
        print("حرف اول چیز دیگری است")
print("کلمه: " + word[1])
```
```text
حرف اول قاف است
کلمه: ق
```

---

## Step 10 — Tuple: tuple

Sometimes several values must travel together without building a `struct` for them: coordinates, a key/value pair,
the result of a function that returns both quotient and remainder. For this there is the **tuple**: `(17, 5)`.

```ghoghnoos
let p = (17, 5)
print(p)
print(p.0, p.1)

let (a, b) = p
print(a + b)
```
```text
(17, 5)
17 5
22
```

- Tuple components are read with a dot and a number: `p.0` is the first component, `p.1` the second. Numbering starts at zero.
- `let (a, b) = p` unpacks both components at once; you do not need two separate lines.
- A tuple's size is part of its type: `(Int, Int)` and `(Int, Int, Int)` are two different types.

A function can return a tuple, and this is the most natural way to return two results from one function:

```ghoghnoos
fn divmod(n: Int, d: Int) -> (Int, Int):
    return (n / d, n - (n / d) * d)

let (q, r) = divmod(17, 5)
print(q, r)
```
```text
3 2
```

In `match` you can also pattern-match on a tuple, and `for` unpacks it too, so walking pairs stays readable:

```ghoghnoos
let rows = [(1, "یک"), (2, "دو")]
for (n, name) in rows:
    print(n, name)

match (1, "الف"):
    (0, _):
        print("صفر")
    (1, label):
        print("یک " + label)
    _:
        print("چیز دیگر")
```
```text
1 یک
2 دو
یک الف
```

- A tuple pattern can hold both a constant value (`0`) and a fresh name (`label`); put `_` for a component you do not use.
- `match` on a tuple, like the other types, must be exhaustive: all variants or a `_` branch.
- `_` inside a tuple pattern does not bind a name; nothing is bound in that branch under that name.
- A tuple is a value, so it compares component by component: `(1, 2) == (1, 2)` is true.

---

## Step 11 — Slice: xs[a..b]

A slice returns a piece of an array or string. The range is **half-open**: `xs[a..b]` goes from cell `a` up to but not including `b`.
You can also omit one bound: `xs[..b]` from the start, `xs[a..]` to the end.

```ghoghnoos
let xs = [10, 20, 30, 40, 50]
print(xs[1..3])
print(xs[..2])
print(xs[3..])
print(xs[1..=3])
```
```text
[20, 30]
[10, 20]
[40, 50]
[20, 30, 40]
```

- `xs[1..3]` gives cells 1 and 2; cell 3 is not in the range.
- `1..=3` is a closed range and includes cell 3.
- Slicing an array gives a new array; changing it does not change the original array.

Slicing works on strings too and counts by **character**, not byte; so Persian text is cut correctly:

```ghoghnoos
let s = "سلام دنیا"
print(s[0..4])
print(s[5..])
print(s[1..3])
```
```text
سلام
دنیا
لا
```

Bounds outside the range are clipped and a reversed range becomes empty; the program does not crash:

```ghoghnoos
let xs = [1, 2, 3]
print(xs[2..9])
print(xs[2..1])
print(xs[0..3].len())
```
```text
[3]
[]
3
```

- Slicing only makes sense on arrays and strings; on a number or struct it is a type error.
- The bounds must be `Int`.

---

## Step 12 — Type conversion: as

GhOGhNOOS does no automatic type conversion: adding an `Int` to a `Float` is an error. When you really want a conversion, write it explicitly:

```ghoghnoos
let n = 7
print(n as Float)
print(n as Float / 2.0)

let f = 3.99
print(f as Int)
print((f / 2.0) as Int)
```
```text
7.0
3.5
3
1
```

- `n as Float` converts the integer to a floating-point number.
- `f as Int` truncates toward **zero**, not to the nearest: `3.99` becomes `3` and `-3.99` becomes `-3`.

```ghoghnoos
print((-3.99) as Int)
print(2.5 as Int)
print(0.99 as Int)
print(1.0 as Int)
```
```text
-3
2
0
1
```

Chained conversion is allowed, and `as` binds tighter than `+` and `*`; so put parentheses around an expression whose result you want to convert:

```ghoghnoos
let x = 5
print(x as Float as Int)
print((x as Float) * 2.0)
print(x as Float == 5.0)

let a = 2
let b = 3
print((a + b) as Float)
print(-a as Float)
```
```text
5
10.0
true
5.0
-2.0
```

- `x as Float as Int` is read left to right.
- `a + b as Float` means `a + (b as Float)`, and since the two sides of `+` differ it is a type error; the correct form is `(a + b) as Float`.
- Conversion exists only between `Int` and `Float`. `as` on a string or to a string gives the error "the as operator is not defined for type ..."; use `str(x)` for strings.

---

## Step 13 — Multi-line anonymous function

An anonymous function (closure) is the short form of a function written in place. Until now it could hold only one expression; now if you break the line after `=>` and write the body indented, the body takes several statements and **the value of the last expression** is the output:

```ghoghnoos
let k = 10
let add = (x: Int) =>
    let y = x + k
    y * 2
print(add(3))
print(add(5))
```
```text
26
30
```

- `x` is the parameter and `k` is taken from outside.
- `y * 2` is the last statement, so that is what is returned; no `return` needed.
- The output type comes from the type of the last expression (`Int` here).

The environment is copied when the function is **created** (D-050): if the outer variable changes later, the function still sees the old value:

```ghoghnoos
var g = 1
let hold = () =>
    g + 100
g = 50
print(hold())
```
```text
101
```

Inside the body you can write local variables, loops and even another anonymous function:

```ghoghnoos
let count = (limit: Int) =>
    var i = 0
    while i < limit:
        i += 1
    i
print(count(7))
```
```text
7
```

- A one-line body like `(n: Int) => n + 1` works as before; the block form applies only when a new line follows `=>`.
- The body must have at least one statement and its last statement must be an expression, not a `return`; the same rule as `if` branches in value position.

---

## Step 14 — String formatting: width, precision, base and separator

Inside `\{...}` you can put a `:` after the expression and ask for a format: `\{expr:spec}`. The parts of spec are, in this order,
and all of them are optional:

```
[[fill]align][sign][#][0][width][,][.precision][type][p]
```

- `align` is one of `<` (left), `>` (right) and `^` (center); the character before it is the fill character, as in `*<8`.
- `sign` with `+` prints the plus sign too.
- `#` adds the base prefix: `0x`, `0o`, `0b`.
- `0` pads with zeros up to the requested width.
- `width` is the minimum width; a longer value is not cut.
- `,` inserts a thousands separator.
- `.precision` is the number of fractional digits for `f` and `e`, and the number of characters for text.
- `type` is one of `d x X o b` (integers), `f e` (floating point) and `s` (text).
- `p` at the end writes the digits in Persian.

Width is counted in characters, not bytes; so Persian text aligns correctly too:

```ghoghnoos
let n = 42
print("[\{n:04}]")
print("[\{n:+}]")
print("[\{n:#06x}]")
print("[\{n:#010b}]")
print("[\{-42:05d}]")
```
```text
[0042]
[+42]
[0x002a]
[0b00101010]
[-0042]
```

```ghoghnoos
let name = "ققنوس"
print("[\{name:>8}]")
print("[\{name:^8}]")
print("[\{name:*<8}]")
print("[\{"abcdef":.3}]")
```
```text
[   ققنوس]
[ ققنوس  ]
[ققنوس***]
[abc]
```

Separator, fractional precision and scientific notation:

```ghoghnoos
let price = 1234567
let ratio = 0.000123
print("\{price:,}")
print("\{1234.5:,.2f}")
print("\{ratio:e}")
print("\{ratio:.2e}")
```
```text
1,234,567
1,234.50
1.230000e-04
1.23e-04
```

`p` turns the digits Persian and puts the decimal point and separator in Persian form too:

```ghoghnoos
let total = 1234567
print("\{total:,p}")
print("\{1234.5:,.2fp}")
print("\{42:p}")
```
```text
۱٬۲۳۴٬۵۶۷
۱٬۲۳۴٫۵۰
۴۲
```

A floating-point number without `.precision` and without `f`/`e` prints in its shortest form; `,` only adds a separator and
does not change the value:

```ghoghnoos
print("\{12.3456}")
print("\{12.3456:,}")
print("\{12.3456:.2f}")
```
```text
12.3456
12.3456
12.35
```

An invalid format, or one incompatible with the value's type, is a compile-time error: `\{n:08.3q}` and `\{name:x}` both stop with
"the format '...' is invalid", and a type with no format at all (like a struct) gets the message "formatting is not
defined for type '...'".

---

## Step 15 — Bytes and text: `Bytes` and `Str`

Until now every text you saw was a `Str`: valid text on which `len` gives the number of **characters**. But some data is not text;
they are raw bytes (an HTTP response body, a binary file's content, the result of `read_raw`). For this there is a separate type: `Bytes`.
The difference between the two types is only in the type system, not in memory: `bytes(s)` copies nothing and returns the same string with the `Bytes` type.

```ghoghnoos
let s = "ققنوس"
print(len(s))
print(bytes_len(bytes(s)))
```
```text
5
10
```

`len` counts characters and `bytes_len` counts bytes; "ققنوس" has five characters and each Persian character is two bytes.

`bytes_slice(b, start, count)` takes `count` bytes starting at byte `start` (if it passes the end, it is cut short to the end).
The result is `Bytes`; to get back to text you need `text()`, which checks the bytes' content:

```ghoghnoos
let b = bytes("سلام")
print(bytes_len(b))
print(text(bytes_slice(b, 0, 2)))
print(text(bytes_slice(b, 2, 4)))
```
```text
8
س
لا
```

`Bytes` has the `is_empty()` method like text and lists, so "is it empty?" has one form and need not be tested with `bytes_len(b) == 0`:

```ghoghnoos
let b = bytes("ققنوس")
print(b.is_empty())
print(bytes("").is_empty())
print(bytes_slice(b, 0, 0).is_empty())
```
```text
false
true
true
```

Cutting through the middle of a character gives invalid text and `text()` rejects it:

```ghoghnoos
let b = bytes("سلام")
print(text(bytes_slice(b, 1, 2)))
```
```text
runtime error [line 2]: invalid conversion
```

The rule is one-way: text is always valid bytes, so a `Str` can stand where `Bytes` is expected (like `head("ققنوس")` below);
but a `Bytes` cannot be given as `Str` without `text()` — the compiler stops it, not the runtime:

```ghoghnoos
fn head(b: Bytes) -> Bytes:
    return bytes_slice(b, 0, 2)

print(text(head("ققنوس")))
```
```text
ق
```

```ghoghnoos
let b = bytes("x")
let s: Str = b
print(s)
```
```text
error [line 2]: The declared type Str does not match the value type Bytes
```

Summing up the four functions: `bytes(Str) -> Bytes`, `text(Bytes) -> Str` (with UTF-8 checking), `bytes_len(Bytes) -> Int`,
and `bytes_slice(Bytes, Int, Int) -> Bytes`. For byte-level work on a text there are also `byte_len`, `byte_at` and `byte_slice`,
which return `Str`; when you want the type "this is bytes, not text" to show in a function's signature, choose `Bytes`.

---

## Step 16 — Structured data

A `struct` bundles several related values into one package. `impl` adds behaviour to that package. An array is an ordered list and
functions like `map` and `filter` work on it.

```ghoghnoos
struct Point:
    x: Int
    y: Int

impl Point:
    fn norm1(self) -> Int:
        return self.x + self.y

let p = Point(x: 3, y: 4)
print(p.x, p.y, p.norm1())

let nums = [1, 2, 3, 4, 5]
print(nums.map((n) => n * 2))
print(nums.filter((n) => n % 2 == 1), nums.sorted())

var ages: Map[Str, Int] = {"سارا": 31}
ages["رضا"] = 28
print(ages["رضا"], len(ages))
```
```text
3 4 7
[2, 4, 6, 8, 10]
[1, 3, 5] [1, 2, 3, 4, 5]
28 2
```

- `self` means "this very package". `p.norm1()` calls the method on `p`.
- `(n) => n * 2` is a **closure**: a small function written in place.
- `Map` is a "key → value" table: `ages["رضا"]`.

On arrays you have: `len`, `push`, `sorted`, `reversed`, `slice`, `concat`, `join`, `contains`, `index_of`,
`map`, `filter`, `reduce`, `any`, `all`, `find`.

---

## Step 17 — enum, match and Option

An `enum` means "one of several variants". `match` opens the variant and writes each case separately; the compiler makes sure
no variant is missed. `Option` means "maybe a value, maybe nothing": `Some(x)` or `None`.

```ghoghnoos
enum Shape:
    Circle(r: Int)
    Rect(w: Int, h: Int)

fn area(s: Shape) -> Int:
    match s:
        Circle(r):
            return 3 * r * r
        Rect(w, h):
            return w * h

fn first_big(xs: [Int]) -> Option[Int]:
    for x in xs:
        if x > 10:
            return Some(x)
    return None

print(area(Shape.Circle(r: 2)), area(Shape.Rect(w: 2, h: 5)))
match first_big([4, 8, 15]):
    Some(v):
        print("اولین بزرگ:", v)
    None:
        print("نیست")
```
```text
12 10
اولین بزرگ: 15
```

`Option` takes the place of "returning 0 or -1 as an error sign": either you have a value, or you explicitly have `None`.

---

## Step 18 — Result and `?`

`Result` is for work that **can fail** and whose failure has a reason: `Ok(value)` or `Err(reason)`.

```ghoghnoos
fn half(x: Int) -> Result[Int, Str]:
    if x % 2 != 0:
        return Err("فرد است")
    return Ok(x / 2)

fn quarter(x: Int) -> Result[Int, Str]:
    let h = half(x)?
    return half(h)

match quarter(8):
    Ok(v):
        print("ربع:", v)
    Err(msg):
        print("خطا:", msg)

match quarter(6):
    Ok(v):
        print("ربع:", v)
    Err(msg):
        print("خطا:", msg)
```
```text
ربع: 2
خطا: فرد است
```

The `?` mark means: "if it is `Err`, return this same error from my function too; if it is `Ok`, give the value." With this
you do not write layer upon layer of error checking.

---

## Step 19 — Splitting text: `split` and the division remainder: `%=`

You break a text into pieces with a separator; the result is a list of strings and each piece is read with `[number]`.
An empty separator means "every character separate":

```ghoghnoos
let words = "ساده،کوتاه،روشن".split("،")
print(len(words), words[0], words[2])
print("abc".split(""))
var n: Int = 23
n %= 5
print(n)
```
```text
3 ساده روشن
["a", "b", "c"]
3
```

Rules:

- `split` counts the separator **consecutively**: `"a,,b".split(",")` gives three pieces with an empty middle piece.
- The pieces are of the same kind as the text: spaces are preserved, so if the separator has spaces, the pieces have them too.
- An empty separator splits the text into characters: `"abc".split("")` gives `["a", "b", "c"]`.
- `%=` is like `+=` and `-=`: `n %= 5` is the same as `n = n % 5` and keeps the remainder.

---

## Step 20 — Text lines and joining: `lines` and `join`

`lines` separates a text's lines and `join` glues a list of strings together with a separator; these two
are exactly inverse to each other and a round trip through them does not change the text:

```ghoghnoos
let text = "سلام\nدنیا"
let ls = text.lines()
print(len(ls), ls[0], ls[1])
print(ls.join(" / "))
print(["زرد", "سبز"].join("، "))
print("یک\n".lines())
```
```text
2 سلام دنیا
سلام / دنیا
زرد، سبز
["یک", ""]
```

Rules:

- `lines` breaks wherever it sees `\n`; text ending with `\n` has one empty last line, and empty text gives one empty line.
- `join` works on a list of strings and puts the separator only **between** pieces, neither first nor last.
- `lines` and `join("\n")` are inverses: `text.lines().join("\n")` is the same `text`.

---

## Step 21 — Loop with index: `for i, v in xs`

The most repeated syntactic form until today was `for i in 0..len(xs):`; 259 times in the GhOGhNOOS code itself. Now the same job
is written with one shorter line and without `len`: write two names, the first for the index and the second for the element itself.

```ghoghnoos
let xs = [10, 20, 30]
for i, v in xs:
    print("\{i}:\{v}")
for i, ch in "قنو":
    print("\{i}\{ch}")
for i, v in xs:
    if i == 1:
        continue
    print(v)
```
```text
0:10
1:20
2:30
0ق
1ن
2و
10
30
```

Rules:

- The order of the names matters: first the index, then the element; `for v, i in xs` is not the same as `for i, v in xs`.
- The index starts at zero and is an `Int`; `continue` neither advances nor skips the index.
- It works on lists, `Map` and text; on anything else (for example a type with its own `next`) it gives a clear error,
  because they give no position: `for با اندیس فقط روی فهرست، Map و متن ممکن است`.
- The simple `for i in xs` is untouched; this form only makes sense when you write two names.
- Pairs unpack there too: `for i, (a, b) in ps` gives both the index and the pair's two elements — like `for (a, b) in ps`.

```ghoghnoos
let ps = [(1, "الف"), (2, "ب")]
for i, (n, s) in ps:
    print("\{i}: \{n} \{s}")
```
```text
0: 1 الف
1: 2 ب
```

---

## Step 22 — Unwrapping in one statement: `if x is Some(v)`

The next most repeated form in the GhOGhNOOS code itself was the two-branch `match` for unwrapping an `Option`: 108 places. Now the same job
is one statement: compare the value with a pattern, and if it fits, name its inside right there.

```ghoghnoos
fn where_of(xs: [Int], want: Int) -> Option[Int]:
    for i, v in xs:
        if v == want:
            return Some(i)
    return None

if where_of([4, 5, 6], 5) is Some(i):
    print("یافت شد در \{i}")
else:
    print("نبود")
if where_of([4, 5, 6], 9) is Some(i):
    print("یافت شد در \{i}")
else:
    print("نبود")
```
```text
یافت شد در 1
نبود
```

Rules:

- The right side of `is` is a pattern of the same language, so `Some(v)`, `None`, `Ok(v)` and `Err(e)` all work, and any name you
  write in the pattern lives only inside that block.
- `else` is optional; its absence means "otherwise nothing".
- `elif` also works and as always is only evaluated when the previous branch did not fit — even if the `elif` itself
  has an `is` condition; wherever the chain ends, it is a `match` all the way down:

```ghoghnoos
fn grade(n: Int) -> Option[Str]:
    if n > 90:
        return Some("الف")
    if n > 50:
        return Some("ب")
    return None

if grade(10) is Some(g):
    print("اول \{g}")
elif grade(60) is Some(g):
    print("دوم \{g}")
else:
    print("هیچ")
```
```text
دوم ب
```

- If the type does not have that variant (for example comparing an `Int` with `Some`) you get the same variant-counting error,
  not undefined behaviour.
- This form adds nothing to the language that `match` could not do; it only writes the same meaning in one line.

---

## Step 23 — Lists of lists: `gh.lists`

The loop whose whole tension is "add an element to the new list" was repeated 322 times in the GhOGhNOOS code itself.
The `gh.lists` library says the same three jobs in one statement and does not touch the input list:

```ghoghnoos
import gh.lists

let nums = [1, 2, 3, 4]
print(map_all(nums, (n) => n * 2))
print(keep_if(nums, (n) => n % 2 == 0))
print(fold_all(nums, 0, (a, b) => a + b))
print(any_of(nums, (n) => n > 3), all_of(nums, (n) => n > 3))
```
```text
[2, 4, 6, 8]
[2, 4]
10
true false
```

Rules:

- `map_all` converts every element and the new list's type comes from the function itself (`Int` to `Str` is allowed too).
- `keep_if` keeps only the elements for which the condition is true; `fold_all` takes the list from a starting value
  to a single value.
- `any_of` and `all_of` give a short answer; on an empty list `all_of` is true (there is nothing to reject).
- All three work with a normal function and an anonymous function, and give the same result in the interpreter and the native binary.

---

## Step 24 — Empty or not: `is_empty`

The question "is there something inside?" was written 299 times in the GhOGhNOOS code itself as `len(x) == 0` or `len(x) > 0`.
Now the container itself answers, without counting:

```ghoghnoos
let nums = [1, 2, 3]
print(nums.is_empty(), nums.filter((n) => n > 9).is_empty())
let empty: [Int] = []
print(empty.is_empty())
let counts = {"fa": 3}
print(counts.is_empty())
let title = ""
print(title.is_empty(), "ققنوس".is_empty())
```
```text
false true
true
false
true false
```

Rules:

- It works on a list, a map and text and the answer is a `Bool`; on anything else (like a number) it gives a clear error, not an internal one.
- "Empty" means zero elements; `[]`, `{}` and `""` are empty.
- `x.is_empty()` is the same as `len(x) == 0`, so wherever you wanted the condition reversed write `not x.is_empty()`.
- On text, `.len()` and `.is_empty()` are both methods and give the same result in the interpreter and the native binary.

---

## Step 25 — First and last element: `first()` and `last()`

Writing `xs[0]` and `xs[len(xs) - 1]` has two problems: the second involves arithmetic, and both explode on an empty list.
`first()` and `last()` both give an `Option`, so being empty is part of the answer, not a crash:

```ghoghnoos
let parts = ["سر", "میانه", "پایان"]
if parts.first() is Some(v):
    print("اول:", v)
if parts.last() is Some(v):
    print("آخر:", v)
let none: [Char] = []
print(none.first().is_none(), none.last().is_none())
```
```text
اول: سر
آخر: پایان
true true
```

Rules:

- The output is `Option[T]`: `Some(element)` or `None`. Open it with `if ... is Some(v)` (step 22) or with `unwrap_or`.
- An empty list gives `None`; there is no run-time error.
- These are methods, not free functions: `parts.last()` is correct and `last(parts)` is not a name. (Unlike `len`, which has both forms.)

---

## Step 26 — Safe index: `get(i)`

`xs[i]` throws the program down when `i` is out of range. `xs.get(i)` gives the same element, but when the index is not there
the answer is `None` — so bounds become part of the logic, not something to forget:

```ghoghnoos
let days = ["شنبه", "یکشنبه"]
print(days.get(1))
if days.get(0) is Some(v):
    print("پیدا شد:", v)
print(days.get(5).unwrap_or("نیست"))
```
```text
Some("یکشنبه")
پیدا شد: شنبه
نیست
```

Rules:

- The output is `Option[T]`: `Some(element)` or `None`. A negative index also gives `None`, not an error.
- For a default value use `unwrap_or`, and to open it with a condition use `if ... is Some(v)`.
- `get` is in the same family as `first()`/`last()` (step 25): all three bring "maybe not there" into the signature.
- On a map, `m.get(k, default)` has a different meaning (earlier steps), so the name is the same but each container has its own contract.

---

## Step 27 — struct and impl with a type parameter

A `struct` can leave its type open: `Meter[T]` means "a Meter package that can hold any type inside".
When you write `impl` on such a structure, the target's type parameters reach the methods themselves and you do not need to write them again.

```ghoghnoos
struct Meter[T]:
    v: T

impl Meter[T]:
    fn wrap(self, x: T) -> Meter[T]:
        return Meter(v: x)
    fn get(self) -> T:
        return self.v

struct Pair[A, B]:
    first: A
    second: B

impl Pair[A, B]:
    fn flipped(self) -> Pair[B, A]:
        return Pair(first: self.second, second: self.first)

let m = Meter(v: 12)
print(m.get(), m.wrap(30).get())
let p = Pair(first: 1, second: "one")
print(p.flipped())
```
```text
12 30
Pair(first: "one", second: 1)
```

- In `impl Meter[T]`, the name `T` inside each method is a type parameter; `wrap` takes the same `T` and returns it.
- `Pair[A, B]` has two parameters and `flipped` swaps them: the output is `Pair[B, A]`.
- When building a value, types are inferred from the values: `Meter(v: 12)` means `Meter[Int]`.

---

## Step 28 — Advanced patterns: guard, range and `|`

Three tools make `match` stronger: a **guard** (`if` after the pattern), a **range** (`1..9` and `10..=99`) and **several patterns with `|`**.
A guard can look at the names the pattern bound; if its condition fails, the same value goes to the next branch.

```ghoghnoos
enum Shape:
    Rect(w: Int, h: Int)
    Circle(r: Int)

fn describe(s: Shape) -> Str:
    match s:
        Rect(w, h) if w == h:
            return "square"
        Rect(w, h):
            return "rect"
        Circle(0) | Circle(1):
            return "small"
        Circle(r):
            return "circle"

fn grade(n: Int) -> Str:
    return match n:
        0:
            "zero"
        x if x < 0:
            "negative"
        1..9:
            "digit"
        10..=99:
            "two digits"
        x:
            "big"

fn tag(n: Int) -> Str:
    return match n:
        v @ 0:
            "zero"
        v @ 1..9:
            "digit of " + str(v)
        v:
            "big " + str(v)

print(describe(Shape.Rect(w: 2, h: 2)), describe(Shape.Circle(r: 1)), describe(Shape.Circle(r: 7)))
print(grade(-4), grade(5), grade(42), grade(1000))
print(tag(0), tag(3), tag(50))
```
```text
square small circle
negative digit two digits big
zero digit of 3 big 50
```

- `a..b` is a half-open range (b is not included) and `a..=b` includes both ends; both work on numbers and characters (`'a'..'f'`).
- In a `|` branch, all patterns must bind **the same names** (for example `Circle(0) | Circle(1)` binds no name).
- `v @ 0` puts the whole matched value into `v` and comes only on a simple name; it combines with a range too: `v @ 1..9`.
- The order of branches matters: `0` comes before `x if x < 0` so that zero does not go to the negative branch.

A `struct` pattern comes with field names too and can nest inside an enum variant:

```ghoghnoos
struct Point:
    x: Int
    y: Int

fn quadrant(p: Point) -> Str:
    return match p:
        Point(x: 0, y: 0):
            "origin"
        Point(x: 0, y: y1):
            "y axis " + str(y1)
        Point(x: x1, y: 0):
            "x axis " + str(x1)
        Point(x: x1, y: y1):
            "point " + str(x1) + "," + str(y1)

fn unwrap(s: Option[Point]) -> Str:
    return match s:
        Some(Point(x: 0, y: y1)):
            "zero-x " + str(y1)
        Some(Point(x: x1, y: y1)):
            "at " + str(x1) + "," + str(y1)
        None:
            "none"

print(quadrant(Point(x: 0, y: 0)), quadrant(Point(x: 0, y: 4)), quadrant(Point(x: 3, y: 0)), quadrant(Point(x: 2, y: 5)))
print(unwrap(Some(Point(x: 0, y: 7))), unwrap(Some(Point(x: 2, y: 5))), unwrap(None))
```
```text
origin y axis 4 x axis 3 point 2,5
zero-x 7 at 2,5 none
```

- In a `struct` pattern each field's name comes before its value; a field whose name is not written behaves like `_` (`Point(x: 0)` tests only `x`).
- Nested patterns are allowed: `Some(Point(x: 0, y: y1))` and `Some(Circle(r))`; a guard works on the names of that branch too.

---

## Step 29 — enum with a type parameter

Like a `struct`, an `enum` can leave its type open too. `Opt[T]` means "either it has a value of T, or it does not".

```ghoghnoos
enum Opt[T]:
    Some(value: T)
    None

fn has[T](o: Opt[T]) -> Str:
    match o:
        Some(x):
            return "some"
        None:
            return "none"

let a = Opt.Some(value: 5)
let b: Opt[Int] = Opt.None
print(a, b, has(a), has(b))
```
```text
Some(5) None some none
```

- `Opt.None` without a type annotation does not know what `T` is; `let b: Opt[Int] = Opt.None` says it explicitly.
- `Opt.Some(value: 5)` takes its type from the value itself: `Opt[Int]`.
- In a `match` on `Opt[Int]`, the pattern variable has the same `Int` type; so `x` can be used like a number.

---

## Step 30 — Traits with a default method

A `trait` can only declare a method (`fn name(self) -> Str`) or give a body too. A method with a body
is "default": every `impl` inherits it, and if it wants, it can override it.

```ghoghnoos
trait Greet:
    fn name(self) -> Str
    fn hi(self) -> Str:
        return "سلام " + self.name()

struct Person:
    n: Str

impl Greet for Person:
    fn name(self) -> Str:
        return self.n

enum Kind:
    Cat
    Dog

impl Greet for Kind:
    fn name(self) -> Str:
        match self:
            Cat:
                return "گربه"
            Dog:
                return "سگ"

print(Person(n: "سارا").hi())
print(Kind.Cat.hi())
```
```text
سلام سارا
سلام گربه
```

- `hi` was written once in the `trait` and works for both types (`struct` and `enum`); neither wrote `hi`.
- If an `impl` overrides a method that has a default, its own version wins.
- `impl` on an `enum` is like on a `struct`; `self` is the `Kind` value and `match self` works on its variants.

Inside `trait` and `impl`, the name `Self` means "the very type the `impl` was written for". It is useful when a method
wants to return itself:

```ghoghnoos
trait Tag:
    fn tag(self) -> Str
    fn same(self) -> Self:
        return self

struct Item:
    n: Str

impl Tag for Item:
    fn tag(self) -> Str:
        return self.n

print(Item(n: "x").same().tag())
```
```text
x
```

- `Self` in `impl Tag for Item` means `Item`; in `impl Tag for Opt[T]` it means `Opt[T]`.
- A default method can call another method of the same trait (`self.name()` and `self.tag()` above).

A type bound sits on the same trait too: `[T: Greet]` means "any type that has implemented `Greet`". This sample is accepted:

```ghoghnoos
trait Greet:
    fn hi(self) -> Str

struct Cat:
    name: Str

impl Greet for Cat:
    fn hi(self) -> Str:
        return "میو"

fn shout[T: Greet](x: T) -> Str:
    return x.hi() + "!"

print(shout(Cat(name: "پیشی")))
```
```text
میو!
```

and if you call the same function with `Int`, the bound stops it — this sample is deliberately a real error and its output is the compiler's own message:

```ghoghnoos
trait Greet:
    fn hi(self) -> Str

struct Cat:
    name: Str

impl Greet for Cat:
    fn hi(self) -> Str:
        return "میو"

fn shout[T: Greet](x: T) -> Str:
    return x.hi() + "!"

print(shout(Cat(name: "پیشی")))
print(shout(42))
```
```text
error [line 15]: Type Int does not implement trait «Greet»
```

The error is at line 15: where `shout(42)` is called, not where the function is defined. `Eq` and `Ord`, by contrast, are built-in traits and need no prelude (reference 362): `[T: Ord]` holds for Int, Float, Str, Char and their newtypes, and `[T: Eq]` for the same, plus structures and lists/options with equal elements. Comparing `a < b` on `T` without the Ord bound gives the same "the comparison operator is not defined for type T".

---

## Step 31 — Loops with a label

`while` and `for` are enough for most work, but when you have two nested loops and want to leave **both** at once, an unlabelled `break` breaks only the inner one. GhOGhNOOS therefore has labelled `loop`: `loop <label>:` runs forever and only `break` closes it.

```ghoghnoos
let grid: [[Int]] = [[1, 2, 3], [4, 5, 6]]
loop rows:
    var i = 0
    while i < len(grid):
        var j = 0
        while j < len(grid[i]):
            if grid[i][j] == 5:
                print("پیدا شد:", i, j)
                break rows
            j += 1
        i += 1

var n = 0
loop:
    n += 1
    if n >= 3:
        break
print("n =", n)
```
```text
پیدا شد: 1 1
n = 3
```

`break rows` breaks both loops, not only the inner one. `continue rows` also returns to the start of that labelled loop. The label is optional: an unnamed `loop:` is allowed too, and a plain `break` closes only the nearest loop. If you write a label that is not on any loop, the compiler gives an error before running.

---

## Step 32 — A fresh name for a type (`type`)

Sometimes you have the right type but its name is not telling: `Map[Str, Int]` is repeated everywhere and the reader does not know whether this is a "score table" or a "visit count". With `type` you make a short, telling name for the same type:

```ghoghnoos
type Meters = Int
type Table = Map[Str, Int]
type Row = [Int]

fn walk(d: Meters) -> Meters:
    return d * 2

var dist: Meters = 21
print(walk(dist))

var t: Table = {}
t["a"] = 3
t["b"] = 4
print(t["a"] + t["b"])

let r: Row = [1, 2, 3]
print(len(r))
```
```text
42
7
3
```

`type` gives only a fresh name, not a fresh type: `Meters` is the same `Int`, so `walk(21)` is fine too. The `type` line must be **before** the first place that uses the name; if you define one name twice, the compiler says "type ... is defined twice".

---

## Step 33 — A fresh type at zero cost: newtype

`type` is another name for the same type; when you want two values with a shared base **not to get mixed up any more**, build a `newtype`. `newtype Meters = Int` creates an independent type that is read only through the constructor `Meters(...)` and the `.value` field:

```ghoghnoos
newtype Meters = Int

fn walk(d: Meters) -> Meters:
    return Meters(d.value + 1)

var d = Meters(21)
print(d, walk(d).value)
```
```text
21 22
```

Because `Meters` and `Int` are two separate types, neither sits in the other's place without permission — neither `Int` where `Meters` is expected nor `Meters` where `Int` is. Both directions give a compile error: "declared type Int does not match value type Meters". So wherever a function signature wants `Meters`, it means that very concept:

```ghoghnoos
newtype Meters = Int
newtype Tag = Str

struct Step:
    size: Meters
    name: Tag

let s = Step(size: Meters(3), name: Tag("پله"))
match s.size:
    Meters(value: v):
        print("اندازه:", v)
print(s.name.value)
```
```text
اندازه: 3
پله
```

In the pattern `Meters(value: v)` the inner value is unpacked. Its cost is zero: in memory, in both engines (interpreter and native), a `Meters` is the same `Int` and printing it shows the inner value; the `newtype` name must be defined before its first use and defining it twice is an error.

---

## Step 34 — A dynamic value with an explicit boundary: Dynamic

Some data's type is not known until run time (reading from a file, user input, a server response). For this there is a `Dynamic` type, but it has an **explicit boundary**: only `dyn(x)` puts a static value inside `Dynamic`, and only `d as T` takes it out with a **run-time check**. There is no automatic conversion in either direction.

```qqi
let d = dyn(41)
print(dyn_kind(d))
let n = d as Int
print(n + 1)

let s = dyn("سلام")
print(dyn_kind(s), len(s as Str))
```
```text
Int
42
Str 4
```

`dyn_kind` gives the name of the real type inside the value (`Int`, `Float`, `Bool`, `Str`, `Array`, `Map` or a struct/enum name). If `as` does not match the real type, the program stops at that line with "invalid conversion":

```qqi
let d = dyn("متن")
print(d as Int)
```
```text
runtime error [line 2]: invalid conversion
```

And since the boundary is explicit, `Dynamic` does not enter static computation without permission: `let x: Int = dyn(5)` and `d + 1` both give compile errors.

`as` works on compound types too; the real type is checked at run time:

```qqi
struct Cell:
    v: Dynamic
    tag: Str

let d = dyn([1, 2, 3])
let xs = d as [Int]
print(len(xs), xs[0] + xs[2])

let m = dyn({"a": 1, "b": 2})
print((m as Map[Str, Int])["b"])

let c = dyn(Cell(v: dyn(7), tag: "cell"))
let cc = c as Cell
print(cc.tag, cc.v as Int + 1)

let o = dyn(Some(4))
match o as Option[Int]:
    Some(x):
        print("some", x)
    None:
        print("none")
```
```text
3 4
2
cell 8
some 4
```

`Dynamic` today works only in the interpreter; run this section's samples with `ghoghnoos interp`. `run` and `build` both call the native code generator, so both refuse explicitly: "unsupported: Dynamic (interpreter only) is not supported in the native backend yet (run with interp)" and stop with exit code 3. Only `interp` answers: on the same sample, `interp` gives zero and `run` and `build` both give three.

---

## Step 35 — What is not there yet

This list was tested with the real compiler: every item is rejected today, so if a tutorial outside writes a sample with it, that sample does not compile on this version.

- **Ranges as values.** `let r = 1..5` is rejected with "expected end of line but saw DotDot"; a range works only inside `for` and in slices (`xs[a..b]`).
- **`comptime`.** Its name is in the grammar plan, but the parser does not know it: `comptime fn ...` is rejected with "expected end of line but saw Fn".
- **Concurrency.** The keywords `async` and `spawn` are not in the parser and the language has no thread scheduler; so threads and parallel work make no sense today. `gh.os_linux` gives kernel calls, but not a thread scheduler. Do not be mistaken: the `gh.process` module has a library function named `spawn` that runs a child **process** in the background (`spawn(cmd)` and then `wait(pid)`, reference 14) — that is a process, not a thread.
- **`Dynamic` only in the interpreter.** `interp` runs it. `run` and `build` both call the native code generator, so both stop with the message "unsupported: Dynamic (interpreter only) is not supported in the native backend yet (run with interp)" and exit code 3; on one sample we tried all three commands: `interp` zero, `run` three, `build` three.
- **Native target: Linux x86-64.** The output is a static ELF64 executable for x86-64; we have no native code generator for macOS, Windows or ARM.
- **Type bounds with your own traits and two built-in traits.** `fn shout[T: Greet]` works and rejects `Int` ("type Int has not implemented trait Greet") — its executed sample is in step 30. `Eq` and `Ord` are built-in traits (reference 362): `[T: Ord]` holds for Int, Float, Str, Char and their newtypes, and `[T: Eq]` for the same plus structures and lists/options with equal elements. Comparing `a < b` on `T` without the Ord bound gives the same "the comparison operator is not defined for type T".

What **is** there — you saw two of them earlier on this path: anonymous functions (step 13) and generics with a trait bound (step 30). You will see the rest further down this page — do not look for them: the `next` protocol for `for` (step 44), `Box`/`Cell` (step 61), `Drop` for your own types (step 62), `unsafe` (step 63), and shared ownership with `gh.shared` (step 65).

The right way to work with this situation: learn everything that is there fully, and write a small test for each gap so that when it is added, that test turns green.

---

## Step 36 — File

```ghoghnoos
make_dir("/tmp/tut")
write_file("/tmp/tut/note.txt", "خط اول\nخط دوم\n")
let text = read_file("/tmp/tut/note.txt")
print(text.trim(), part_count(text, "\n"))
```
```text
خط اول
خط دوم 3
```

`\n` means "go to the next line". `part_count` counts the number of parts with the given separator (three parts: two lines and an empty last one).

---

## Step 37 — Libraries: hash

The language's own libraries come with `import gh.<name>`. Sample: the SHA3-256 hash of the text "abc".

```ghoghnoos
import gh.sha3
import gh.crypto

fn utf8(s: Str) -> [Int]:
    var out: [Int] = []
    for i in 0..byte_len(s):
        out.push(byte_at(s, i))
    return out

print(hex(sha3_256(utf8("abc"))))
```
```text
3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532
```

You can check this number with any independent SHA3-256 tool too; it is the same. The available libraries:
`gh.crypto`, `gh.sha3`, `gh.blake2`, `gh.blake3`, `gh.ed25519`, `gh.p256`, `gh.argon2`, `gh.kdf`, `gh.x509`,
`gh.tls`, `gh.json`, `gh.jpeg`, `gh.audio`, `gh.web`, `gh.deflate` (gzip/zlib compression and decompression) and `gh.zstd`.

---

## Step 38 — Libraries: JSON

Each library exposes a few small functions with clear names. `json_parse` gives an `Option[Json]` value, because broken text must be rejected; then you get a key with `json_get`, an index with `json_at`, and a value with `json_text`/`json_num`.

```ghoghnoos
import gh.json

let doc = "{\"name\": \"ققنوس\", \"year\": 1404, \"fast\": true}"
match json_parse(doc):
    Some(j):
        print(json_text(json_get(j, "name")))
        print(json_num(json_get(j, "year")))
        print(json_len(j))
    None:
        print("JSON خراب است")
```
```text
ققنوس
1404.0
3
```

`json_num` always returns `Float`, so `1404` prints as `1404.0`; `json_len` on an object is the number of keys.

---

## Step 39 — Map of the libraries

Every library uses only things the language itself has; no external package and no library needing installation is required.

- `gh.crypto` — basic hashing and cryptography: SHA-256/384/512, HMAC, HKDF, ChaCha20-Poly1305, AES-GCM, X25519, ECDSA on P-256 and P-384, RSA signature verification (PKCS#1 and PSS), and constant-time text comparison `ct_equal_text` (reference 367) and byte comparison `ct_equal_bytes` (reference 368).
- `gh.sha3` — SHA3-256/SHAKE. `gh.blake2` and `gh.blake3` — newer hashes (BLAKE3 both streaming and keyed).
- `gh.argon2` and `gh.kdf` — deriving a key from a password.
- `gh.x509` — DER/ASN.1 parsing and X.509 certificates. `gh.tls` — TLS 1.3 client.
- `gh.web` — HTTP/1.1 requests with gzip and deflate and several encoding layers (references 428 and 429) and redirect and body limit, and an `http://` or `socks5://` router from `https_proxy`/`all_proxy`; and reading web markup with `tag_name`, `tag_attr`, `markup_strip_tags` and `markup_text` (reference 430), and reading tags and stylesheets with `tag_attrs`, `markup_tags`, `tag_is_void`, `sabk_strip_comments`, `sabk_value` and `sabk_selector_split` (reference 431), and parsing declarations, style blocks and tag end with `sabk_decls`, `sabk_blocks` and `tag_end` (reference 432), and reading style rules and addresses, title and attribute values with `markup_title`, `markup_attr_values`, `sabk_rules` and `sabk_urls` (reference 433), and `@media` conditions and local style variables with `sabk_media` and `sabk_var_defs` (reference 434), selector weight and document links with `sabk_specificity` and `markup_links` (reference 435), and converting style lengths with `sabk_px` (reference 436), and checking an `@media` condition and its breakpoint with `sabk_media_match` and `sabk_media_breakpoint` (reference 437), and tag class and pseudo-selector argument with `markup_has_class` and `sabk_pseudo_arg` (reference 438), and splitting a compound selector into parts and combinators with `sabk_sel_compounds` and `sabk_sel_combinators`, checking position with `sabk_nth_match` and checking a tag's attribute with `tag_has_attr` (reference 439), and box shorthand with `sabk_box4`, reading colour with `sabk_color` and resolving a relative address with `sabk_url_join` (reference 440), and choosing a font from the page's family list with `sabk_font_style` and the chosen font's name with `sabk_font_used` (reference 441).
- `gh.json` — reading and writing JSON. `gh.jpeg` and `gh.audio` — image and audio.
- `gh.deflate` — compressing and decompressing DEFLATE/gzip/zlib. `gh.zstd` — decompressing `.zst` files.
- `gh.collections` — value-based containers: `Deque`, `Set`, `IntHeap`, `StrHeap`, `SortedIntMap`, `SortedStrMap`. `gh.iter` — lazy iterators: `range`, `skip`, `take`.
- `gh.numeric` — exact numbers: `BigInt` (an integer of any length) and `Decimal` (decimal with a fixed point), and Persian display `num_fa`/`pct_fa`.
- `gh.units` — measurement units with compile-time checking: `Meters`, `Seconds`, `Grams` and their relatives, at no run-time cost.
- `gh.math` — floating-point arithmetic: `sqrt`, `pow_f`, `abs_f`, `min_f`, `max_f`, `clamp_f`, `floor_f`, `ceil_f`, `round_f`, and trigonometry/exponential/logarithm: `exp`, `ln`, `log10`, `log2`, `sin`, `cos`, `tan`, `sin_cos`, `atan`, `atan2`, with the `Complex` type (step 55).
- `gh.rand` — deterministic pseudo-random numbers with a seed: `srand_from`, `rand_u63`, `rand_below`, `rand_int`, `rand_float`, `shuffle_i`, `seed_from_os`, `csprng_bytes` (step 56).
- `gh.mikhi` — pattern and hardening at three levels (1 to 3) and three modes (`decorative`, `security`, `both`): the pattern is built with `mikhi_seed`, `mikhi_glyphs`, `mikhi_border`, `mikhi_tile`, `mikhi_pattern`, `mikhi_animate` and `mikhi_palette`, and the hardening layer is `mikhi_rename`, `mikhi_encode`, `mikhi_lock`, `mikhi_seal` and `mikhi_build`. The pattern is decorative, so it is not on the learning path; it is covered in full in reference 78.
- `gh.time` — clock and calendar: `now_ms`, `mono_us`, `DateTime`, `iso`, Gregorian/Jalali/Hijri conversion on JDN, `weekday_from_jdn`, `jalali_leap`, `days_in_month`, `jalali_fa` and `hijri_fa`, `Duration` with `dur_*` and `datetime_shift`/`datetime_gap`, and time zone from the system's TZif files with `tz_iso`/`tz_offset_min`/`tz_exists`/`tz_now_iso`, and local text with `weekday_fa`/`date_fa`/`clock_fa`/`datetime_fa` (step 57).
- `gh.test` — testing: `assert`, `assert_eq_int/str/list`, `assert_near`, `assert_ok/err`, fixtures with `fixture`, property-based with `for_all_int/str/list` and fuzzing with `fuzz_int`/`fuzz_bytes`, all with a deterministic seed and sample shrinking (step 58).
- `gh.unicode` — Unicode text over UCD 18.0.0 data: grapheme clusters with `graphemes`/`grapheme_list`/`grapheme_count`/`grapheme_reverse`, word boundaries with `words`/`word_list`/`word_breaks`, sentence boundaries with `sentence_list`/`sentence_count`/`sentence_breaks`, normalization with `nfd`/`nfc`/`nfkd`/`nfkc` and `combining_class`, the bidirectional algorithm with `bidi`/`bidi_levels`/`bidi_order`/`bidi_visual`, and properties with `grapheme_class`/`word_class`/`sentence_class`/`is_extended_pictographic` (step 59).

The shape of work is the same for all: `import gh.<name>` on the first line, then calling a function. If a function returns an `Option`, open it with `match` so broken data does not silently break the program.

---

## Step 40 — Libraries: value-based containers

`gh.collections` has ready containers: `Deque`, `Set`, `IntHeap`, `StrHeap`, `SortedIntMap` and `SortedStrMap`. None changes its content in place; every operation returns a fresh value, so the previous version always stays untouched.

```ghoghnoos
import gh.collections

var q = deque([2])
q = q.push_front(1)
q = q.push_back(3)
print(q.to_list())

let s = set([3, 1, 3, 2])
print(s.to_list())

let h = int_heap([5, 1, 3])
let (small, _rest) = h.pop()
print(small)

let m = sorted_int_map([(9, "nine"), (2, "two")])
print(m.keys())
print(m.get(2))
```
```text
[1, 2, 3]
[3, 1, 2]
Some(1)
[2, 9]
Some("two")
```

`set` drops duplicates and keeps the first place of each element. `int_heap` and `str_heap` always bring the minimum to the front: `peek` shows it and `pop` removes it. `sorted_int_map` keeps keys ordered, `put` replaces the value on an existing key and `get` returns the value in an `Option`.

The `_int`/`_str` names remain for `Int` and `Str`, but the new way is `sort_ord[T: Ord]`, `sort_desc_ord`, `min_of`, `max_of` and `is_sorted`, which work on any ordered type (reference 362). Comparing `a < b` on a type parameter is allowed only with the bound `[T: Ord]`; otherwise "the comparison operator is not defined for type T" comes. Type bounds work with your own trait too (step 30). The sorted map takes its type from the input pairs too; for a single-element map call `sorted_int_map_seed`.

---

## Step 41 — Compression: zlib and zstd

Compression is the same work the browser and server do behind every web page. The `gh.deflate` library both compresses and decompresses; `gh.zstd` only decompresses (`.zst` files made by the `zstd` tool). Sample:

```ghoghnoos
import gh.deflate

let text = "ققنوس: زبان آزادی. ققنوس: زبان آزادی. ققنوس: زبان آزادی."
let packed = zlib_compress(text, 9)
print("خام", byte_len(text), "فشرده", byte_len(packed))
match zlib_decompress(packed):
    Some(back):
        print("برگشت برابر است:", back == text)
    None:
        print("خراب شد")
```
```text
خام 98 فشرده 56
برگشت برابر است: true
```

`zlib_decompress` returns an `Option[Str]` value, because broken or cut data must be rejected rather than silently breaking the program. The second number is `level`: `0` writes a raw block, `1..2` fixed Huffman and `3..9` dynamic Huffman; higher means smaller but slower.

You can test the same data in the opposite direction too: write the output of `zlib_compress` to a file and open it with `zlib_decompress` or the system's `gzip`; the result must be the same text.

---

## Step 42 — Writing tests

GhOGhNOOS has `@test`: you write a function with the `@test` attribute and no parameters and run it with `ghoghnoos test file.gh`
— each test in a fresh interpreter, and at the end a success/failure count with exit code 1 if one fails
(step 50, "Attributes with `@`", has its sample). Even without `@test`, a test in this project is a **normal program** that checks itself and
prints `PASS` or `FAIL`; it ends with code 0 if all are green and code 1 if one is red, so CI can tell.

```ghoghnoos
fn check(name: Str, got: Int, want: Int) -> Int:
    if got == want:
        print("PASS", name)
        return 0
    print("FAIL", name, "—", got, "به‌جای", want)
    return 1

var failures = 0
failures += check("جمع دو عدد", 2 + 3, 5)
failures += check("مربع سه", 3 * 3, 9)
failures += check("تقسیم صحیح", 7 / 2, 3)

if failures > 0:
    exit(1)
```
```text
PASS جمع دو عدد
PASS مربع سه
PASS تقسیم صحیح
```

---

## Step 43 — A multi-file project

Until now all programs were in one file. A real program has several files; each file is a **module**. The rule is simple:

- The file that is **run** is one (for example `main.gh`).
- The other files hold only **definitions**: `struct` and `fn`. If you put an executable statement in them, it does not count as part of the module.
- The main file brings them with `import <file name without .gh>`.

The file `geometry.gh`:

```gh
# geometry.gh — فقط تعریف، بدون دستور اجرایی
struct Rect:
    w: Int
    h: Int

fn area(r: Rect) -> Int:
    return r.w * r.h

fn perimeter(r: Rect) -> Int:
    return 2 * (r.w + r.h)
```

The file `main.gh` next to it:

```gh
# main.gh — این فایل اجرا می‌شود
import geometry

let r = Rect(w: 3, h: 4)
print("مساحت:", area(r))
print("محیط:", perimeter(r))
```

Run it from the folder that holds these two files:

```bash
$ ghoghnoos run main.gh
مساحت: 12
محیط: 14
```

`import` finds the file **relative to that very file**, not relative to where the terminal is open. So the folder structure matters:

```tree
proj/
├── main.gh        ← اجرا می‌شود
└── geometry.gh    ← import می‌شود
```

The language's own libraries work the same way, only with the `gh.` prefix. For example `import gh.json` brings the language's JSON library:

```ghoghnoos
import gh.json

match json_parse("{\"ok\": true}"):
    Some(x):
        print("اولین import کار کرد")
    None:
        print("JSON خراب است")
```
```text
اولین import کار کرد
```

**Note:** the module's file name should be lowercase with no spaces (`geometry.gh`, `helpers.gh`). The file name is the module name.

---

## Step 44 — Iterating over any type: `for x in it` and the `next` protocol

`for x in xs` works on arrays, strings and Map. But your own type can be iterable too: it only needs a method named `next` that returns the next value and the **next state** together:

```
next(self) -> (Option[T], Self)
```

The state stays inside the value itself and does not leak out, so each step is only a copy of one flat struct — with no memory allocation.

```ghoghnoos
struct Rng:
    i: Int
    n: Int
    step: Int

impl Rng:
    fn next(self) -> (Option[Int], Rng):
        if self.i >= self.n:
            let z: Option[Int] = None
            return (z, self)
        return (Some(self.i), Rng(self.i + self.step, self.n, self.step))

for x in Rng(0, 9, 3):
    print(x)
```
```text
0
3
6
```

The ready-made `gh.iter` library has a few lazy iterators: `range(a, b)`, `skip(it, k)`, `take(it, k)`, `step(it, k)` and `rev(it)`.

```ghoghnoos
import gh.iter

for x in skip(range(0, 6), 4):
    print(x)

for x in take(range(0, 9), 2):
    print(x)

for x in step(range(0, 10), 3):
    print(x)

for x in rev(range(0, 3)):
    print(x)
```
```text
4
5
0
1
0
3
6
9
2
1
0
```

If a type has no `next` method, you get a clear error, not an empty loop.

---

## Step 45 — `pub` and importing specific names

With `import geometry` all names of that file are available. If you want to bring only a few names, mark them in the module with `pub` and write `from ... import ...` in the main file.

The file `geometry.gh`:

```gh
pub fn area(w: Int) -> Int:
    return w * w

pub global UNIT = "cm"

fn hidden() -> Int:
    return 99
```

The file `main.gh` next to it:

```gh
from geometry import area, UNIT

print(area(3), UNIT)
```

The real output of the run:

```bash
$ ghoghnoos run main.gh
9 cm
```

`pub` means "this name is for other files". A name without `pub` does not come through `from ... import` and the compiler says why with a clear message:

```bash
$ ghoghnoos check main.gh
خطا [خط 1]: «hidden» در ماژول «geometry» عمومی نیست (pub ندارد)
```

And a name that does not exist in that file:

```text
خطا [خط 1]: «nope» در ماژول «geometry» نیست
```

`pub` comes on `fn`, `struct`, `enum`, `trait`, `global` and `const`. Plain `import geometry` still works as before and brings all names; `from ... import` is for when you want to keep the module boundary clear.

---

## Step 46 — Data: JSON and folders

### What is JSON?

JSON is a text format for data that every language understands:

```data
{"name": "ققنوس", "version": 2, "tags": ["lang", "crypto"]}
```

Values are either in quotes (a string), or a number, or `true`/`false`, or an array `[ ]`, or a nested object `{ }`.

Reading it is with `gh.json`: `json_parse` takes the text and returns an `Option` (either valid JSON, or nothing). Then with
`json_get` you get a key, `json_text` gives the string, `json_num` the number, `json_len` the number of array elements and
`json_at` the numbered element of the array.

```ghoghnoos
import gh.json

let text = "{\"name\":\"ققنوس\",\"version\":2,\"tags\":[\"lang\",\"crypto\"]}"
match json_parse(text):
    Some(j):
        print("نام:", json_text(json_get(j, "name")))
        print("نسخه:", json_num(json_get(j, "version")))
        print("تعداد برچسب:", json_len(json_get(j, "tags")))
        print("برچسب دوم:", json_text(json_at(json_get(j, "tags"), 1)))
    None:
        print("JSON خراب است")
```
```text
نام: ققنوس
نسخه: 2.0
تعداد برچسب: 2
برچسب دوم: crypto
```

Two things to always remember:

- Inside JSON text, **keys** must be in double quotes and usually in English. Persian text in the **values** is fine.
- If the text you write itself contains `"`, you must put a `\` before it: `"{\"name\":\"ققنوس\"}"`. This is called **escaping**.

### Folder and file

Working functions that deal with the disk: `make_dir` (make a folder), `write_file` (write), `read_file` (read),
`copy_file`, `rename_file`, `remove_file`, `is_dir`, `join_path` (glue a path), `dir_name` (the parent folder),
`byte_len` (byte size) and `list_dir` (list a folder's content).

```ghoghnoos
make_dir("/tmp/tut/lab")
write_file("/tmp/tut/lab/note.txt", "سلام\n")
print("پوشه است:", is_dir("/tmp/tut/lab"))
print("فایل، پوشه نیست:", not is_dir("/tmp/tut/lab/note.txt"))
print("مسیر کامل:", join_path("/tmp/tut/lab", "note.txt"))
print("پوشهٔ پدر:", dir_name("/tmp/tut/lab/note.txt"))
print("اندازه به بایت:", byte_len("سلام\n"))
let names = list_dir("/tmp/tut/lab")
var seen = false
var i = 0
while i < part_count(names, "\n"):
    if part(names, "\n", i) == "note.txt":
        seen = true
    i += 1
print("note.txt در فهرست پوشه هست:", seen)
remove_file("/tmp/tut/lab/note.txt")
```
```text
پوشه است: true
فایل، پوشه نیست: true
مسیر کامل: /tmp/tut/lab/note.txt
پوشهٔ پدر: /tmp/tut/lab
اندازه به بایت: 9
note.txt در فهرست پوشه هست: true
```

Three practical notes:

- **`list_dir` returns a string, not an array.** Names are separated by `\n`, folders come first and end with `/`.
  So we read it with `part_count` and `part` (the same two functions you saw in step 36).
- `byte_len` gives the **byte** size, not the letter count; "سلام" is four letters but 8 bytes (each Persian letter is 2 bytes).
- `is_dir` separates a folder from a file, not existing from non-existing; it gives `false` for a file and `false` for a missing path too.

---

## Step 47 — Speed: interpreter and native

GhOGhNOOS has three ways to run, and each is useful somewhere:

| Command | Work | Start speed | Run speed |
|---|---|---|---|
| `ghoghnoos interp main.gh` | line by line with the interpreter | instant | slower |
| `ghoghnoos run main.gh` | build machine code and run | a little wait | fast |
| `ghoghnoos build main.gh -o main` | build a standalone executable | once | fastest |

For measuring time, `time_ms()` and `time_us()` return the system clock (milliseconds and microseconds). This sample sums
a million numbers and reports it finished under five seconds:

```ghoghnoos
let t0 = time_ms()
var s = 0
for i in 1..1000000:
    s += i
let t1 = time_ms()
print("جمع یک میلیون عدد:", s)
print("کمتر از ۵ ثانیه:", t1 - t0 < 5000)
```
```text
جمع یک میلیون عدد: 499999500000
کمتر از ۵ ثانیه: true
```

The real measurement of this very program on this very computer (the numbers differ on each machine; what matters is the **ratio**):

```bash
$ time ./bin/ghoghnoos interp t3.gh
جمع یک میلیون عدد: 499999500000
کمتر از ۵ ثانیه: true
real	0m1.272s

$ time ./bin/ghoghnoos run t3.gh
real	0m0.139s          # ۰٫۱۴ ثانیه: کامپایل + اجرا

$ ./bin/ghoghnoos build t3.gh -o t3
ساخته شد: t3 (10160 بایت)
$ time ./t3
real	0m0.001s          # ۱ میلی‌ثانیه: فقط اجرا
```

That is, a one-million-iteration loop takes about **1.3 seconds** with the interpreter and about **1 millisecond** in the executable.
The simple rule for a student: **while learning use `interp` or `run`; for the final program use `build`.**

### When is a bounds check not needed?

Every `xs[i]` read in native code compares the index with the array's length before touching memory, and if it is outside
it stops the program with the message "index ... is out of range". This comparison is cheap, but in a loop that runs
it once per turn it adds up; that is why the code generator writes loops it **can itself prove** to be in
range without the comparison:

```ghoghnoos
var xs: [Int] = [10, 20, 30, 40]
var sum = 0
for i in 0..len(xs):
    sum += xs[i]
print(sum)
```
```text
100
```

The conditions of proof are three: the loop's range must be exactly `0..len(xs)`, the loop body must call no function (otherwise the
array may grow and move), and it must change neither `xs` nor `i`. In that case `i` is certainly within
`[0, len(xs))` on every turn. If the range comes from somewhere else — like `var n = 5` and `for i in 0..n` — the check stays in place
and you get the same "is out of range" error. The proof does not leave the loop: wherever there is doubt, the check is written.

Measurement on this very computer: a program with ten proven loops and one unprovable loop became 15800 bytes smaller with the removal
and 18304 bytes without it — that is, each proven read cuts about 226 bytes of machine code. With `GH_NO_BND=1` the removal
turns off (the same test key), and `bash scripts/bounds-test.sh` checks correctness, that the range error remains, and this very size difference
it checks.


### When is memory freed?

Every value built on the heap has a **reference counter**. When the last reference is released at its "last use" and the counter
reaches zero, the block returns to the free list of its size class at that very moment and the next allocation takes that memory back;
you need not wait for a collector. The collector only works for cycles (two objects pointing at each other) and
sweeping leftovers, and runs when the allocation volume reaches a threshold.

The result for a student: a loop that builds several strings and arrays per turn gives that memory back the same turn;
so memory use does not climb with the number of turns. Measurement on this computer with 2 and 8 million turns of building strings and arrays:
both about 68 megabytes (the collector's threshold cap) and times of 0.3 and 1.1 seconds respectively — that is, memory constant, time linear.

If you want no collection pause at all, build with `--no-gc`:
`ghoghnoos build --no-gc app.gh -o app`. In this mode the allocator does not even update the threshold counter and
the collection function is never called; memory returns only when a reference counter reaches zero. It suits a program with definite
ownership (every program in this book); if one day your data makes a cycle, instead of a collection pause more memory is consumed.
This mode is tested for the compiler itself too: `bash scripts/no-gc-test.sh` builds the compiler
without the collector (stages 2 and 3 must be byte-identical) and passes all 341 language tests with it.

---

## Step 48 — Cryptography: keyed hash, KDF and digital signature

These parts are implemented in the language itself and have official test vectors; that is why you can rely on their results.

### Keyed hash and KDF

Anyone can compute an ordinary hash (step 37). A **keyed hash** is computed with a key: without the key no one can
reproduce the same value. A **KDF** builds a cryptography key from a password and a random "salt", so that two users with the same
password do not have the same key.

```ghoghnoos
import gh.blake2
import gh.kdf

fn utf8(s: Str) -> [Int]:
    var out: [Int] = []
    for i in 0..byte_len(s):
        out.push(byte_at(s, i))
    return out

print(hex(blake2b(utf8("رمز عبور من"), utf8("نمکِ من"), 32)))
print(hex(pbkdf2_sha256(utf8("رمز عبور من"), utf8("نمکِ من"), 1000, 16)))
```
```text
c81c797653aaa03b36b22122b8d97ef77a3d29c57d511d755ae1938b72e2739c
396b9764b4f31f4c27a9476666099395
```

To store a user's password, never store the password itself; store only this output, and later recompute the user's input with
the same salt.

### Digital signature

A signature proves that a message came from the owner of the private key and is untouched. For **verifying** a signature only the public key is needed —
what servers do every day. This is the official RFC 6979 vector (curve P-256, message `sample`):

```ghoghnoos
import gh.crypto

fn utf8(s: Str) -> [Int]:
    var out: [Int] = []
    for i in 0..byte_len(s):
        out.push(byte_at(s, i))
    return out

let p256 = curve_p256()
let qx = unhex("60FED4BA255A9D31C961EB74C6356D68C049B8923B61FA6CE669622E60F29FB6")
let qy = unhex("7903FE1008B8BC99A41AE9E95628BC64F2F1B20C2D7E9F5177A3C294D4462299")
let r = unhex("EFD48B2AACB6A8FD1140DD9CD45E81D69D2C877B56AAF991C34D0EA84EAF3716")
let s = unhex("F7CB1C942D657C41D436C7A1B6E29F65F3E900DBB9AFF4064DC4AB2F843ACDA8")
print("امضا معتبر:", ecdsa_verify(p256, sha256(utf8("sample")), r, s, qx, qy))
print("پیام دستکاری‌شده رد می‌شود:", not ecdsa_verify(p256, sha256(utf8("samplf")), r, s, qx, qy))
```
```text
امضا معتبر: true
پیام دستکاری‌شده رد می‌شود: true
```

`qx` and `qy` are the public key's coordinates, `r` and `s` the signature itself, and the second argument the message hash. If one letter of the message changes, verification
becomes `false`.

### Certificates and HTTPS

Every site you open with `https` has an **X.509 certificate** that chains through these same signatures to a "trusted root".
The `gh.x509` library can read the system's own CA roots:

```ghoghnoos
import gh.x509

let n = system_roots()
print("انبار ریشه‌های CA سیستم خوانده شد:", n > 0)
clear_roots()
```
```text
انبار ریشه‌های CA سیستم خوانده شد: true
```

Ready functions in `gh.x509`: `pem_certs` (separating certificates from PEM text), `load_roots` / `load_roots_dir`
(loading roots from a file or folder), `verify_chain(chain, host, now)` (checking a chain for one domain at one time) and
`cert_usage` / `cert_allows_server_auth` (a certificate's allowed use). Their real usage is in
`language/lib/gh/tls.gh`.

---

## Step 49 — Writing impl automatically with `@derive`

When you write `impl` for `Eq` or `Show`, its body is always one shape: compare or print for each field. `@derive` writes that
itself; you only list the trait names above the `struct`:

```ghoghnoos
@derive(Eq, Ord, Hash, Show, Clone, Default)
struct Point:
    x: Int
    y: Str

let a = Point(2, "الف")
let b = Point(2, "الف")
print("مساوی:", a == b)
print("چاپ:", a.show())
print("مقایسه:", a.cmp(Point(3, "ب")))
print("اثر انگشت یکی است:", a.hash() == b.hash())
print("پیش‌فرض:", Point_default().show())
```
```text
مساوی: true
چاپ: Point{x: 2, y: "الف"}
مقایسه: -1
اثر انگشت یکی است: true
پیش‌فرض: Point{x: 0, y: ""}
```

Eight traits are accepted: `Eq` (`==`), `Ord` (`cmp`; negative means smaller), `Hash` (a fingerprint for Map), `Show` (printing),
`Clone`, `Default`, `Serialize` and `Deserialize`. `cmp` gives a number, so it is not `a < b`: write `a.cmp(b) < 0`. `Default`
builds the free function `Point_default()`, because the language has no call on the type itself (`Point.default()`).

`Serialize` and `Deserialize` build and read JSON text; reading always returns an `Option`, so broken input arrives at `None`
and the program does not silently build a fake value:

```ghoghnoos
import gh.json

@derive(Serialize, Deserialize, Show)
struct User:
    id: Int
    email: Str

let u = User(7, "a@b.c")
let text = u.to_json()
print("JSON:", text)
print("برگشت برابر است:", User_from_json(text) == Some(u))
print("ورودی خراب:", User_from_json("{oops"))
```
```text
JSON: {"id": 7, "email": "a@b.c"}
برگشت برابر است: true
ورودی خراب: None
```

Three things `@derive` does not do and you must write yourself: an array, `Map`, `Optional` or function-typed field (the compiler rejects it
with a clear message and tells you to write a separate `impl`), `@derive` on an `enum`, and any trait not in the list above.
A field whose type is a nested structure of your own is not supported yet either.

One subtle point: `Ord` and `Eq` are built-in traits (reference 362) and need no prelude. But
`@derive(Ord)` only builds the method `cmp(self, other) -> Int` on the same `struct` and does not register it as
an `impl Ord`; so the structure still fails the `T: Ord` bound (step 30). To pass the bound,
write `impl Ord for` by hand (step 30).

---

## Step 50 — Attributes with `@`

An attribute is a line starting with `@` that comes before a `fn` or `struct`. Three attributes exist in this version:
`@deprecated`, `@inline` and `@test`.

`@deprecated` wants a reason text, and wherever the function is called it gives a warning before running; the program continues with code 0:

```ghoghnoos
@deprecated("از add_new استفاده کنید")
fn add_old(a: Int, b: Int) -> Int:
    return a + b

fn add_new(a: Int, b: Int) -> Int:
    return a + b

print(str(add_old(1, 2)))
print(str(add_new(1, 2)))
```
```text
warning [line 8]: «add_old» is deprecated: از add_new استفاده کنید
3
3
```

`@inline` tells the compiler to put the function's body where it is called. For this the function's body must be one `return` with one
expression (without `let` and without calling itself), and the arguments must be numbers or variables. With `ghoghnoos ast` you see that `sq(6)`
has become `6 * 6`; a call whose argument is a computed expression (like `sq(n + 1)`) stays a `Call`:

```ghoghnoos
@inline
fn sq(x: Int) -> Int:
    return x * x

@inline
fn total(n: Int) -> Int:
    return sq(n) + sq(n + 1)

print(str(sq(6)))
print(str(total(3)))
```
```text
36
25
```

`@test` marks a function as a test. A test function has no parameters and either returns nothing or returns a `Result`. To
run all tests of a file call `ghoghnoos test file.gh`: each test runs in the interpreter in a fresh environment,
gets `PASS` or `FAIL`, and the exit code becomes 1 if one fails. A test without a return succeeds when it raises no run-time
error; a `Result` test fails when it returns `Err`:

```ghoghnoos
@test
fn add_works():
    let s = 2 + 2
    print("add:", str(s))

@test
fn price_check() -> Result[Int, Str]:
    return Err("قیمت منفی است")

fn report(r: Result[Int, Str]) -> Str:
    return match r:
        Ok(v):
            "OK " + str(v)
        Err(m):
            "خطا: " + m

add_works()
print(report(price_check()))
```
```text
add: 4
خطا: قیمت منفی است
```

With `ghoghnoos test` on this file you see two things: `PASS  add_works`, `FAIL  price_check: قیمت منفی است` and
the last line `آزمون: 1 موفق، 1 ناموفق`. Four rules the compiler rejects with a clear message: the attribute comes only before `fn` and
`struct`; `@deprecated` without a reason text; `@test` on a function with parameters or with a return type other than `Unit` and `Result`;
and an unknown attribute like `@nope`.

---

## Step 51 — Exact numbers: BigInt and Decimal

`Int` is limited and `Float` rounds; for money, bank interest and scientific numbers you need decimal precision. The
`gh.numeric` library has both, and since it is built only from the language's own struct and array, its output is the same in the interpreter and native.

`BigInt` is an integer of any length; it enters with `big_from_str` and `big_from_int` and leaves with `big_to_str`:

```ghoghnoos
import gh.numeric

let a = big_from_str("123456789012345678901234567890")
print(big_to_str(big_mul(a, big_from_str("987654321098765432109876543210"))))
print(big_to_str(big_pow(big_from_int(3), 100)))

let dm = big_divmod(a, big_from_str("1234567890123456789"))
print(big_to_str(dm.0), big_to_str(dm.1))
```
```text
121932631137021795226185032733622923332237463801111263526900
515377520732011331036461129765621272702107522001
100000000000 1234567890
```

`big_divmod` division gives the pair (quotient, remainder) and its remainder always has the sign of the first number;
`big_div` gives only the quotient and rounds toward zero, so `big_to_str(big_div(big_from_str("-7"), big_from_int(2)))`
becomes `-3`. Comparison is with `big_cmp` (`-1`, `0`, `1`) and `big_to_int` gives `None` if the number does not fit in `Int`, not a wrong number.

`Decimal` holds the same number with an exact fixed point: its value is "integer × 10^-scale", so `0.1 + 0.2` is what
you expect, not `0.30000000000000004`:

```ghoghnoos
import gh.numeric

print(dec_to_str(dec_add(dec_from_str("0.1"), dec_from_str("0.2"))))
print(dec_to_str(dec_mul(dec_from_str("1.5"), dec_from_str("2.25"))))
print(dec_to_str(dec_round(dec_from_str("2.355"), 2)))
```
```text
0.3
3.375
2.36
```

The operations `dec_add`, `dec_sub`, `dec_mul`, `dec_cmp` and `dec_round` are exact: no rounding happens except `dec_round`
which you explicitly ask for, and meaningless trailing zeros are removed. For money that means summing years of interest is off by not one rial.

---

## Step 52 — Units of measurement: meter, second, gram

Suppose you add length and time together or put speed where distance belongs; the program runs and gives a meaningless number.
`gh.units` builds each unit as a `newtype` on `Int`, so **the compiler knows the units apart**: adding a meter to a second
is a compile error, not a wrong number. In return the output program is the same integer code — no wrapping, no allocation and no slowness
at run time; a loop with thirty million `Meters` additions takes exactly as long as a loop with `Int`.

```ghoghnoos
import gh.units

let d = meters(120)
let t = seconds(60)
let v = speed(d, t)
print(v.value)
print(distance(v, t).value)
print(area(meters(3), meters(4)).value)
print(km_to_meters(kilometers(2)).value)
```
```text
2
120
12
2000
```

The rules of arithmetic, and all are checked before running:

- `u + u`, `u - u` and `u % u` only between same-unit values; the result is that unit.
- `u * n`, `n * u` and `u / n` only with a plain `Int` number; the result is that unit.
- `u * v` between two units is an error: the product of a meter by a meter is a square meter, so call `area`, which returns the right unit.
- Adding, subtracting and comparing two different units is an error.
- Putting a unit into an `Int` variable is an error; to take the plain number out, write `.value`.

```ghoghnoos
import gh.units

let d = meters(100)
print((d + meters(5)).value)
print((d * 3).value, (3 * d).value, (d / 4).value)
print(d > meters(99), d == meters(100))
```
```text
105
300 300 25
true true
```

Now the same mistake I mentioned at first; this time the program does not run:

```ghoghnoos
import gh.units

let d = meters(5)
let t = seconds(3)
print((d + t).value)
```
```text
error [line 5]: Operator + is not defined for type Meters
```

The same guard exists on a function's arguments too; if you give a second where a meter belongs, the error names the function and the argument number:

```ghoghnoos
import gh.units

fn pace(m: Meters, s: Seconds) -> MetersPerSecond:
    return MetersPerSecond(m.value / s.value)

print(pace(seconds(2), seconds(2)).value)
```
```text
error [line 6]: Argument 1 of «pace» must be Meters but is Seconds
```

Ready units: `Meters`, `Kilometers`, `Seconds`, `Millis`, `Grams`, `Kilos`, `MetersPerSecond` and
`SquareMeters` with the constructors `meters`, `kilometers`, `seconds`, `millis`, `grams` and `kilos`. Conversions have
explicit names and fix the number themselves: `km_to_meters`, `meters_to_km`, `seconds_to_millis`, `millis_to_seconds`,
`kilos_to_grams` and `grams_to_kilos`. If you want your own unit, write the same `newtype` in your file;
the rules above apply to it automatically too.

---

## Step 53 — Certain cleanup with `defer`

Some works must finish no matter what, even halfway: a file closed, a lock freed, a counter decreased. If you write the cleanup
separately at every `return`, sooner or later one path is forgotten. `defer` says "run this call when
leaving the function", no matter which way you exit. If there are several `defer`s, the last runs first:

```ghoghnoos
global trace: [Str] = []

fn note(s: Str):
    trace.push(s)

fn open_and_read() -> Int:
    defer note("بستن فایل")
    defer note("آزاد کردن قفل")
    note("خواندن")
    return 7

print(open_and_read())
for x in trace:
    print(x)
```
```text
7
خواندن
آزاد کردن قفل
بستن فایل
```

It has two rules, both checked at compile time. First, after `defer` a function call must come;
anything else is an error:

```ghoghnoos
fn f():
    defer 5
```
```text
error [line 2]: defer must be followed by a function call
```

Second, `defer` only makes sense at the top level of the function's body; the place where leaving the function means its end. You cannot
write it inside `if` or a loop, because "end of function" would no longer be clear:

```ghoghnoos
fn f(n: Int) -> Int:
    if n > 0:
        defer print("درون شرط")
    return n

print(f(1))
```
```text
error [line 3]: defer is only allowed at the top level of a function body
```

`defer` also works correctly with recursion: each time the function returns, that call's cleanup runs and
the counters return to their places. And it costs nothing at run time: the interpreter registers the call and native
writes it exactly at the end of the function; the return value stays untouched.

---

## Step 54 — `panic` and the stack trace

Some errors cannot be mended: the configuration file is broken, a condition the program relied on is violated, an input has
arrived that continuing with makes no sense. For these situations there is `panic`: it writes the message to standard error,
shows the stack trace of the calls and closes the program with exit code 1.

```ghoghnoos
fn inner(n: Int) -> Int:
    if n > 2:
        panic("مقدار زیاد است")
    return n

fn outer() -> Int:
    return inner(5)

print(outer())
```
```text
panic [line 3]: مقدار زیاد است
  in inner (line 3)
  in outer (line 7)
```

The stack trace starts from the innermost frame. Each frame's line is the line that frame was running: in `inner` line 3
(the same `panic`) and in `outer` line 7 (the same `inner` call). Lines are counted with the file's own line numbers and
the function's name comes beside them.

`panic` takes exactly one text argument; anything else is rejected at compile time:

```ghoghnoos
panic(5)
```
```text
error [line 1]: panic takes exactly one Str
```

The message can be built; whatever text reaches `panic` is printed:

```ghoghnoos
fn half(x: Int) -> Int:
    if x % 2 != 0:
        panic("عدد " + str(x) + " فرد است")
    return x / 2

print(half(4))
print(half(7))
```
```text
2
panic [line 3]: عدد 7 فرد است
  in half (line 3)
```
Line number 3 in this sample is the same `panic` line and `print(half(4))` before it gave the output 2; `panic` runs
only at that moment if the condition holds.

The stack trace is correct with returns too: every call lays a frame and takes it back on return. If a function calls
itself recursively, you see a repeated line for each live frame:

```ghoghnoos
fn deep(n: Int) -> Int:
    if n == 0:
        panic("رسید به صفر")
    return deep(n - 1)

print(deep(2))
```
```text
panic [line 3]: رسید به صفر
  in deep (line 3)
  in deep (line 4)
  in deep (line 4)
```

If you call `panic` at the top level of the program (outside any function), there is no frame and only the message is printed; the
exit code is 1 in both cases. A few implementation notes that help writing and running correctly:

- `panic` has the `Unit` type but never returns, so you can write it wherever an expression fits.
- The interpreter and the native executable behave _identically_: the same message, the same frame order, the same exit code 1.
- The message and frame format are translatable; with `--lang en` you get `panic [line 3]: ...` and `  in inner (line 3)`.
- Its cost for programs without `panic` is zero: the code generator records the stack trace only when the program
  calls `panic` somewhere.

---


## Step 55 — Floating-point arithmetic: `gh.math`

`abs`, `min` and `max` are only for integers and do not accept floating point; instead the `gh.math` library has the floating-point
version of each with the `_f` suffix, along with square root and power. All are written in GhOGhNOOS and their output is the
same in interpreter and native.

```ghoghnoos
import gh.math
print(sqrt(2.0))
print(sqrt(144.0))
print(pow_f(2.0, 10))
print(pow_f(2.0, -2))
```
```text
1.4142135623730951
12.0
1024.0
0.25
```

`sqrt` rounds the result to the nearest machine number: it brings the number into the range [1, 4) with powers of four
so it does not overflow for very large or small numbers, approaches with Newton's method, and at the end measures the three
neighbouring candidates with the exact remainder `g*g - y` and returns the nearest. On 1200 random numbers in the range 1e-300
to 1e300 it was exactly equal to the reference `sqrt`.

Rounding has a clear rule: `.5` always rounds away from zero and `floor`/`ceil` work correctly for negative numbers
too:

```ghoghnoos
import gh.math
print(round_f(2.5), round_f(-2.5))
print(floor_f(-2.5), ceil_f(-2.5))
print(clamp_f(9.0, 1.0, 5.0))
print(min_f(2.5, 1.5), max_f(2.5, 1.5))
```
```text
3 -3
-3 -2
5.0
1.5 2.5
```

With these few functions you can write real geometry; the distance of two points is the square root of the sum of squares:

```ghoghnoos
import gh.math
struct Point:
    x: Float
    y: Float

fn distance(a: Point, b: Point) -> Float:
    let dx = a.x - b.x
    let dy = a.y - b.y
    return sqrt(dx * dx + dy * dy)

print(distance(Point(x: 0.0, y: 0.0), Point(x: 3.0, y: 4.0)))
print("\{distance(Point(x: 0.0, y: 0.0), Point(x: 1.0, y: 1.0)):.4f}")
```
```text
5.0
1.4142
```

`gh.math` has the bases: `sqrt`, `pow_f`, `abs_f`, `min_f`, `max_f`, `clamp_f`, `floor_f`, `ceil_f` and
`round_f`. Trigonometry, exponential and logarithm are in the same library and are explained later in this step.

---

### Trigonometry, exponential and logarithm

`gh.math` also has trigonometric and exponential functions. Their accuracy is built on published range-reduction algorithms (Cody–Waite with the constants split into two and three parts) and measured on this machine: `exp` and `ln` at most 2 units in the last place (ulp), `sin` and `cos` for |x| ≤ 10^6 at most 4 ulps, and `atan` at most 2 ulps of error. For very large angles the error of `sin`/`cos` grows with the angle's size (below 10^9 it is under 5×10^-8); if you need more accuracy, reduce the angle to a small range yourself.

```ghoghnoos
import gh.math
print(sin(0.5))
print(cos(0.5))
print(exp(1.0))
print(ln(10.0))
print(atan2(1.0, -1.0))
let z = Complex(re: 3.0, im: 4.0)
print(c_abs(z))
print(c_arg(z))
```
```text
0.479425538604203
0.8775825618903728
2.7182818284590446
2.302585092994046
2.356194490192345
5.0
0.9272952180016121
```

New functions: `exp`, `ln`, `log10`, `log2`, `sin`, `cos`, `tan`, `sin_cos` (gives both with one range reduction), `atan`, `atan2`. Complex numbers are the `Complex` type too with `c_add`, `c_sub`, `c_mul`, `c_div`, `c_abs`, `c_arg`, `c_exp` and `c_log`; each returns a fresh value and changes nothing in place. `log2` gives exact results for whole powers of two (`log2(8.0)` is 3.0) and for other values its error is at most one ulp.

`BigInt` and `Decimal` are also in `gh.numeric` and were introduced earlier in step 51 ("exact numbers").

---

## Step 56 — Random numbers: `gh.rand`

Until now every program we wrote gave the same result every time. Games, simulation and algorithm testing need random
numbers. `gh.rand` has a **deterministic** pseudo-random generator: with one same seed it always gives the same sequence,
so you can write tests on it; and for sensitive work, `seed_from_os` takes the seed from the system's random source.

```ghoghnoos
import gh.rand
srand_from(42)
print(rand_below(100))
print(rand_below(100))
print(rand_float())
let dice = shuffle_i([1, 2, 3, 4, 5, 6])
print(dice[0])
```
```text
22
99
0.15702353533029256
5
```

`rand_u63` gives a number in [0, 2^63), `rand_below(n)` a number in [0, n) with equal probability (n must be between 1 and
2^62), `rand_int(a, b)` a number in [a, b) and `rand_float` a floating-point number in [0, 1) with 53 bits of precision. `shuffle_i`
shuffles a copy of the array with the Fisher–Yates method and the original copy stays untouched.

The generator is `xoshiro256**` whose seed is expanded with `SplitMix64`; both are published algorithms, implemented
here in GhOGhNOOS. For keys and nonces this generator does not work (whoever knows the seed knows the sequence);
`seed_from_os` takes the seed from the system's random source and `csprng_bytes(n)` gives a list of n bytes (0 to 255) from
the same source, which is not repeatable. One implementation note that helps: `Int` in GhOGhNOOS errors on overflow, so a 64-bit
multiplication cannot be done with one `*`; each 64-bit word is a pair `[lo, hi]` of two 32-bit halves and multiplication runs in
16-bit limbs so no intermediate value leaves the allowed range. This same implementation gives identical output in the interpreter and native
and is byte-identical to the reference sequence.

Its cost is cheap but not free: with limb multiplication, each draw on this machine takes about 2.6 microseconds
(one hundred thousand draws in 0.26 seconds). It is enough for games and simulation; if one day a larger volume is needed, a
faster native version can fit in the same library without its interface changing.

## Step 57 — Time and calendar: `gh.time`

Until this step we built every number ourselves. The system has the clock and the date: `now_ms()` gives the wall-clock time
in milliseconds from the 1970 epoch (UTC) and `mono_us()` the monotonic clock in microseconds, which never goes
back and is right for measuring durations. The rest of the work is in `gh.time`.

```ghoghnoos
import gh.time

let t = datetime_from_ms(1700000000000, IRAN_OFFSET)
print(iso(t))
print(jalali_fa(jalali_from_civil(t.year, t.month, t.day)))
print("weekday: \{weekday_from_jdn(jdn_from_civil(2024, 3, 20))}")
```
```text
2023-11-15T01:43:20+03:30
۲۴ آبان ۱۴۰۲
weekday: 3
```

`datetime_from_ms` keeps the milliseconds too, beyond the components, and `ms_from_datetime` returns exactly that same
number. `iso` writes the standard format and brings the `offset` too; `IRAN_OFFSET` equals 210 minutes
number. `iso` writes the standard format and brings the `offset` too; `IRAN_OFFSET` equals 210 minutes
and the other functions that take an explicit offset take it in minutes; an offset written in code is better than guessing.

Calendar conversion is done with the continuous day number (JDN) and integer arithmetic; not floating point, not rounding. Jalali and Hijri
both go from Gregorian and back to it, and in both directions no day is lost:

```ghoghnoos
import gh.time

let d = civil_from_jalali(1403, 1, 1)
print("\{d.year:04}-\{d.month:02}-\{d.day:02}")
let j = jalali_from_civil(2024, 3, 11)
print("\{j.year}-\{j.month}-\{j.day}")
print(hijri_fa(hijri_from_civil(2024, 3, 11)))
print("leap 1403: \{jalali_leap(1403)}  1404: \{jalali_leap(1404)}")
print("days 2024-02: \{days_in_month(2024, 2)}")
```
```text
2024-03-20
1402-12-21
۱ رمضان ۱۴۴۵
leap 1403: true  1404: false
days 2024-02: 29
```

`jalali_from_civil` and `civil_from_jalali` are an inverse pair, as are `hijri_from_civil` and
`civil_from_hijri`; `jdn_from_*` and `*_from_jdn` are the lower layer. `jalali_leap` says whether a Jalali year
is a leap year with the 33-year arithmetic, `days_in_month` the length of a Gregorian month and `jalali_year_len` the length of a Jalali year.
Months and days are printed with Persian names too: `jalali_fa` and `hijri_fa` make the digits Persian and put the
separators in their right places (`٫` for the decimal point, `٬` for thousands), so the same string can be shown to the user unchanged.

The Hijri calendar works with the Kuwaiti (arithmetic) computation, not with moon sighting; in the range 1300 to 1550 it differs from the official calendar
by at most one day and outside this range it must not be the basis of a contract. `DateTime` is only a date and
time, not a named time zone; take the named zone from the `tz_*` functions later in this step, which
read the offset from the system's TZif files.

Two features were measured with tests: the two engines (interpreter and native) give byte-identical output, and the
round-trip conversion for every day of the years 1800 to 2100 Gregorian and every day of the years 1178 to 1500 Jalali has zero
errors. You can write its smaller sample yourself too:

```ghoghnoos
import gh.time

var bad = 0
var y = 2020
while y <= 2026:
    var m = 1
    while m <= 12:
        var d = 1
        while d <= days_in_month(y, m):
            let jj = jalali_from_civil(y, m, d)
            let back = civil_from_jalali(jj.year, jj.month, jj.day)
            if back.year != y or back.month != m or back.day != d:
                bad = bad + 1
            d = d + 1
        m = m + 1
    y = y + 1
print("mismatches: \{bad}")
```
```text
mismatches: 0
```

For durations the raw number is not enough either: `Duration` is a time span with whole milliseconds, so its addition and subtraction
are exact and it compares with its own kind. `dur_fa` turns it into a Persian sentence and `dur_clock` into hour:minute:second,
and `datetime_shift`/`datetime_gap` tie the span to a moment:

```ghoghnoos
import gh.time

let d = dur_add(duration_h(2), duration_min(30))
print(dur_fa(d))
print(dur_clock(d))
print(dur_fa(dur_sub(duration_min(1), duration_min(91))))
let night = datetime_utc(days_from_civil(2028, 2, 28) * 86400000 + 23 * 3600000)
print(iso(datetime_shift(night, duration_h(2))))
print(dur_hours(datetime_gap(night, datetime_shift(night, duration_h(36)))))
```
```text
۲ ساعت و ۳۰ دقیقه
02:30:00
−۱ ساعت و ۳۰ دقیقه
2028-02-29T01:00:00+00:00
36
```

`dur_abs` and `dur_clock` give the span's size and keep the negative with its sign; cutting the components is toward
zero, so `dur_hours(duration_min(0 - 90))` is negative one, not negative two.

The wall clock is always in one zone's time, not universal time: `tz_iso(zone, t)` writes the moment with that zone's
offset and `tz_offset_min` gives the offset itself in minutes. The offset's source is the system's own zone files
under `/usr/share/zoneinfo`, so the daylight-saving change is read correctly too. A missing zone gives `None`,
not zero:

```ghoghnoos
import gh.time

let t = 1796000000
print(tz_iso("UTC", t))
print(tz_iso("Asia/Tehran", t))
print(tz_offset_min("Asia/Tehran", t))
print(tz_exists("No/Such_Zone"))
print(tz_iso("No/Such_Zone", t))
```
```text
Some("2026-11-30T00:53:20+00:00")
Some("2026-11-30T04:23:20+03:30")
Some(210)
false
None
```

The offset is in whole minutes (Iran 210 minutes, that is three and a half hours) and `tz_now_iso(zone)` does the same for
the present moment.

For human reading there is a local shape too: `datetime_fa` gives the weekday's name, the Jalali date and the clock in one place, and
numbers are grouped and written in Persian digits with `num_fa`. A percentage is also built without floating point —
one decimal digit from integer division:

```ghoghnoos
import gh.time
import gh.numeric

let dt = datetime_from_ms(1796000000 * 1000, 210)
print(datetime_fa(dt))
print(num_fa(1234567))
print(pct_fa(1, 8))
```
```text
دوشنبه ۹ آذر ۱۴۰۵، ساعت ۰۴:۲۳:۲۰
۱٬۲۳۴٬۵۶۷
۱۲٫۵٪
```

`date_fa` and `clock_fa` give those two pieces separately, and `pct_fa` writes "—" for a zero denominator, not a division by zero.

## Step 58 — Testing: `gh.test`

The test infrastructure has two layers. The first layer is in the compiler itself: `ghoghnoos test file.gh` runs each `@test`
function in a separate interpreter and the output is a `Result[Bool, Str]` — `Ok` means success, `Err` means
failure with a message. The second layer is the `gh.test` library, which builds readable error messages, fixtures, property-based
testing and fuzzing on the same infrastructure.

```ghoghnoos
import gh.test

let r1 = assert_eq_int(2 + 2, 5, "جمع")
match r1:
    Ok(_):
        print("ok")
    Err(m):
        print(m)
print("----")
let r2 = for_all_int(1, 50, -100, 100, (x: Int) => x < 10, "کوچک‌تر از ۱۰")
match r2:
    Ok(_):
        print("ok")
    Err(m):
        print(m)
```
```text
جمع: به‌دست‌آمده 4، انتظار 5
----
کوچک‌تر از ۱۰: ویژگی در x=12 شکست (نمونهٔ اصلی 97)
```

Two points in this output. One is that the error message tells the input too: `assert_eq_int` writes "got" and
"expected" separately, so the message itself reveals the fault. The other is that `for_all_int` tried one hundred random
numbers and at the first failure shrank the sample: the property failed on 97 but the smallest
sample that breaks the property is 12 (any number greater than or equal to 10 breaks the property, and binary search reaches 12). This shrinking is repeatable, because `gh.rand`'s seed is fixed;
sample that breaks the property is 12 (any number greater than or equal to 10 breaks the property, and binary search reaches 12). This shrinking is repeatable, because `gh.rand`'s seed is fixed;
the same run again gives the same 97 and the same 12.

The repeat count and range are in your hands; `for_all_str` and `for_all_list` do the same work on alphabetic
strings (Latin, Persian, digits, spaces) and number lists, and `fuzz_int`/`fuzz_bytes` give edge
inputs (0, ±1, 255, 1024 and so on) to the target before the random samples.

A real test file with one property:

```ghoghnoos
import gh.test

@test
fn prop_even_double() -> Result[Bool, Str]:
    return for_all_int(1234, 200, -500, 500, (x: Int) => x * 2 / 2 == x, "ضرب و تقسیم بر دو")

# ghoghnoos test این تابع را خودش اجرا می‌کند؛ اینجا برای دیدن نتیجه صدایش می‌زنیم
let r = prop_even_double()
match r:
    Ok(_):
        print("PASS  prop_even_double")
    Err(m):
        print("FAIL  prop_even_double: " + m)
```
```text
PASS  prop_even_double
```

`ghoghnoos test f.gh` runs each `@test` function in a fresh interpreter, writes one `PASS` or
`FAIL` line with a message for each, and at the end a success/failure count; exit code 1 if one fails. So the
same functions we called here also run automatically on the command line and give the same result.

## Step 59 — Unicode text: `gh.unicode`

Persian text is not counted with bytes or even with "characters": the half-space (ZWNJ) is part of a word, diacritics and
tashdid sit on a letter, a flag is one emoji and country flags are built from two characters. `gh.unicode`
gives exactly these boundaries and works on official Unicode data (UCD 18.0.0); the data is in
`language/lib/gh/unicode_data.gh` and with `language/tools/gen_unicode.gh` from the UCD files it is
regenerated.

```ghoghnoos
import gh.unicode

print(grapheme_count("می‌رود"))
print(grapheme_list("ای🇮🇷ن"))
print(words("سلام دنیا، ۱۲۳ خوب است."))
print(sentence_count("این یک جمله است. این جملهٔ دوم است! و سومی؟"))
```
```text
5
["ا", "ی", "🇮🇷", "ن"]
["سلام", "دنیا", "۱۲۳", "خوب", "است"]
3
```

Three things matter in this output. First, "می‌رود" is five clusters, not six characters: the half-space sticks to the letter
before it, so "ی‌" is one cluster. Second, the flag 🇮🇷 is one cluster (two regional indicators that pair up)
and `grapheme_list` returns it as one — for the same reason `grapheme_reverse("می‌رود")` gives the result
"دوری‌م" and keeps the half-space in its right place, not at the string's end. Third, `words` gives only words and numbers
and throws away spaces and commas, but `word_list` returns the same pieces with the spaces too;
both come from one algorithm, and if you want the boundaries yourself, `word_breaks`
gives the cut place by cluster.

The rules are the same UAX #29: grapheme clusters (section 3, including Unicode 18's new GB9c for Indic
linking and GB11 for emoji sequences with ZWJ), word boundaries (section 4) and sentence boundaries (section 5). Their correctness is measured against Unicode's own official files:
`bash scripts/unicode-test.sh` runs all three files
`GraphemeBreakTest`/`WordBreakTest`/`SentenceBreakTest` on the interpreter and native code
(853 + 1944 + 512 cases) and compares the two engines' output with each other too.

Normalization (UAX #15) is in the same module: `nfd`, `nfc`, `nfkd`, `nfkc`, `is_nfd`, `is_nfc`,
`is_nfkd` and `is_nfkc`, each with `combining_class`. "é" can be one character or "e" together with an accent; NFC makes both one,
NFD opens them the reverse way, and NFKC/NFKD break compatibility forms (the "fi" ligature, the enclosed number ①) into
plain letters too. Hangul syllables are algorithmic and want no table.

```ghoghnoos
import gh.unicode

let decomposed = "e" + from_code(769)
print(nfc(decomposed) == from_code(233))
print(nfkc(from_code(9312)))
print(nfd(from_code(1570)) == "ا" + from_code(1619))
```
```text
true
1
true
```

Normalization's correctness is measured with the official `NormalizationTest.txt` file in the same `scripts/unicode-test.sh`:
20171 lines, each line with four shapes and all of UAX #15's inequalities (NFC, NFD, NFKC, NFKD) on the interpreter and
native code.

The last piece of this module is the bidirectional algorithm (UAX #9): the same thing that decides where in a Persian line
"abc 123" stands and which part must reverse. `bidi_levels` gives each character's level (`-1` for
characters like direction marks that do not stay in the text themselves), `bidi_order` the display order by
logical index, and `bidi_visual` the sorted string itself.

```ghoghnoos
import gh.unicode

let line = "سلام abc 123"
print(bidi_levels(line, 1))
print(bidi_visual(line, 1))
print(bidi_levels("abc " + from_code(1488) + from_code(1489), 0))
```
```text
[1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2]
abc 123 مالس
[0, 0, 0, 0, 1, 1]
```

The second argument is the paragraph direction: `0` left-to-right, `1` right-to-left and `2` from the text's first strong character.
In the line above everything in the right-to-left paragraph gets level 1, except the number which stays at level 2 so the
digits of "123" are read in their natural order; for the same reason `bidi_visual` returns the Persian letters and
puts "abc 123" in its place. `bidi` returns all three in one `Bidi`
(`para_level`, `levels`, `order`).

This algorithm is complete, not simplified: rules X1 to X8 for embedding and isolating (including FSI whose
direction comes from its content), X9, run sequences, W1 to W7, rule N0 with bracket pairs (BD16), N1/N2,
I1/I2 and L1/L2. Its checker is the same method as the rest: `bash scripts/unicode-test.sh` runs the official files
`BidiTest.txt` (770241 cases) and `BidiCharacterTest.txt` (91707 cases) on the interpreter and native code
and compares the two engines' output with each other.

---

## Step 60 — Transferring ownership with `sink`

Heavy types (text, array, map) are held by reference and calling a function does not copy them. This is good
as long as the function only reads. But some functions take the value away for good: they put it inside a container, glue it
to another string, or become its owner. If after that call you yourself change that same value, two places change one data
at the same time. `sink` binds this at compile time: the parameter is declared with `sink` and its argument must
be a variable; from that moment, that variable is no longer usable:

```ghoghnoos
fn consume(sink a: Str) -> Str:
    return a

let a = "سلام"
let b = consume(a)
print(b)
```
```text
سلام
```

Using that same variable again, even to print, is a compile-time error — not a run-time fall:

```ghoghnoos
fn consume(sink a: Str) -> Str:
    return a

let a = "سلام"
let b = consume(a)
print(a)
```
```text
error [line 6]: variable «a» was given to a function with «sink» and can no longer be used; take a copy for further use
```

If you take a copy of the value before the call, that copy stays intact and the ownership of the original value moves. And a
`sink` argument cannot be a string literal or an expression, because it has no ownership to move:

```ghoghnoos
fn consume(sink a: Str) -> Str:
    return a

print(consume("سلام"))
```
```text
error [line 4]: The «sink» argument of function «consume» must be a variable so its ownership is moved
```

This check is the same in both engines — interpreter and native code generator both reject it at compile time and it has no cost at
run time. `bash scripts/params-test.sh` measures these three cases in both engines.

### Third contract: `inout` — the fresh value comes back

Sometimes the function must change **your** same variable, not a copy of it. With `inout` the function is allowed to assign to the parameter, and
its final value is written back into your same variable on return. Its argument must be a `var` variable, because it is something that
gets changed:

```ghoghnoos
fn bump(inout n: Int):
    n = n + 1

var x = 41
bump(x)
print(x)
```
```text
42
```

The value is not copied to be returned later; the parameter is the caller's same variable and writing to it lands directly on the variable — in
both the interpreter and the native code generator. If you declared the variable with `let`, `inout` is rejected, and a string literal is not a valid
argument either:

```ghoghnoos
fn bump(inout n: Int):
    n = n + 1

bump(1)
```
```text
error [line 4]: the «inout» argument of function «bump» must be a variable so the new value is written back to it
```

Today's limit: `sink` and `inout` work on free function parameters; for `impl` methods and `self` they are not yet
checked, and the "consumed" marking stays valid until the end of that same scope (leaving the scope clears it).

### Fourth contract: `&x` — a borrow without copying

Sometimes you want to give neither ownership nor change the value; you only want the function to see the same data without copying. `&x` is a
borrow: a look at that same place, without copying, without raising the reference count and without moving ownership. The owner stays in place and
after the call is fully intact:

```ghoghnoos
fn total(items: [Int]) -> Int:
    var s = 0
    for x in items:
        s += x
    return s

var nums: [Int] = []
nums.push(1)
nums.push(2)
print(total(&nums))
print(len(nums))
```
```text
3
2
```

A borrow is taken only from a "place" — a variable, a struct field or an array index — not from a value that has just been
built and has nowhere to live:

```ghoghnoos
fn take(s: Str) -> Int:
    return len(s)

print(take(&("a" + "b")))
```
```text
error [line 4]: a borrow can only name a place (variable, field or index), not a temporary value
```

And since a borrow owns nothing, its life is that same call: it can neither be kept in a variable nor returned from a function.
This rule, instead of an explicit lifetime in the signature (D-016), closes all dangerous uses at compile time:

```ghoghnoos
var nums: [Int] = []
let r = &nums
print(len(r))
```
```text
error [line 2]: a borrow («&») cannot be stored in a variable; pass it straight to the call
```

In the native code generator, `&x` is the very pointer of the variable's place, and because the call raises the borrow's reference count by one
at release time, the function works without copying and without freeing too early; `bash scripts/borrow-test.sh` measures these thirteen cases
in both engines.

### Fifth contract: reading a slice, without copying

`xs[a..b]`, which builds an array of its own, makes no copy if it is read right there: `len(xs[a..b])` and `xs[a..b][i]`
are computed directly on the base array's buffer, like `xs[i]`. The bounds are clamped into range as before:

```ghoghnoos
var xs: [Int] = []
for i in 0..6:
    xs.push(i * 10)

print(len(xs[2..5]))
print(xs[2..5][1])
print(len(xs[20..30]))
```
```text
3
30
0
```

This shortcut is only for reading in that same expression. If you keep the slice in a variable, it is a fresh array like any other value
and stays a copy — because without a lifetime, keeping a view into a buffer that may grow is unsafe:

```ghoghnoos
var xs: [Int] = []
xs.push(1)
xs.push(2)
let part = xs[0..2]
xs.push(3)
print(len(part))
print(len(xs))
```
```text
2
3
```

Measurement on this machine: 50,000 `len(xs[1..999])` calls on a thousand-element array take about 155 microseconds, while
the same slice kept in a variable takes about 219,000 microseconds — over a thousand times more;
`bash scripts/borrow-test.sh` also measures this comparison automatically.

---

## Step 61 — Explicit ownership: `Box[T]` and `Cell[T]`

Two small wrappers in `gh.mem` write ownership into the function's signature, not only in the author's mind. `Box[T]` is a box with
one owner: `box(v)` builds it, `unbox(sink b)` **consumes** the box and gives its value, `peek(b)` takes a
non-consuming look and `rebind(inout b, v)` changes the same box's content. `Cell[T]` is a place to write:
`cell(v)`, `cell_get(c)`, `cell_set(inout c, v)` and `cell_update(inout c, f)`.

```ghoghnoos
import gh.mem

var b = box(41)
print(unbox(b))
var c = cell(5)
var d = c
cell_set(c, 9)
print(cell_get(c), cell_get(d))
cell_update(c, (n: Int) => n + 1)
print(cell_get(d), cell_get(c))
var p = box("سلام")
var q = p
rebind(p, "خداحافظ")
print(peek(q), peek(p))
```
```text
41
9 5
5 10
سلام خداحافظ
```

The third line means this: `d = c` takes a separate version (copy on write), so `cell_set(c, 9)` changes only `c`
and `d` stays 5. `inout` guarantees the write lands in **the caller's own memory**; in the native code generator
the argument is uniquified before the call and lent uncounted, so no copy is built and nothing is freed early.

Consuming the box is checked too; using it again is a compile-time error:

```ghoghnoos
import gh.mem

var b = box(1)
print(unbox(b))
print(peek(b))
```
```text
error [line 5]: variable «b» was given to a function with «sink» and can no longer be used; take a copy for further use
```

`bash scripts/mem-test.sh` measures these five behaviours in both engines.

### Two other allocation modes: arena and memcheck

The allocator can be changed when building the program, without a single line of the program changing:

- `--arena` (or `GH_ARENA=1`): every block comes from a rising pointer and no block is given back. The collector
is turned off too, because there is nothing to collect; memory returns to the system when the program ends. It suits short
computational programs: in one measurement on this machine, the same program peaked at 80 MB with normal allocation and 22 MB with arena
and finished faster.
- `--memcheck` (or `GH_MEMCHECK=1`): a debug mode. Every freed block is filled with the `0xDD` pattern, so if freed memory is
read anywhere you see visibly stale data, not misleading random data; and freeing the same block twice, instead of
corrupting the free list, ends the program with exit code 70.

Both flags work with both engines and do not change the program's output; `bash scripts/arena-test.sh` and
`bash scripts/memcheck-test.sh` measure this and prove that the built code's bytes in normal mode have no filling
and no guards (the cost in release mode is zero).

---

Cryptography and signature, automatic impl with `@derive`, `@` attributes with automatic tests, exact numbers, units of measurement, sure cleanup with `defer`, `panic` with a stack trace, floating-point arithmetic with `gh.math`, random numbers with `gh.rand`, time and calendar with `gh.time`, testing with `gh.test`, Unicode text boundaries with `gh.unicode`, and moving ownership with `sink`. Everything I have said on this path so far is
implemented in the language, tested, and its sample runs in this very file.

Concurrency and `async` and shaders and GPU are not on this path and have their own status in `docs/FEATURE_COVERAGE.md` and `docs/CAPABILITY_MATRIX.md`; read them there so you do not take what is not there yet for real.

---

## Step 62 — The end of a value's life: `Drop`

`defer` writes cleanup by hand; `Drop` leaves it to the type itself. If you write `impl Drop` for a type, every
variable of that type built in a function calls its own destructor when the function returns — without you calling it
anywhere. The `Drop` impl needs no separate trait declaration; it is built-in and accepts only one signature: `fn drop(self):`.

```ghoghnoos
struct Job:
    n: Int

impl Drop for Job:
    fn drop(self):
        print("پایان کار " + str(self.n))

fn work():
    let first = Job(n: 1)
    let second = Job(n: 2)
    print("در حال کار")

work()
print("تمام")
```
```text
در حال کار
پایان کار 2
پایان کار 1
تمام
```

The order is the same `defer` rule: newest first. `second` was built after `first`, so it is cleaned up sooner. This
order is the same in both engines and the destructor runs only when the last reference to the value is being released;
if you hold the same value in another variable too, the destructor is called once, not twice.

```ghoghnoos
struct Once:
    n: Int

impl Drop for Once:
    fn drop(self):
        print("یک‌بار " + str(self.n))

fn share():
    let a = Once(n: 5)
    let b = a
    print("دو متغیر")

share()
```
```text
دو متغیر
یک‌بار 5
```

The signature is strict: `drop` takes only `self`, returns nothing and accepts neither `inout` nor `sink`. Anything
else is rejected at compile time:

```ghoghnoos
struct Bad:
    n: Int

impl Drop for Bad:
    fn drop(self, extra: Int):
        print("نه")
```
```text
error [line 4]: Method «drop» in the «Drop» implementation does not match the trait signature
```

The release scope is the function's return, not the end of each block: a value built inside an `if` or a loop is cleaned up,
together with the rest of that function's values, all at once and newest first. Know one exception: the value a function returns is
not freed in the caller and its destructor does not run. Until this gap is fixed in the native engine, for cleanup of a
returned value put `defer` yourself.

---

## Step 63 — The `unsafe` block and `unsafe fn`

There are works the language does not allow by default, because it cannot prove they are correct. For these it has
two tools: the `unsafe:` block and the `unsafe fn`. Both are only a gate: inside them the same usual rules hold, but
calls that carry the "dangerous" label get permission; outside them, the same call is a compile-time error.

```ghoghnoos
unsafe fn half(n: Int) -> Int:
    return n / 2

fn widest(n: Int) -> Int:
    var t = 0
    unsafe:
        t = half(n) + 1
    return t

print(widest(40))
```
```text
21
```

Keep the risk small: call the `unsafe fn` exactly where it is needed, and draw the `unsafe:` block around the few
lines that really need it — not around the whole function. A call from safe code, from anywhere else, is rejected:

```ghoghnoos
unsafe fn half(n: Int) -> Int:
    return n / 2

print(half(40))
```
```text
error [line 4]: the call «half» is allowed only inside an unsafe block or an unsafe fn
```

Raw-memory intrinsics have the same gate. They work with a numeric address, so no checker can prove
they are correct; there are twelve of them: `__ptr` (the address of a text's bytes), `__buf` (a zeroed region of n bytes),
`__str_at`, `__peek`/`__peekb`/`__peek32` (reading 8, 1 and 4 bytes), `__poke`/`__pokeb`/`__poke32`,
`__memcpy`, `__fill32` and `__syscall`. Outside `unsafe` all are rejected:

```ghoghnoos
print(str(__peek(0)))
```
```text
error [line 1]: the call «__peek» is allowed only inside an unsafe block or an unsafe fn
```

Inside `unsafe`, however, they work and both engines give one result: take a region, take its address, write two 8-byte numbers
and read them —

```ghoghnoos
unsafe:
    let b = __buf(16)
    let a = __ptr(b)
    __poke(a, 42)
    __poke(a + 8, 7)
    print(str(__peek(a)) + " " + str(__peek(a + 8)))
    __memcpy(a, a + 8, 8)
    print(str(__peek(a)))
```
```text
42 7
7
```

All three widths `__peekb` (one byte, 0 to 255), `__peek32` (four bytes) and `__peek` (eight bytes) start from the same address,
and `__pokeb` writes one byte with the mask 255. `__fill32` fills n four-byte words with one value and
`__syscall` is a direct kernel call — the very thing the standard library itself is built on. Addresses are random
numbers and differ between two runs, so do not print the address; print a value you read from the address.

**Open:** `size_of`/`align_of`/`offset_of` are still open; the typed pointer came in the next step.

---

## Step 64 — The typed pointer: `*T` and `*mut T`

An address is a number, but a number whose type it does not carry. `*T` is a read-only pointer and `*mut T` a writable pointer;
both are one machine word and are built from `Int` with `as` or turned back into it. Take the address of something that really
has memory — for example `__ptr` on a text — not from a temporary value:

```ghoghnoos
unsafe:
    var buf: Str = __buf(32)
    var p: *mut Int = (__ptr(buf)) as *mut Int
    p[0] = 7
    p[1] = 35
    p[2] = p[0] * p[1]
    print("\{p[0]} \{p[1]} \{p[2]}\n")
```
```text
7 35 245
```

Rules:

- `p[i]` is the word sitting at address `p + 8*i`; the cells' spacing is always 8 bytes, not the type's size. `*p` is the same `p[0]`.
- `p + n`, `n + p` and `p - n` give a pointer and `p - q` gives the distance between two addresses **in bytes**; `p + 8` means the next word.
- `*T` and `*mut T` are two separate types: comparing or assigning one to the other is a compile error so you convert explicitly with `as`.
- Writing through a pointer only makes sense with `*mut T` and all these works are written only inside `unsafe` or `unsafe fn`.
- `&x` gives no address; it is a look at the value. If you want an address, take it from `__ptr` or `__buf`.
- Do not print the address: it differs between two runs. Print a value you read from the address.

The written type is optional: `as` itself brings the pointer's type and the variable takes the same. Writing needs `var`,
because `let` is closed once:

```ghoghnoos
unsafe:
    var buf: Str = __buf(24)
    let q = (__ptr(buf)) as *Int
    var w = (__ptr(buf)) as *mut Int
    w[0] = 11
    print("\{q[0]}\n")
```
```text
11
```

With a loop you can fill and sum a piece of memory like an array:

```ghoghnoos
unsafe:
    var buf: Str = __buf(32)
    var p: *mut Int = (__ptr(buf)) as *mut Int
    var i: Int = 0
    while i < 4:
        p[i] = i * i
        i = i + 1
    var sum: Int = 0
    i = 0
    while i < 4:
        sum = sum + p[i]
        i = i + 1
    print("sum=\{sum}\n")
```
```text
sum=14
```

Hold the bounds yourself: the language does not know how much room `p` has, so `p[9]` on a 32-byte buffer compiles too
and its behaviour depends on the memory around it. Until `size_of` arrives, take the size from the same number you gave `__buf`.

---

## Step 65 — Shared memory: `gh.shared`

Ordinary ownership has one owner. When two parts of a program must see one value, a memory block with an explicit counter
is needed: `shared_int(n)` builds such a block, its copies are the same block, and you raise and lower the counter yourself.
Writing from any copy is seen by the rest.

```ghoghnoos
import gh.shared
let s = shared_int(7)
let w = s.weak()
s.acquire()
print(s.get(), s.strong())
s.release()
s.release()
print(w.is_alive(), w.upgrade().is_some())
```
```text
7 2
false false
```

`acquire()` adds one to the counter and `release()` subtracts one; when it reaches zero, the block is marked "dead" and
`weak()` from then on only gives `is_alive() == false` and `upgrade()` gives `None` for it. This layer checks
nothing — if you `release()` more than the counter, the language does not stop you, and that is what you read in step 63:
hold the bounds yourself.

On top of this counter, `rc(v)` and `share()` divide a value unchanged among several owners: each copy carries the same
counter and `get()` gives the same value.

```ghoghnoos
import gh.shared
let a = rc("ققنوس")
let b = a.share()
print(a.get(), b.get(), a.strong(), a.is_unique())
a.release()
print(b.strong(), b.is_unique())
b.release()
print(b.is_alive())
```
```text
ققنوس ققنوس 2 false
1 true
false
```

The value stays inside the `Rc[T]` struct itself (not behind a raw pointer), so as long as a copy is alive the
memory manager sees its reference and does not collect it; breaking a cycle is also with `weak()`.

A copy you build yourself with `share()` is an owner, so when it leaves the scene it gives back its counter itself:
a function that builds a local copy frees it on return — and a parameter that only looks at it
returns untouched to the main owner.

```ghoghnoos
import gh.shared

fn hold(r: Rc[Int]) -> Int:
    let extra = r.share()
    return extra.strong()

let base = rc(5)
print(base.strong(), hold(base), base.strong())
```
```text
1 2 1
```

Read three numbers: before the call there is one owner, inside the function two owners, and after the return again one owner —
`extra` was freed at the function's end. If the parameter also had a destructor, the counter would not stay the same in interpreter and native engine;
the parameter is the second copy of a value whose owner is still the caller itself, so it is not cleaned up.

---

## Step 66 — First contact with the system: `gh.os_linux`

Until now you wrote in the language itself and used the language's libraries. Underneath all these there is another layer: the system kernel.
`gh.os_linux` turns the same numbers the kernel understands into named functions — the same work the higher
libraries are built on.

You see the five most-used works here; **the rest of the families** (socket and network, `epoll`, `io_uring`, `futex`, shared
memory and semaphore, the scheduler, process capabilities, clocks and dozens of other things) are in [Part 2 — Advanced reference](#part-2--advanced-reference),
each with a sample and real output.

**1. Writing to output, straight from the kernel.** `write_all` writes to the end of the text, because a write can be partial:

```ghoghnoos
import gh.os_linux

unsafe:
    let n = write_all(1, "از راه هسته\n")
    print("بایت", n)
```
```text
از راه هسته
بایت 21
```

**2. The file, without an extra layer.** `file_write` writes and `file_text` reads; the number it returns is the byte count:

```ghoghnoos
import gh.os_linux

unsafe:
    print("نوشت", file_write("/tmp/gh-begin.txt", "سلام"))
    print("خواند", file_text("/tmp/gh-begin.txt"))
```
```text
نوشت 8
خواند سلام
```

**3. A pipe between two ends, in one process.** `new_pipe()` gives two descriptors: reading and writing. `fd_at` picks
a member of it:

```ghoghnoos
import gh.os_linux

unsafe:
    let p = new_pipe()
    write_all(fd_at(p, 1), "یک پیام از لوله")
    close(fd_at(p, 1))
    print(read_all(fd_at(p, 0), 64))
    close(fd_at(p, 0))
```
```text
یک پیام از لوله
```

**4. Asking the kernel for an identity.** The process id changes on every run, so instead of the number itself we print that it is valid:

```ghoghnoos
import gh.os_linux

unsafe:
    print("شناسهٔ من", getpid() > 0)
    print("شناسهٔ پدر", getppid() > 0)
```
```text
شناسهٔ من true
شناسهٔ پدر true
```

**5. Handing work to the shell.** `run_shell` runs the command in the shell and gives `[exit code, output]`:

```ghoghnoos
import gh.os_linux

unsafe:
    let r = run_shell("printf 'سلام از پوسته'")
    print("کد", r[0])
    print("خروجی", r[1])
```
```text
کد 0
خروجی سلام از پوسته
```

Rules:

- These functions want `unsafe`: the `unsafe:` block means "I know what I am doing; the safety checks are lifted here".
- Errors come back, not exceptions: a negative number means failure, and `os_error_text(n)` gives the error text.
- A descriptor you open yourself, close yourself; forgetting `close` keeps the descriptor until the program ends.
- Each family has its own section in [the advanced reference](#part-2--advanced-reference): first its rule, then a sample, then the output.

Want to see the higher layer? The `gh.fs` module gives the same works with simpler names and error checking; in Part 2,
references 1 to 14 continue the same idea up to `io_uring` and `futex`.

## Step 67 — Exercises with answers

**1) Compute the sum of 1 to 100.**

```ghoghnoos
var sum = 0
for i in 1..101:
    sum = sum + i
print(sum)
```
```text
5050
```

**2) Print the multiplication table of 3.**

```ghoghnoos
for i in 1..6:
    print("3 ×", i, "=", 3 * i)
```
```text
3 × 1 = 3
3 × 2 = 6
3 × 3 = 9
3 × 4 = 12
3 × 5 = 15
```

**3) Write a function that gives the largest number of an array.**

```ghoghnoos
fn biggest(xs: [Int]) -> Int:
    var best = xs[0]
    for x in xs:
        if x > best:
            best = x
    return best

print(biggest([4, 9, 2, 7]))
```
```text
9
```

**4) From a list of names, pick only the names longer than 3 letters.**

```ghoghnoos
let names = ["علی", "سارا", "رضا", "محمد"]
let long = names.filter((n) => len(n) > 3)
print(long)
```
```text
["سارا", "محمد"]
```

**5) Write a program that returns the error with `Result` and raises it with `?`: safe division.**

```ghoghnoos
fn safe_div(a: Int, b: Int) -> Result[Int, Str]:
    if b == 0:
        return Err("تقسیم بر صفر")
    return Ok(a / b)

fn average(a: Int, b: Int) -> Result[Int, Str]:
    let d = safe_div(a + b, 2)?
    return Ok(d)

match average(10, 4):
    Ok(v):
        print("میانگین:", v)
    Err(msg):
        print("خطا:", msg)
```
```text
میانگین: 7
```

**6) Store a small phone book in a JSON file and read one person's number from it.**

```ghoghnoos
import gh.json

write_file("/tmp/tut/phone.json", "{\"ali\":\"0912\",\"sara\":\"0935\"}")
match json_parse(read_file("/tmp/tut/phone.json")):
    Some(j):
        print("شمارهٔ سارا:", json_text(json_get(j, "sara")))
    None:
        print("فایل خراب است")
```
```text
شمارهٔ سارا: 0935
```

**7) Check a file's integrity with a hash: if one byte changes, the hash changes.**

```ghoghnoos
import gh.sha3
import gh.crypto

fn utf8(s: Str) -> [Int]:
    var out: [Int] = []
    for i in 0..byte_len(s):
        out.push(byte_at(s, i))
    return out

write_file("/tmp/tut/data.txt", "سلام")
let h1 = hex(sha3_256(utf8(read_file("/tmp/tut/data.txt"))))
write_file("/tmp/tut/data.txt", "سلام!")
let h2 = hex(sha3_256(utf8(read_file("/tmp/tut/data.txt"))))
print("فایل دست‌نخورده است:", h1 == h2)
```
```text
فایل دست‌نخورده است: false
```

`false` means the file changed between the two reads. Updater programs use exactly this work to be sure the
downloaded file is intact and complete.

**8) Build a post-quantum seal with HMAC-SHA3-256: each time with the same key and message, the same 32 bytes come back.**

```ghoghnoos
import gh.sha3
import gh.crypto

let k = hmac_sha3_256([107], [109])
print(len(k), hex_encode(k))
```
```text
32 1b92d4a22666154356c30c31595306c7db17a27a0fb02efae867f69018d3a876
```

`hmac_sha3_256(key, msg)` takes the key and the message byte by byte (0..255) and runs the same RFC 2104 pattern on
SHA3-256 (FIPS 202): the block size is 136 bytes and a longer key is first hashed. For a seal and
signature built with SHA-3 instead of the SHA-2 family.

---

## Step 68 — Glossary

| Word | Simple meaning |
|---|---|
| Program | A list of instructions from top to bottom |
| Variable | A name for a value; `let` is immutable, `var` is mutable |
| Type | The kind of value: integer, floating point, string, true/false |
| Function | Named work with input and output |
| Argument | The input you give to a function |
| Array | An ordered list of values numbered from 0 |
| Map | A key → value table |
| struct | A package of several related values |
| enum | One of several named states |
| match | Opening the states and writing the work of each |
| Option | Maybe a value, maybe nothing |
| Result | Success or an error with a reason |
| closure | A small function written right there |
| Comment | An explanation for humans; starts with `#` |
| Compiler | A program that turns your code into a runnable program |
| Module | One code file that another file brings with `import` |
| JSON | A text format of data that all languages understand |
| Hash | The fixed fingerprint of a text; change one byte and all of it changes |
| Digital signature | Proof that a message is intact and comes from its origin, with a private key |
| Public/private key | A pair of keys, one public and the other only with its owner |
| Native | An executable file that runs directly as machine code, not with an interpreter |
| KDF | A function that builds a cryptography key from a password and a salt |
| Salt | A random value added to the password in a KDF |
| Escape | Writing a `\` before a quote or backslash to put it in text |
| Test | A program that checks another program's correctness |
| System call | A request from the operating system's kernel; it has a number and fixed arguments |
| Descriptor (fd) | A number the operating system gives to an open file or stream |
| errno | The system error number; the language returns it negative |
| Post-quantum | Cryptography that is not broken even with a quantum computer |
| Ciphertext | The encrypted output of a message; it opens only with the private key |

# Part 2 — Advanced reference

## Reference 1 — Entering `gh.os_linux`: writing, files and folders

A program written only in the language itself must, for works like "write this text to error output" or
"read this file", eventually ask the operating system. The language knows the raw number of each request
(`__syscall`, step 63), but writing a number and seven zeros in front of the reader means nothing; a shifted
number would not even give a compile error. The `gh.os_linux` module turns these numbers into named functions.

```ghoghnoos
import gh.os_linux

unsafe:
    let n = write_all(1, "از راه هسته\n")
    print("بایت", n)
    print("بستن", close(-1))
```
```text
از راه هسته
بایت 21
بستن -9
```

Read three things from the output:

- `21` is the byte count of that same text, not its character count: each Persian character is two bytes and `\n` is one.
- `-9` is a system error, the negated number of `EBADF`, meaning "this descriptor is not open". No error is swallowed;
  every function returns the same system contract.
- All four functions are `unsafe fn`: a descriptor and an address come from outside the language, so each call must itself be inside
  `unsafe` (step 63) — the checker makes no promise about what it does not see.

Rules:

- `write_all` loops to the end of the text, because a write can be partial (pipe, terminal).
- `read_all(fd, size)` reads up to that size and gives text; end of file or an error returns what was read.
- `close(fd)` and `exit_now(code)` are the same closing and ending. `exit_now` does not return.

A file path is text too, but the operating system reads it "up to the first zero" while the language's text has a length, not a terminator;
`open_read`/`open_write` do this conversion themselves. Two ready file functions are built on these same ones:
`file_write(path, text)` and `file_text(path)`.

```ghoghnoos
import gh.os_linux

unsafe:
    let n = file_write("/tmp/gh-tutorial.txt", "سلام")
    print("نوشت", n)
    print("خواند", file_text("/tmp/gh-tutorial.txt"))
    print("نبود", len(file_text("/tmp/gh-tutorial-nist.txt")))
    let a = mono_ns()
    let b = mono_ns()
    print("زمان جلو رفت", b > a)
```
```text
نوشت 8
خواند سلام
نبود 0
زمان جلو رفت true
```

`8` is not four Persian characters, it is eight bytes. A missing file gives empty text, not an error, because reading a file in
most programs is a "maybe"; the real system error is returned by the base functions. `mono_ns` gives monotonic time
in nanoseconds — monotonic means it never goes back, so it suits measuring an interval, unlike the calendar
clock.

File size and mapping it into memory are right here too: `file_size(path)` reads the size from the file info table
(a missing file gives a negative number), and `mmap_file(fd, len)` gives an address that can be read directly — without
copying the whole file into a text.

```ghoghnoos
import gh.os_linux

unsafe:
    file_write("/tmp/gh-size.txt", "ده بایت!")
    print("بایت‌های فایل", file_size("/tmp/gh-size.txt"))
    print("فایل نبودنی", file_size("/tmp/gh-nope-b.txt"))
```
```text
بایت‌های فایل 14
فایل نبودنی -1
```

`14` is the same eight characters of the text: each Persian character two bytes, space and `!` one. `-1` means "it did not work", and this time the error is
not swallowed — `file_size` kept the base contract, while `file_text` deliberately gives empty text.

Making a folder and moving a file also have four functions: `new_dir(path)`, `move_path(from, to)`, `del_file(path)` and `del_dir(path)`.

```ghoghnoos
import gh.os_linux

unsafe:
    del_file("/tmp/gh-l3/b.txt")
    del_dir("/tmp/gh-l3")
    print("پوشه", new_dir("/tmp/gh-l3"))
    print("فایل", file_write("/tmp/gh-l3/a.txt", "یک"))
    print("جابه‌جایی", move_path("/tmp/gh-l3/a.txt", "/tmp/gh-l3/b.txt"))
    print("قدیمی", file_size("/tmp/gh-l3/a.txt"))
    print("تازه", file_size("/tmp/gh-l3/b.txt"))
```
```text
پوشه 0
فایل 4
جابه‌جایی 0
قدیمی -1
تازه 4
```

`create_new` builds a file that does not exist already: if the name belongs to someone, the file is not even opened and `-17` comes.
This same uniqueness is the base of a lock file and a safe temporary file — two processes cannot own one name at the same time.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/gh-lk/t.txt"
    del_file(p)
    del_dir("/tmp/gh-lk")
    new_dir("/tmp/gh-lk")
    let fd = create_new(p, 384)
    print("ساخت", fd >= 0)
    print("نوشتن", write_all(fd, "x"), close(fd))
    print("بار دوم", create_new(p, 384))
    print("محتوا", file_text(p))
    del_file(p)
    del_dir("/tmp/gh-lk")
```
```text
ساخت true
نوشتن 1 0
بار دوم -17
محتوا x
```

The first two lines of the sample are "cleanup before start": making a folder that already exists gives a system error, so
we ignore the delete's result. After `move_path`, the old path is gone (`-1`) and the new path has the same four
bytes — it is a move, not a copy and delete.

Listing a folder and a pipe between two processes are right here too: `dir_names(path)` gives the names (without "." and ".."),
and `new_pipe()` the address of two descriptors that are read with `fd_at(p, 0)` (read) and `fd_at(p, 1)` (write).

```ghoghnoos
import gh.os_linux

unsafe:
    del_file("/tmp/gh-l6/b.txt")
    del_file("/tmp/gh-l6/a.txt")
    del_dir("/tmp/gh-l6")
    new_dir("/tmp/gh-l6")
    file_write("/tmp/gh-l6/a.txt", "a")
    file_write("/tmp/gh-l6/b.txt", "b")
    print("شمار", len(dir_names("/tmp/gh-l6")))
    let p = new_pipe()
    write_all(fd_at(p, 1), "لوله")
    close(fd_at(p, 1))
    print("خواند", read_all(fd_at(p, 0), 16))
    close(fd_at(p, 0))
```
```text
شمار 2
خواند لوله
```

A practical rule: `read_all` reads until the size or end of file, so on a pipe it waits until the write end is closed.
In the sample, `close` of the write end comes before reading, and that same order is what finishes it.

Putting the program to sleep also has two functions: `wait_ns(n)` and `wait_ms(ms)`, on `nanosleep`. With `mono_ns` you can
measure that it really slept:

```ghoghnoos
import gh.os_linux

unsafe:
    let a = mono_ns()
    wait_ms(5)
    let b = mono_ns()
    print("دست‌کم پنج میلی‌ثانیه", b - a >= 5000000)
```
```text
دست‌کم پنج میلی‌ثانیه true
```

We compare the number with "at least", not equality: the operating system can sleep longer, not shorter. This is the same
reason monotonic time suits measuring.

Walking a folder tree is another common work and needs no new function either: `walk(path)` uses the same `dir_names` and
`is_dir` recursively and gives the full path of every file under that folder.

```ghoghnoos
import gh.os_linux

unsafe:
    del_file("/tmp/gh-walk1/one.txt")
    del_file("/tmp/gh-walk1/sub/two.txt")
    del_dir("/tmp/gh-walk1/sub")
    del_dir("/tmp/gh-walk1")
    new_dir("/tmp/gh-walk1")
    new_dir("/tmp/gh-walk1/sub")
    file_write("/tmp/gh-walk1/one.txt", "1")
    file_write("/tmp/gh-walk1/sub/two.txt", "2")
    let fs = walk("/tmp/gh-walk1")
    var deep = 0
    for f in fs:
        if ends_with(f, "two.txt"):
            deep = 1
    print("شمار", len(fs))
    print("ژرف", deep)
    print("نبودنی", len(walk("/tmp/gh-walk-nope")))
```
```text
شمار 2
ژرف 1
نبودنی 0
```

`count 2` is two files, although one of them is a folder lower down; folders themselves do not come in the list and
`depth 1` says the lower file was found too. The walk order depends on the folder's order on disk, so the sample
does not print the order and only counts — an output that depends on disk layout is a bad test.

Reading a line is right here too: `read_line(fd)` gives one line, without the line-ending character, and at end of file
empty text. For standard input `stdin_line()` is the same with descriptor 0.

```ghoghnoos
import gh.os_linux

unsafe:
    let fd = open_write("/tmp/gh-line.txt")
    write_all(fd, "سلام دنیا\nسطر دوم\nبی‌پایان")
    close(fd)
    let r = open_read("/tmp/gh-line.txt")
    print("[" + read_line(r) + "]")
    print("[" + read_line(r) + "]")
    print("[" + read_line(r) + "]")
    print("[" + read_line(r) + "]")
    close(r)
```
```text
[سلام دنیا]
[سطر دوم]
[بی‌پایان]
[]
```

We asked for four lines and there were three: the fourth read gave `[]`, because there is no fourth line. The third line had no `\n`
and still came back whole — "end of file" and "end of line" are two separate things and both work correctly.

The buffer of this read has no fixed size: wherever it fills it doubles and carries the bytes already read
with it. So a long line is not cut either.

```ghoghnoos
import gh.os_linux

unsafe:
    var line = ""
    var i = 0
    while i < 300:
        line = line + "هجده‌نویسه‌ای! "
        i += 1
    let fd = open_write("/tmp/gh-long.txt")
    write_all(fd, line + "\n")
    close(fd)
    let r = open_read("/tmp/gh-long.txt")
    let got = read_line(r)
    print(len(line), len(got), bytes_len(bytes(got)))
    close(r)
```
```text
4500 4500 9000
```

All three numbers read together: we wrote 4500 characters and read 4500 characters — no character was lost — and those same
4500 characters are 9000 bytes, because each Persian letter is two bytes. If the buffer did not grow, the second number would stay somewhere around
2000.

Adding to the end of a file is right here: `file_append(path, text)` does not read the file and does not rewrite it;
the kernel itself moves the pointer to the end (`O_APPEND`). A missing file is created and the output is the byte count.

```ghoghnoos
import gh.os_linux

unsafe:
    print(file_write("/tmp/gh-log.txt", "خط یک\n"))
    print(file_append("/tmp/gh-log.txt", "خط دو\n"))
    print(file_append("/tmp/gh-log.txt", "خط سه\n"))
    let r = open_read("/tmp/gh-log.txt")
    print(read_line(r), read_line(r), read_line(r))
    close(r)
```
```text
10
10
10
خط یک خط دو خط سه
```

Each line is "line one": 5 characters and one `\n`. Each Persian letter is two bytes, so each line becomes 10 bytes and `10`
repeated three times. `file_write` first rewrites the file and the next two `file_append`s only add to the end;
that is why reading gave all three lines in a row.

A pipe takes flags too: `new_pipe_flags(2048)` is the same pipe with `O_NONBLOCK`, meaning reading an empty pipe
does not wait and returns sooner. `new_pipe()` itself is `new_pipe_flags(0)`.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = new_pipe_flags(2048)
    let r = fd_at(p, 0)
    let w = fd_at(p, 1)
    print("[" + read_all(r, 4) + "]")
    write_all(w, "اب")
    print("[" + read_all(r, 4) + "]")
    close(r)
    close(w)
```
```text
[]
[اب]
```

The first line is `[]` and the program did not end there: the pipe was empty and with `O_NONBLOCK` the read returned at once. If the
flag were zero, the same read would wait forever. `ab` is two characters and four bytes, so `read_all(r, 4)`
read exactly the requested size.

## Reference 2 — Reading and writing a piece of a file

Reading a piece from the middle of a file. `file_at(path, from, len)` jumps with `lseek` and
reads that same `len` bytes, not the whole file — for a large file only that piece comes into memory.
`from` and `len` are counted in **bytes**, not characters; so a slice that falls in the middle of a Persian character
gives a broken character. Count the bounds in bytes.

```ghoghnoos
import gh.os_linux

let p = "/tmp/qq_slice.txt"
unsafe:
    let w = file_append(p, "سلام دنیا")
    print("نوشت", w)
    print("[", file_at(p, 0, 8), "]")
    print("[", file_at(p, 9, 4), "]")
    print("[", file_at(p, 99, 4), "]")
    del_file(p)
```
```text
نوشت 17
[ سلام ]
[ دن ]
[  ]
```

The last line is empty because the file is 17 bytes and there is nothing from byte 99; the function gives empty text without an error.

Shortening a file without rewriting. `truncate_to(path, len)` does the same system work:
if the file is larger only its end is cut and the initial bytes are untouched, and if it is smaller
it is stretched to that same size. An output of zero means it was done and a negative number means the system refused.

```ghoghnoos
import gh.os_linux

let p = "/tmp/qq_trunc.txt"
unsafe:
    let w = file_append(p, "سلام دنیا")
    print("نوشت", w, "اندازه", file_size(p))
    print(truncate_to(p, 9), "[", file_text(p), "]")
    print(truncate_to(p, 13), "اندازه", file_size(p))
    del_file(p)
```
```text
نوشت 17 اندازه 17
0 [ سلام  ]
0 اندازه 13
```

The second line is zero and `[ سلام  ]`: "سلام" is 8 bytes and the ninth byte is a space; cutting at 9 bytes keeps exactly those
four letters and their space. The third line was stretched to 13 bytes and since the new bytes are zero,
the same previous text continues with a few empty bytes — the file length is 13, not 17.

Access mode and writing to disk. `file_mode(path)` returns the nine access bits
(`420` means `0644`), `chmod_path(path, mode)` changes it and `sync_file(fd)` makes sure
the data has landed on disk before returning.

```ghoghnoos
import gh.os_linux

let p = "/tmp/qq_mode.txt"
unsafe:
    file_write(p, "سلام")
    print("mode", file_mode(p))
    print(chmod_path(p, 384), "mode", file_mode(p))
    let w = open_write(p)
    print("sync", sync_file(w), close(w))
    del_file(p)
```
```text
mode 420
0 mode 384
sync 0 0
```

The numbers are octal, as seen in the file list: `420` means `0644` and `384` means `0600`.
If you ask `file_mode` for a missing file it gives `-1` and `chmod_path` returns negative too — the same
contract as the rest of this module's functions.

## Reference 3 — Folder descriptor and relative path

Opening a folder as a descriptor. `open_dir(path)` opens the folder and
`open_in(dirfd, name, flags)` opens a file by a short name inside that same folder, without the full
path being rebuilt every time.

```ghoghnoos
import gh.os_linux

let dir = "/tmp/qq_dir15"
unsafe:
    new_dir(dir)
    file_write(join_path(dir, "a.txt"), "ابجد")
    let d = open_dir(dir)
    let f = open_in(d, "a.txt", 0)
    print("توصیف‌گر", d >= 0, f >= 0, "[", read_all(f, 8), "]")
    close(f)
    let f2 = open_in(d, "a.txt", 0)
    print("دوباره باز شد", f2 > 0, "[", read_all(f2, 8), "]")
    close(f2)
    close(d)
    del_file(join_path(dir, "a.txt"))
    del_dir(dir)
```
```text
توصیف‌گر true true [ ابجد ]
دوباره باز شد true [ ابجد ]
```

The folder descriptor stays open after closing the inner file, so several files of the same folder can be opened one after another
by short name. `flags` has the same meaning as `open_read`/`open_write`.

Reading and deleting with a folder descriptor. `names_in(dirfd)` reads the names from the descriptor
itself and `del_in(dirfd, name)` deletes the file relative to that same folder — without building a full path.

```ghoghnoos
import gh.os_linux

let dir = "/tmp/qq_dir16"
unsafe:
    new_dir(dir)
    file_write(join_path(dir, "a.txt"), "ابجد")
    let d = open_dir(dir)
    print("نام‌ها", len(names_in(d)), seek_to(d, 0), len(names_in(d)))
    print("حذف", del_in(d, "a.txt"), "[", file_text(join_path(dir, "a.txt")), "]")
    print("دوباره حذف", del_in(d, "a.txt"))
    close(d)
    del_dir(dir)
```
```text
نام‌ها 1 0 1
حذف 0 [  ]
دوباره حذف -2
```

`seek_to(d, 0)` moves the folder pointer to the start, otherwise the second read would find nothing and give zero;
both reads are `1` because the folder has one file and "." and ".." are not counted. The second delete gives `-2`,
meaning "no such file" — the same negative contract of this module.

Making and moving relative. `new_dir_in(dirfd, name, mode)` creates a folder and
`move_in(from_fd, from_name, to_fd, to_name)` moves a name from one descriptor to another — both
relative to the descriptor, without a full path being built.

```ghoghnoos
import gh.os_linux

let dir = "/tmp/qq_dir17"
unsafe:
    new_dir(dir)
    let d = open_dir(dir)
    print("ساخت", new_dir_in(d, "in", 493), is_dir(join_path(dir, "in")))
    file_write(join_path(join_path(dir, "in"), "b.txt"), "یک")
    print("جابه‌جایی", move_in(d, "in", d, "out"), "[", file_text(join_path(join_path(dir, "out"), "b.txt")), "]")
    print("حذف", del_in(d, "out/b.txt"), del_dir(join_path(dir, "out")))
    close(d)
    del_dir(dir)
```
```text
ساخت 0 true
جابه‌جایی 0 [ یک ]
حذف 0 0
```

`493` is the same as `0o755`; if the folder exists already, `new_dir_in` returns negative. `move_in` gives
zero when the new name is free, and after that the file is read by the new name. `del_in` also accepts a
short path with `/` (`out/b.txt`), because the kernel opens it relative to that same descriptor.

Size and access relative. `size_in(dirfd, name)` and `mode_in(dirfd, name)` take the same
`stat`, but read the path relative to the open folder descriptor; no full path is built.

```ghoghnoos
import gh.os_linux

let dir = "/tmp/qq_dir18"
unsafe:
    new_dir(dir)
    let d = open_dir(dir)
    file_write(join_path(dir, "s.txt"), "abc")
    print("اندازه", size_in(d, "s.txt"), size_in(d, "nope.txt"))
    print("دسترسی", mode_in(d, "s.txt") > 256, mode_in(d, "nope.txt"))
    close(d)
    del_file(join_path(dir, "s.txt"))
    del_dir(dir)
```
```text
اندازه 3 -1
دسترسی true -1
```

`mode_in` gives only the low nine bits of the mode (`420` means `0o644` and `493` means `0o755`), so
`> 256` means "write access for the owner is on". Size and mode of a missing file are both `-1`,
the same contract the rest of this library's functions have.

Relative hard and soft link. `link_in` makes a second name for the same data and
`symlink_in` stores only a path's text; `readlink_in` gives that same text back.
All three work relative to the open folder descriptor, so no full path is needed.

```ghoghnoos
import gh.os_linux

let dir = "/tmp/qq_dir19"
unsafe:
    new_dir(dir)
    file_write(join_path(dir, "s.txt"), "abc")
    let d = open_dir(dir)
    print(link_in(d, "s.txt", d, "hard.txt"), size_in(d, "hard.txt"))
    print(symlink_in("s.txt", d, "soft.txt"), readlink_in(d, "soft.txt"))
    print(file_text(join_path(dir, "soft.txt")))
    del_in(d, "hard.txt")
    del_in(d, "soft.txt")
    close(d)
    del_file(join_path(dir, "s.txt"))
    del_dir(dir)
```
```text
0 3
0 s.txt
abc
```

A hard link gives the same data under a second name, so its size is the same `3` and both names are deleted
separately. A soft link keeps only the text `s.txt`, but reading it follows the path and
gives the same `abc`. `readlink_in` gives the target text, not the file's content; for a file that is not a link,
it returns empty text.

Querying the descriptor itself. `size_fd(fd)` and `mode_fd(fd)` take the same information
as `size_in`/`mode_in` from the open file descriptor; no path is read or built.

```ghoghnoos
import gh.os_linux

let dir = "/tmp/qq_dir20"
unsafe:
    new_dir(dir)
    file_write(join_path(dir, "s.txt"), "abc")
    let f = open_read(join_path(dir, "s.txt"))
    print(size_fd(f), mode_fd(f) > 256, close(f))
    del_file(join_path(dir, "s.txt"))
    del_dir(dir)
```
```text
3 true 0
```

The freshly built file has `0o600`, that is `384`; so `mode_fd(f) > 256` is true. These two functions
work after `open_read` too, while `size_in`/`mode_in` read the name relative to the open folder
and have nothing to do with the full path or the current folder.

Changing access and cutting, relative to the descriptor. `chmod_in` changes the mode of a name inside the
open folder and `truncate_fd` cuts the open file to the wanted length; neither builds a full
path.

```ghoghnoos
import gh.os_linux

let dir = "/tmp/qq_dir21"
unsafe:
    new_dir(dir)
    file_write(join_path(dir, "s.txt"), "abc")
    let d = open_dir(dir)
    print(chmod_in(d, "s.txt", 384), mode_in(d, "s.txt"))
    let f = open_in(d, "s.txt", 2)
    print(truncate_fd(f, 1), size_fd(f), close(f))
    print(file_text(join_path(dir, "s.txt")), del_file(join_path(dir, "s.txt")), close(d))
    del_dir(dir)
```
```text
0 384
0 1 0
a 0 0
```

`open_in(d, "s.txt", 2)` opens the same file for reading and writing (`2` means O_RDWR) and
`truncate_fd(f, 1)` brings its length to one byte; so the final text is only `a`. A name that does not
exist in `chmod_in` gives a negative number (`-2`), the same "negative means system error" contract.

## Reference 4 — Process id, user and environment

Querying the environment. `getpid()` gives the process id, `getcwd()` the current folder's path,
`chdir(path)` the move to another folder and `uname()` the kernel's name and version.

```ghoghnoos
import gh.os_linux

unsafe:
    print(getpid() > 0, len(getcwd()) > 0)
    print(chdir("/tmp"), getcwd())
    print(starts_with(uname(), "Linux"))
```
```text
true true
0 /tmp
true
```

`uname()` glues three things together with spaces: system name, version (`release`) and architecture. For this
reason the sample measures only its start and the output stays the same on every machine. `chdir` to a folder
that is not there gives `-2` and the current folder stays untouched.

The user and group ids of this same process are available too: `getuid()` and `getgid()` give the real value and
`geteuid()`/`getegid()` the effective value; in normal running both are the same and their difference is seen only
in `setuid` files. For stability `sync_file(fd)` writes data and metadata together
to disk and `sync_data(fd)` only the data itself. `getppid()` is the parent process's id, and
`umask(mask)` sets the permission mask of new files and returns the previous value — so by giving
that same output to it, the previous mode comes back and there is no need to know the initial value. `chmod_fd(fd, mode)`
and `chown_fd(fd, uid, gid)` do the same work on the open file, so if the file changes name or place in the middle
they still reach that same file.

At the same time `is_tty(fd)` says whether this descriptor is connected to a terminal or not — with a querying
`ioctl` request, so nothing changes and a plain file and a pipe answer no. `lock_fd(fd, op)`
takes an advisory lock on the open file (2 exclusive, 1 shared, 8 release, and with 4 added non-blocking)
and `signal_to(pid, sig)` sends a signal; with signal zero it only asks whether such a process exists.
`dup_fd(fd)` makes a fresh descriptor on the same file whose read position pointer is shared with the original,
and `dup2_fd(fd, into)` does the same on a chosen number — for connecting output to a known
place before running another program.

```ghoghnoos
import gh.os_linux

unsafe:
    print(getuid() == geteuid(), getgid() == getegid())
    let p = "/tmp/gh-sd.txt"
    del_file(p)
    let fd = open_write(p)
    print(write_all(fd, "x"), sync_data(fd), close(fd))
    print(file_size(p), del_file(p))
    print(getppid() > 0, getppid() != getpid())
    let om = umask(63)
    print(om >= 0, umask(om) == 63)
    let fm = open_write(p)
    print(chmod_fd(fm, 384), mode_fd(fm), close(fm), del_file(p))
    let ft = open_write(p)
    print(is_tty(ft), close(ft), del_file(p))
    print(signal_to(getpid(), 0), signal_to(getppid(), 0))
    let la = open_write(p)
    let lb = open_write(p)
    print(lock_fd(la, 2), lock_fd(lb, 6), lock_fd(la, 8), close(la), close(lb))
    let duf = open_write(p)
    print(write_all(duf, "xyz"), close(duf))
    let rd = open_read(p)
    let d2 = dup_fd(rd)
    let d3 = dup2_fd(d2, 40)
    print(d2 > rd, d3, read_all(d3, 8), read_all(rd, 8), close(40), close(rd), close(d2))
```
```text
true true
1 0 0
1 0
true true
true true
0 384 0 0
false 0 0
0 0
0 -11 0 0 0
3 0
true 40 xyz  0 0 0
```

For writing at a chosen place of a file without moving the pointer, there is `write_at(fd, from, text)`
(the same `pwrite`): several writes on one open descriptor do not overwrite each other. And
`sendfile_fd(out_fd, in_fd, count)` pours a file's bytes straight into another descriptor,
without the content coming into the program's memory; it is made for sending a file to a pipe or socket and
goes to end of file or the `count` cap and returns the number of bytes moved.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/gh-wa.txt"
    del_file(p)
    let f = open_write(p)
    print(write_all(f, "0123456789"), write_at(f, 2, "XY"), close(f))
    print("[", file_text(p), "]", file_size(p))
    let s = "/tmp/gh-sf.txt"
    file_write(s, "سلام")
    let sfd = open_read(s)
    let pip = new_pipe()
    let out = fd_at(pip, 1)
    let inn = fd_at(pip, 0)
    print(sendfile_fd(out, sfd, 16), close(sfd), close(out))
    print("[", read_all(inn, 16), "]", close(inn))
    print(sendfile_fd(0 - 1, 0 - 1, 4) < 0, del_file(s), del_file(p))
```
```text
10 2 0
[ 01XY456789 ] 10
8 0 0
[ سلام ] 0
true 0 0
```

`write_at` does not move the file pointer and gives a negative number for an invalid descriptor. The text `سلام`
is eight bytes, so `sendfile_fd` reports the same 8 and has not yet reached the cap of 16.

The open flags of a descriptor are read with `fd_flags(fd)` and changed with `set_fd_flags(fd, flags)`
(the same `fcntl` with `F_GETFL` and `F_SETFL`). For non-blocking mode you need not build the flags
by hand: `set_nonblock(fd, on)` turns only the `O_NONBLOCK` bit on or off and does not touch the rest.
With this, reading from an empty pipe does not block.

```ghoghnoos
import gh.os_linux

unsafe:
    let pip = new_pipe()
    let r = fd_at(pip, 0)
    let w = fd_at(pip, 1)
    print(fd_flags(r) >= 0, set_nonblock(r, true), fd_flags(r) >= 2048)
    print(read_all(r, 4) == "", set_nonblock(r, false), fd_flags(r) < 2048)
    print(write_all(w, "okay"), read_all(r, 4), fd_flags(0 - 1) < 0, close(w), close(r))
```
```text
true 0 true
true 0 true
4 okay true 0 0
```

First line: the flags were read, `set_nonblock` returned zero (success) and bit 2048 is on. Second line: the
empty pipe in non-blocking mode gave empty text, the mode was switched off and the bit was taken back. Third line: writing four bytes
`okay` and reading the same four bytes; and for an invalid descriptor `fd_flags` returns a negative number.

A pipe is one-way; for two simultaneous ends there is `new_socket_pair(kind)` (the same `socketpair`):
a pair of connected descriptors where whatever is written into one is read from the other. `kind`
is the socket type: `1` stream, `2` datagram. It returns the addresses and the numbers are read with `fd_at`.

```ghoghnoos
import gh.os_linux

unsafe:
    let sp = new_socket_pair(1)
    let a = fd_at(sp, 0)
    let b = fd_at(sp, 1)
    print(a >= 0, b >= 0, a != b)
    print(write_all(a, "ping"), read_all(b, 4))
    print(write_all(b, "pong"), read_all(a, 4), close(a), close(b))
```
```text
true true true
4 ping
4 pong 0 0
```

we took two valid and distinct numbers, `ping` went in one side and came out the other, and `pong` went the reverse way.
An invalid type (for example `99`) returns a negative number.

## Reference 5 — Bits, numbers and file time

Count of set bits. `popcount(x)` counts the set bits of a 64-bit value; in
the native program this is done with a processor instruction and the interpreter gives the same result.

```ghoghnoos
print(popcount(0), popcount(255), popcount(-1))
print(popcount(8) == 1, popcount(1023))
```
```text
0 8 64
true 10
```

`255` has eight set bits in binary and `-1`, in two's complement, has all 64 of its bits set. The same counting
is used in the language to count members of bit sets and to find the first set bit, and the native
program hands it to a processor instruction, not to a loop.

First and last set bit. `lowbit(x)` gives the position of the lowest set bit
and `highbit(x)` the highest one. For zero the values are explicit, not undefined: `lowbit(0)`
is 64 and `highbit(0)` is -1.

```ghoghnoos
print(lowbit(0), lowbit(8), lowbit(12))
print(highbit(0), highbit(12), highbit(-1))
```
```text
64 3 2
-1 3 63
```

`12` in binary is `1100`, so its lowest set bit is at position 2 and its highest at 3. With these two
functions table search and bit sets become a small computation, not a loop.

File times. `set_file_times(path, atime, mtime)` sets the access and modification times
and `file_mtime(path)` reads the modification time back; both are seconds since the Unix epoch.
A positive number is an exact time, `0` means "right now" and `0 - 1` means "do not touch", so you can change
just one of the two times.

```ghoghnoos
import gh.os_linux

let p = "/tmp/qq_mtime.txt"
unsafe:
    file_write(p, "ab")
    print(set_file_times(p, 1700000000, 1700000000))
    print(file_mtime(p))
    print(file_mtime("/tmp/qq_mtime_none/x"))
    del_file(p)
```
```text
0
1700000000
-1
```

The first line is zero, meaning the kernel accepted the time, and the next read gives back the same second. A missing file
returns `-1`, the same negative convention of this module, so you can ask "does it have this time"
without throwing an exception.

## Reference 6 — Socket, network and waiting

A local named socket. `new_socket(kind)` creates a Unix-domain socket,
`bind_path` gives it a path-like name, `listen_fd` makes it listen and the other side connects to the same path with
`connect_path`; `accept_fd` returns the new conversation and the listening socket itself
stays open. Unlike a pipe, two separate processes can also reach each other this way because
its name is visible in the file system.

```ghoghnoos
import gh.os_linux

let p = "/tmp/qq_sock.sock"
unsafe:
    del_file(p)
    let srv = new_socket(1)
    print(bind_path(srv, p), listen_fd(srv, 4))
    let cli = new_socket(1)
    let ok = connect_path(cli, p)
    let peer = accept_fd(srv)
    print(ok, peer > 0, write_all(peer, "پاسخ\n"), read_line(cli))
    close(peer)
    close(cli)
    close(srv)
    print(del_file(p))
```
```text
0 0
0 true 9 پاسخ
0
```

Both zero means the name was taken and the socket is listening. The 9 is the number of bytes written: `پاسخ` is four
Persian characters, two bytes each, plus the newline character; and `read_line` gives the same back on the other
side without the `\n`, so the two sides really did meet. `del_file` at the end removes the name from the file system,
otherwise the next connection to the same path gets "address in use".

Waiting on several descriptors. `poll_ready(fds, for_write, timeout_ms)` makes one
system call and says which descriptors are ready, instead of the program reading one by one and
blocking. The output is the list of ready descriptors, and an empty list means none of them within the timeout.

```ghoghnoos
import gh.os_linux

unsafe:
    let pp = new_pipe()
    let r = fd_at(pp, 0)
    let w = fd_at(pp, 1)
    print(len(poll_ready([r], false, 0)))
    write_all(w, "x")
    print(len(poll_ready([r], false, 100)), len(poll_ready([w], true, 0)))
    close(r)
    close(w)
```
```text
0
1 1
```

The first line is zero because the pipe is still empty and the timeout is zero too: it asked and the answer was "none". After writing one
byte, reading the pipe is ready and the write end is always ready, since the pipe has room; so
both numbers become 1. This is what lets a single-threaded program go, without waiting, to the work
that is actually ready.

Network with a port number. `new_socket_domain(2, 1)` creates an IPv4 network socket of the
stream type, `bind_ip` binds it to a port (or with 0, any port the kernel gives), `local_port`
tells the real number and `connect_ip` takes the address as four numbers in a row. Again the same
`listen_fd` and `accept_fd` do the work, because only the address changed.

```ghoghnoos
import gh.os_linux

unsafe:
    let srv = new_socket_domain(2, 1)
    print(bind_ip(srv, 0), listen_fd(srv, 4))
    let port = local_port(srv)
    let cli = new_socket_domain(2, 1)
    print(connect_ip(cli, 127, 0, 0, 1, port))
    let peer = accept_fd(srv)
    print(write_all(peer, "سلام\n"), read_line(cli))
    close(peer)
    close(cli)
    close(srv)
```
```text
0 0
0
9 سلام
```

Port 0 means "whatever is free", so the test does not depend on a fixed port and `local_port` gives the number
the kernel chose. The 9 is the number of bytes written (four Persian characters, two bytes each, plus the
newline) and the other side read the same word without the `\n`. The loopback to 127.0.0.1 stays inside, so
no packet leaves this machine.

Independent packets. `send_to(fd, message, a, b, c, d, port)` sends one packet to the given
address and `recv_text(fd, max_len)` receives one; the socket is of type 2 (datagram),
so no connection is established and each packet lands directly in its place.

```ghoghnoos
import gh.os_linux

unsafe:
    let a = new_socket_domain(2, 2)
    let b = new_socket_domain(2, 2)
    bind_ip(a, 0)
    bind_ip(b, 0)
    let pa = local_port(a)
    let pb = local_port(b)
    print(send_to(b, "پینگ", 127, 0, 0, 1, pa), recv_text(a, 64))
    print(send_to(a, "پونگ", 127, 0, 0, 1, pb), recv_text(b, 64))
    close(a)
    close(b)
```
```text
8 پینگ
8 پونگ
```

The number 8 is the byte count of the packet: `پینگ` is four Persian characters, two bytes each. Unlike the pipe and the
path socket, here each send is a separate unit and the boundaries stay: reading gives exactly the same packet,
not glued-together ones. Both sides first sat on port 0 on their own machine and then took each other's
address from `local_port`.

Socket options. `set_socket_opt(fd, opt, value)` sets one numeric option at the socket level
and `get_socket_opt(fd, opt)` reads it back; an option that does not exist returns `0 - 1`
so the program learns the kernel does not have it.

```ghoghnoos
import gh.os_linux

unsafe:
    let s = new_socket_domain(2, 1)
    print(get_socket_opt(s, 2))
    print(set_socket_opt(s, 2, 1), get_socket_opt(s, 2))
    print(get_socket_opt(s, 999))
    close(s)
```
```text
0
0 1
-1
```

Option 2 is "address reuse": before it was zero, after setting it became 1. Its job is to make closing the server
and reopening on the same port possible at once, instead of the kernel holding the port for a
few minutes. The number 999 is a fake option and the kernel rejected it; this is the way to ask
the system, without guessing.

The epoll driver. `epoll_new()` creates a descriptor whose job is to watch other descriptors;
`epoll_watch` hands each one to it with its interest mask (1 read, 4 write) and
an arbitrary id, and `epoll_wait` returns only the ready ones with the same id, so
even with a thousand connections the work is one call.

```ghoghnoos
import gh.os_linux

unsafe:
    let ep = epoll_new()
    let pp = new_pipe()
    print(ep > 0, epoll_watch(ep, fd_at(pp, 0), 1, 7))
    print(len(epoll_wait(ep, 4, 30)))
    write_all(fd_at(pp, 1), "z")
    let ev = epoll_wait(ep, 4, 100)
    print(len(ev), ev[0], ev[1], epoll_unwatch(ep, fd_at(pp, 0)))
    close(fd_at(pp, 0))
    close(fd_at(pp, 1))
    close(ep)
```
```text
true 0
0
2 1 7 0
```

The second line is zero because the pipe is empty and the timeout is 30 ms; zero means "none became ready", not an error.
After writing one byte, the same descriptor became read-ready and the list came back with two entries: mask 1 (readable)
and the same id 7 we had given. `epoll_unwatch` also returned zero,
meaning the descriptor was taken off the driver.

The addresses of both ends. `peer_addr(fd)` says in text form who is on the other side and
`local_addr(fd)` says what address you yourself are sitting on; both are useful for logs and for deciding
about a client, and if the socket is closed or invalid they give empty text.

```ghoghnoos
import gh.os_linux

unsafe:
    let srv = new_socket_domain(2, 1)
    bind_ip(srv, 0)
    listen_fd(srv, 4)
    let port = local_port(srv)
    let cli = new_socket_domain(2, 1)
    connect_ip(cli, 127, 0, 0, 1, port)
    let peer = accept_fd(srv)
    print(starts_with(peer_addr(peer), "127.0.0.1:"), peer_addr(peer) == local_addr(cli))
    print(peer_addr(999999) == "")
    close(peer)
    close(cli)
    close(srv)
```
```text
true true
true
```

The two sides are one connection, so the address the server reads for its peer is the same the client reads for
itself — this equality is the best proof that both are talking about one conversation. The invalid number
also gave empty text, so the program can ask "is anybody there?" without an exception.

## Reference 7 — Named pipe, scatter IO and tree watch

A named pipe. `new_fifo(path, mode)` creates a node of the FIFO kind: like a pipe one
side writes and the other reads, but its name is in the file system, so two separate processes can also
reach it. `file_type` says the node type and `file_mode` only the access bits.

```ghoghnoos
import gh.os_linux

let p = "/tmp/qq_fifo"
unsafe:
    del_file(p)
    print(new_fifo(p, 438))
    print(file_type(p) / 4096, file_mode(p) > 0)
    print(del_file(p))
```
```text
0
1 true
0
```

The first zero means the node was created. Dividing `file_type` by 4096 gives 1, the marker of a named pipe
(a regular file is 2, a directory 4), and `file_mode` has a number greater than zero. Its exact value depends on the
shell's `umask`: the requested permissions are masked with it, so the test only asks "is there a permission
or not". There is also `new_node`, which does the same with any node type and a device number.

Scattered reading and writing. `write_vec(fd, parts)` writes several texts in one call
and `read_vec(fd, sizes)` reads several pieces with the requested sizes in one call. Its use is a header
and body that arrive or leave together, without the program gluing them in memory.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = new_pipe()
    print(write_vec(fd_at(p, 1), ["ab", "cd", "e"]))
    let r = read_vec(fd_at(p, 0), [2, 5])
    print(len(r), r[0], r[1])
```
```text
5
2 ab cde
```

Five bytes went in three pieces and nobody put them together. The reading asked for two pieces: the first pair filled up
and the three remaining bytes sat in the second piece, so it became `cde`. A piece that gets no bytes does not appear in the output;
this is what makes `len` meaningful: "how many pieces filled", not "how many I asked". On a pipe and a terminal writing
can be partial, so `write_vec` returns the count of written bytes and completing the rest is the caller's job —
`write_all` runs this loop for one text; `write_vec` does not for several pieces.

Copy-free moving. `splice_fd(from, to, len, flags)` moves bytes between a pipe
and another end (file, terminal, socket) directly in the kernel, without them entering the program's memory;
one of the two ends must be a pipe. The read and write positions of both ends advance automatically.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/gh-splice.txt"
    file_write(p, "splice moves bytes")
    let pipe = new_pipe()
    let fd = open_read(p)
    print(splice_fd(fd, fd_at(pipe, 1), 9, 0), read_all(fd_at(pipe, 0), 9))
    print(splice_fd(fd, fd_at(pipe, 1), 6, 0), read_all(fd_at(pipe, 0), 6))
    let out = open_write("/tmp/gh-splice-out.txt")
    print(splice_fd(fd_at(pipe, 0), out, 4, 2) < 0)
    print(close(fd), close(out), close(fd_at(pipe, 0)), close(fd_at(pipe, 1)))
```
```text
9 splice mo
6 ves by
true
0 0 0 0
```

The first time 9 bytes and the second time 6 bytes went: the second call continued from the same place in the file, not from its start —
this is the difference of `splice` from `sendfile`, which reads each time from that file's current marker. The flag `2`
says do not wait: the empty pipe has no data, so we got a negative number instead of a hung program. Flag `1`
also exists, letting the kernel move memory pages instead of the content.

Watching files. `watch_new(flags)` creates a watch driver, `watch_add(fd, path, mask)`
hands it a path and `watch_events(fd, n)` reads the ready events. Mask `8` means
"closed after writing", `2` "content changed", `256` create, `512` delete and `4095` everything.

```ghoghnoos
import gh.os_linux

unsafe:
    let dir = "/tmp/gh-watch"
    new_dir(dir)
    let w = watch_new(2048)
    let wd = watch_add(w, dir, 8)
    file_write(join_path(dir, "a.txt"), "one")
    wait_ms(40)
    let ev = watch_events(w, 16)
    print(len(ev), ev[0])
    print(len(watch_events(w, 16)))
    print(watch_remove(w, wd), close(w))
```
```text
1 8 a.txt
0
0 0
```

The kernel writes the events onto the driver itself; we only read. Each event is one text: the mask number and
the file name — here `8` and `a.txt`. Because we watched the directory, the member inside it came; if we had watched
the file itself the name would be empty, not the file's own name. The flag `2048` in `watch_new` says non-blocking: reading from
an empty driver returns zero and the program does not hang — exactly what the second row shows. `wd` is the id of the same
watch and `watch_remove` takes it off.

Disk space. `disk_space(path)` asks about the file system the path is in
and gives four numbers: block size, total blocks, free blocks and blocks available to the user.

```ghoghnoos
import gh.os_linux

unsafe:
    let d = disk_space("/tmp")
    print(len(d), d[0] >= 512)
    print(d[1] > 0, d[2] <= d[1])
    print(len(disk_space("/no/such/path")))
```
```text
4 true
true true
0
```

The first number is the block size (at least 512 bytes; here 4096) and the other three are block counts, not bytes;
multiply by the first number
yourself to get bytes. "Free" is what the kernel can give and "available" is what
can be had without crossing the user's quota. A missing path gives an empty list, not zero: no answer is
different from a zero answer.

## Reference 8 — System state, resources and signals

System state. `sys_info()` takes four numbers from the kernel: uptime seconds,
total memory, free memory and the process count.

```ghoghnoos
import gh.os_linux

unsafe:
    let s = sys_info()
    print(len(s), s[0] > 0)
    print(s[1] > 0, s[2] <= s[1], s[3] > 0)
```
```text
4 true
true true true
```

Memory is in bytes; the kernel's raw count is in `mem_unit` units and is multiplied by it right there, so the number
you get matches `MemTotal` in `/proc/meminfo`.

Kernel counter and timer. `event_new` creates an 8-byte descriptor that grows with each write
and resets to zero on reading; `timer_new`/`timer_set`/`timer_wait` are a timer in descriptor form
that only returns from reading when its deadline arrives.

```ghoghnoos
import gh.os_linux

unsafe:
    let ef = event_new(0, 2048)
    print(event_add(ef, 5), event_add(ef, 2))
    print(event_take(ef))
    let tf = timer_new(1, 0)
    timer_set(tf, 20000000, 0)
    print(timer_wait(tf))
```
```text
8 8
7
1
```

Each write is 8 bytes, so `8 8` is the byte count written, not the values; the accumulated value is given by
`event_take`: 5 + 2 = 7. The timer gave one wakeup 20 million nanoseconds (20 ms) later,
so `1`. With these descriptors the program can wait on several things at once — the
same job `epoll_wait` does with one number.

Resource consumption. `self_usage()` takes three numbers from the kernel: user time, system time and
peak resident memory.

```ghoghnoos
import gh.os_linux

unsafe:
    let u = self_usage()
    print(len(u))
    print(u[0] >= 0, u[1] >= 0, u[2] > 0)
```
```text
3
true true true
```

The first two numbers are nanoseconds and the sum of time over all the program's threads, not wall-clock; the third is kilobytes.
These three numbers are what `time` and `top` show.

Directory listing with each member's type. `dir_entries(path)` is the same walk as `dir_names`, but
gives a `[name, type]` pair for each member and takes the type from the same kernel record, not from a separate `stat`.
The types are: `file`, `dir`, `link`, `fifo`, `socket`, `char`, `block` and `unknown`.

```ghoghnoos
import gh.os_linux

unsafe:
    del_file("/tmp/gh-l8/soft")
    del_file("/tmp/gh-l8/a.txt")
    del_dir("/tmp/gh-l8/sub")
    del_dir("/tmp/gh-l8")
    new_dir("/tmp/gh-l8")
    file_write("/tmp/gh-l8/a.txt", "a")
    new_dir("/tmp/gh-l8/sub")
    let d = open_dir("/tmp/gh-l8")
    symlink_in("a.txt", d, "soft")
    close(d)
    let es = dir_entries("/tmp/gh-l8")
    var files = 0
    var dirs = 0
    var links = 0
    for e in es:
        if e[1] == "file":
            files += 1
        if e[1] == "dir":
            dirs += 1
        if e[1] == "link":
            links += 1
    print(len(es), files, dirs, links)
```
```text
3 1 1 1
```

The symbolic link `soft` counted as `link`, not `file`, because the kernel gives the type of the link itself and does not follow
its target; this is why walking a tree does not need to `stat` every member again. If the file system gives no type,
`unknown` comes back, and that is where a `stat` is needed.

Process resource limits. `resource_limit(res)` gives the `[soft limit, hard limit]` pair of one resource
and `set_resource_limit(res, soft, hard)` changes it; both sit on system call 302
(`prlimit64`) and their first argument is zero, meaning "this process". The resource numbers are fixed:
0 CPU time, 1 file size, 2 data size, 3 resident stack, 4 crash core size, 7 the number
of open descriptors, 8 the process count. The soft limit is what is applied now and the hard limit is the highest place
the soft can be raised to; raising the hard limit needs root and lowering it does not come back.

```ghoghnoos
import gh.os_linux

unsafe:
    let nf = resource_limit(7)
    print(len(nf), nf[1] >= nf[0])
    print(set_resource_limit(4, 0, 0), resource_limit(4))
    print(resource_limit(999))
```
```text
2 true
0 [0, 0]
[-1, -1]
```

The open descriptor count always has a hard limit greater or equal to the soft, so `true`. We set the crash core limit to zero
and reading it back gave the same `[0, 0]`; the first zero means the call succeeded. The number 999 is a
nonexistent resource and the kernel gives `EINVAL`, so both limits become -1 and the program does not crash.

## Reference 9 — Memory, anonymous file and scheduling

Signals instead of killing. `block_signal(sig)` blocks a signal in this process
(14 = `rt_sigprocmask`), `signal_fd(mask)` creates a descriptor that delivers blocked signals as
records (282 = `signalfd`), and `signal_take(fd)` reads one record and returns the signal number.
Each signal's bit in `mask` is the same `1 << (sig - 1)`.

```ghoghnoos
import gh.os_linux

unsafe:
    print(block_signal(10))
    let sfd = signal_fd(1 << 9)
    print(sfd > 0)
    print(signal_to(getpid(), 10))
    print(signal_take(sfd))
    print(close(sfd))
```
```text
0
true
0
10
0
```

The first zero means blocking SIGUSR1 was done. Then we sent the same signal to ourselves with `signal_to`; since it was blocked
the program did not die and the record sat in the descriptor. `signal_take` waited until the record arrived
and gave `10`, and the last zero closes the descriptor. Had we not blocked the signal, that same third line
would have killed the program — this is the difference of signalfd from an ordinary signal.

## Reference 10 — Child, exec and file identity

An anonymous file in memory. `memfd_create(name, flags)` gives a descriptor that is
read and written like a regular file but lives at no path (319 = `memfd_create`), and
`sleep_ns(ns)` puts the thread to sleep (35 = `nanosleep`). Together these mean the program can keep
temporary data in memory and hand it to a child without creating a file.

```ghoghnoos
import gh.os_linux

unsafe:
    let fd = memfd_create("demo", 0)
    print(write_all(fd, "سلام"), seek_to(fd, 0), read_all(fd, 8))
    print(close(fd))
    print(sleep_ns(1000000))
```
```text
8 0 سلام
0
0
```

`۸` is the count of written bytes (each Persian letter is two bytes), `0` moves the cursor to the start, and
`سلام` is what was read. The next `0` closes the descriptor — and at that moment the in-memory file is wiped,
because nobody points to it anymore. The last `0` means it slept a full millisecond.

Writing to a file through memory. `mmap_file_rw(fd, len)` gives a map that is both
readable and writable (9 = `mmap` with protection 3 and a shared map), `sync_map(addr, len)` writes the changes
to the file (26 = `msync`), and `unmap` takes the map down. `open_rw` is needed too, because a writable
map needs a read-write descriptor (O_RDWR = 2) and the kernel rejects `open_write`.

```ghoghnoos
import gh.os_linux

unsafe:
    del_file("/tmp/gh-l9/map.txt")
    del_dir("/tmp/gh-l9")
    new_dir("/tmp/gh-l9")
    write_file("/tmp/gh-l9/map.txt", "ghoghnoos")
    let fd = open_rw("/tmp/gh-l9/map.txt")
    let a = mmap_file_rw(fd, 9)
    __pokeb(a, 71)
    print(sync_map(a, 9), unmap(a, 9), close(fd))
    print(read_file("/tmp/gh-l9/map.txt"))
```
```text
0 0 0
Ghoghnoos
```

The file was written with `ghoghnoos` and began with a lowercase letter. One byte with `71` (`G`) at the map's address
was changed; not with `write`, but by writing into memory. The three zeros of the first line mean sync, taking the map down
and closing the descriptor all succeeded, and the second line shows the change really sat in the file. If we had not called
`sync_map`, the kernel would write it sooner or later by itself, but the timing would not be in the program's hands.

The thread's name in the system's process list. `set_thread_name(name)` sets the current thread's name
(157 = `prctl`, job 15 = `PR_SET_NAME`) and `thread_name()` reads it back (job 16 =
`PR_GET_NAME`). The name shows up to 15 bytes in `top`, `ps -L` and `/proc/self/comm`, and for finding a
program's workers among hundreds of processes this is enough.

```ghoghnoos
import gh.os_linux

unsafe:
    print(set_thread_name("gh-worker"))
    print(thread_name())
    print(thread_name() == "gh-worker")
```
```text
0
gh-worker
true
```

Zero means the name was set. `prctl` wants a zero-terminated string; if we give the string
without a terminator, the kernel reads up to 16 bytes and later letters stick to the name too. The second line is the same name
and `true` means the string we read is byte for byte what we set.

Sleep until an absolute moment. `sleep_until(deadline_ns)` puts the thread to sleep until a moment on the monotonic
clock (230 = `clock_nanosleep` with `TIMER_ABSTIME`). Its difference from `sleep_ns` is that
here you say "wake up by this moment", not "sleep this long"; so the delay of earlier work is not accumulated in the next loop iteration
and timing stays exact.

```ghoghnoos
import gh.os_linux

unsafe:
    let t0 = mono_ns()
    print(sleep_until(t0 + 3000000))
    print((mono_ns() - t0) >= 3000000)
```
```text
0
true
```

`0` means it slept until that moment without any signal waking it. The second line checks that at least three milliseconds
have passed from `t0`; `true` means exactly that. In the loop you set the next moment as `t0 + n * period` so the error
of each round does not accumulate.

Sending a signal with a process number has one danger: between reading the number and sending the signal, that
process can die and the kernel gives the same number to a fresh process; the signal then reaches
an innocent one. A process descriptor closes this gap.

`pid_fd(pid)` takes a descriptor for a process (434 = `pidfd_open`) and
`pid_signal(fd, sig)` sends a signal with the same descriptor (424 = `pidfd_send_signal`). Signal zero
sends nothing and only asks for permission.

```ghoghnoos
import gh.os_linux

unsafe:
    let fd = pid_fd(getpid())
    print(fd > 0)
    print(pid_signal(fd, 0), close(fd))
    print(pid_fd(999999) < 0)
```
```text
true
0 0
true
```

`true` means we took a descriptor for ourselves. `0 0` means we have permission to send the signal and closing
the descriptor succeeded too. The third line says a process number that does not exist gives no descriptor and `pid_fd`
returns a negative number — the program does not crash. The same descriptor can be handed to `poll` so that a process's death
is reported without building a waiting loop.

How many processors I have. `cpu_count()` counts the bits of the affinity mask
(204 = `sched_getaffinity`), so it gives the same number `nproc` and `taskset` see, not the count of
physical cores; in a virtual machine and a container this difference matters. `yield_cpu()` also gives the turn to another
thread on the same processor (24 = `sched_yield`).

```ghoghnoos
import gh.os_linux

unsafe:
    print(cpu_count() >= 1)
    print(yield_cpu())
```
```text
true
0
```

`true` means at least one processor is available — the exact number depends on the machine and in the tutorial we put no number
so that it is right on every machine. `0` means yielding the turn was done; in a short waiting loop
this is better than spinning empty.

Copying without crossing the program's memory. `copy_range(in_fd, out_fd, len)` moves data from one
descriptor to another (326 = `copy_file_range`) and returns the count of copied bytes.
For a large file it is cheaper than a read-write loop, because the data does not pass through user memory.

```ghoghnoos
import gh.os_linux

unsafe:
    write_file("/tmp/cr-a.txt", "hello world")
    let a = open_read("/tmp/cr-a.txt")
    let b = open_write("/tmp/cr-b.txt")
    print(copy_range(a, b, 11))
    print(close(a), close(b))
    print(read_file("/tmp/cr-b.txt"))
```
```text
11
0 0
hello world
```

`11` is the count of copied bytes. If we got a number less than `len`, it means we reached the end of the file
and had to continue from where we stopped. Two zeros mean both descriptors were closed, and the
last line is the same text of the second file.

Cheap sleep and exact wakeup. `futex_wait(addr, expect, timeout_ns)` puts the thread to sleep
until the 32-bit number at that address changes (202 = `futex`, job 0), and `futex_wake(addr, n)`
wakes at most `n` threads sleeping on the same address (job 1). Unlike a timed sleep, waking is
immediate and the kernel does not queue the thread.

```ghoghnoos
import gh.os_linux

unsafe:
    let b = __buf(8)
    print(futex_wait(__ptr(b), 0, 2000000))
    print(futex_wake(__ptr(b), 1))
    print(futex_wait(__ptr(b), 7, 0))
```
```text
-110
0
-11
```

The first number is `-110`, meaning `ETIMEDOUT`: nobody woke it and two milliseconds passed. `0` means the wake
succeeded, though nobody was waiting; this is not an error. The third line `-11` means `EAGAIN`: the current value was not `7`,
so the call returned without sleeping. These two numbers are what make lock-free queues without spinning.

Leaving the terminal group. `proc_group(pid)` gives the process group (121 =
`getpgid`; zero means this process) and `set_proc_group(pid, pgid)` changes it (109 =
`setpgid`). With zero for both, the process makes a new group named after itself.

```ghoghnoos
import gh.os_linux

unsafe:
    print(set_proc_group(0, 0))
    print(proc_group(0) == getpid())
```
```text
0
true
```

`0` means the new group was created. `true` means the group id is now the process id — the sign of
being the group leader. Its benefit is that the terminal's Ctrl-C does not reach this process: the terminal signal goes to the
terminal group and this process is no longer a member of it. This is how a background worker survives
the terminal's shutdown signal.

Fresh memory from the kernel. `anon_map(len)` gives zeroed anonymous pages (9 =
`mmap` with `MAP_ANONYMOUS`) and `advise(addr, len, advice)` tells the kernel a hint (28 =
`madvise`); the number 4 means `MADV_DONTNEED`: throw the pages away right now.

```ghoghnoos
import gh.os_linux

unsafe:
    let a = anon_map(4096)
    print(a > 0)
    __poke(a, 12345)
    print(__peek32(a) == 12345)
    print(advise(a, 4096, 4))
    print(__peek32(a) == 0)
    print(unmap(a, 4096))
```
```text
true
true
0
true
0
```

The first `true` means the map was taken. We wrote the number 12345 into it, read it and it was the same. `0` means the advice
was accepted, and the next line is `true` because the page was thrown away and reading again gave zero — the map stays
and only its content went. The last zero takes the map down. This pattern is the base of large temporary memory:
the place comes from the kernel, not from the language's stack.

Terminal window size. `term_size(fd)` with `ioctl` and the request
`TIOCGWINSZ` gives the terminal's rows and columns (16 = `ioctl`); if the descriptor is not a terminal
an empty list comes back.

```ghoghnoos
import gh.os_linux

unsafe:
    write_file("winsz.txt", "x")
    let tf = open_read("winsz.txt")
    print(len(term_size(tf)) == 0)
    print(close(tf))
```
```text
true
0
```

`true` means the regular file is not a terminal, so `term_size` gave an empty list — not an error, just "there is no size
in play". When the program runs on a real terminal this same call gives the pair [rows, columns] and
you can draw the table to the window width.

## Reference 11 — Kernel operation queue: `io_uring`

Making a child and getting its exit code. `fork_child()` (57 = `fork`) gives the parent
the child's id and the child itself zero; `wait_child(pid)` (61 = `wait4`) returns the pair
[exit code, signal number].

```ghoghnoos
import gh.os_linux

unsafe:
    let cp = fork_child()
    if cp == 0:
        exit_now(7)
    let st = wait_child(cp)
    print(len(st) == 2)
    print(st[0])
```
```text
true
7
```

`true` means the status pair has two members and `7` is the code the child gave with `exit_now`. The child's life is
separate from the parent's: the child has its own copy of memory and the parent waits to hear its end.

File identity in the kernel. `file_ino(path)` gives the inode number and `file_nlink(path)` the link
count with `statx` (332 = `statx`).

```ghoghnoos
import gh.os_linux

unsafe:
    write_file("statx.txt", "abc")
    let i1 = file_ino("statx.txt")
    print(i1 > 0)
    print(i1 == file_ino("statx.txt"))
    print(file_nlink("statx.txt"))
    print(file_ino("nope.txt"))
```
```text
true
true
1
-1
```

The first `true` means we took a real inode and the second `true` means asking twice gives one answer. `1` is the link
count of the fresh file and `-1` the sign of a missing path — we return errors by value, not by crashing.

Handing work to another program. `exec_now(path, args)` replaces this process's image with
another program (59 = `execve`) and never returns; so it is called inside the child.

```ghoghnoos
import gh.os_linux

unsafe:
    let ec = fork_child()
    if ec == 0:
        exec_now("/bin/sh", ["-c", "exit 3"])
        exit_now(99)
    let es = wait_child(ec)
    print(es[0])
```
```text
3
```

`3` is the exit code of that command: the child handed itself to `sh` and `sh` left with code 3. If `execve`
failed, the child would reach the next line and leave with 99 — the same small guard.

Atomic swap of two names. `swap_paths(a, b)` with `renameat2` and the flag
`RENAME_EXCHANGE` swaps two files' places in one go, and `claim_path(a, b)` takes the name only when
the destination is free.

```ghoghnoos
import gh.os_linux

unsafe:
    del_file("ra.txt")
    del_file("rb.txt")
    del_file("rc.txt")
    write_file("ra.txt", "A")
    write_file("rb.txt", "B")
    print(swap_paths("ra.txt", "rb.txt"))
    print(file_text("ra.txt"))
    print(file_text("rb.txt"))
    print(claim_path("rb.txt", "rc.txt"))
    print(claim_path("ra.txt", "rc.txt") < 0)
```
```text
0
B
A
0
true
```

The first `0` means the swap was done and the contents (`B` and `A`) swapped too. The second `0` means the name `rc.txt`
was free and `claim_path` took it; the last `true` means the second time it was rejected, because `rc.txt` was already taken
— exactly what "the first writer wins" needs.

The child's end reason, separate from its code. `wait_info(pid)` with `waitid` (247) gives the pair
[`si_code`, `si_status`]; `si_code` says the child left with an exit code or with a signal.

```ghoghnoos
import gh.os_linux

unsafe:
    let wc = fork_child()
    if wc == 0:
        exit_now(5)
    let wi = wait_info(wc)
    print(len(wi) == 2)
    print(wi[0])
    print(wi[1])
```
```text
true
1
5
```

`1` means `CLD_EXITED` (with an exit code, not a signal) and `5` is that code. If the child were
killed by a signal, `si_code` would be 2 and `si_status` would give the signal number — a distinction that did not come out of
the compressed `wait4` status.

Opening a path within one directory. `open_beneath(dirfd, name, flags)` works with
`openat2` (437) and the rule `RESOLVE_BENEATH`: any `..` or symbolic link that reaches
outside the directory is rejected, so a name coming from outside cannot escape the directory boundary.

```ghoghnoos
import gh.os_linux

unsafe:
    new_dir("jail")
    write_file("jail/in.txt", "ok")
    let jd = open_dir("jail")
    let jf = open_beneath(jd, "in.txt", 0)
    print(jf >= 0)
    print(read_all(jf, 2))
    close(jf)
    print(open_beneath(jd, "../t.txt", 0) < 0)
    close(jd)
    del_file("jail/in.txt")
    del_dir("jail")
```
```text
true
ok
true
```

The first `true` means the inner file was opened and `ok` is its content; the last `true` means the outward request
was rejected with an error. This one rule keeps "a name arriving from the user" inside its own directory,
without having to inspect the string by hand.

Reserving disk space ahead and punching a hole in part of a file.
`reserve_space(fd, bytes)` with `fallocate` (285, mode 0) grows the file to that size and
reserves its blocks ahead so the next write does not fail midway with "disk full".
`punch_hole(fd, from, len)` with the same call and mode `PUNCH_HOLE|KEEP_SIZE` zeroes the content of
that range and frees its blocks, but the file size does not drop.

```ghoghnoos
import gh.os_linux

unsafe:
    write_file("hole.txt", "abcdefgh")
    let hf = open_rw("hole.txt")
    print(reserve_space(hf, 4096))
    print(file_size("hole.txt"))
    print(punch_hole(hf, 0, 4))
    print(file_size("hole.txt"))
    print(len(read_all(hf, 4)))
    close(hf)
    del_file("hole.txt")
```
```text
0
4096
0
4096
4
```

Two `0`s mean both calls succeeded; `4096` is the same before and after punching — the size
does not drop, only the blocks are freed — and `4` says the first four bytes still read,
this time as zero.

Handing a fresh environment to another program. `exec_env(path, args, env)` is the same
`execve` (59) but its third argument takes a list of `NAME=VALUE`; the parent's environment does not
reach the child, so the parent's keys and tokens and `PATH` are not in the new program unless you give them yourself.

```ghoghnoos
import gh.os_linux

unsafe:
    let ec = fork_child()
    if ec == 0:
        exec_env("/bin/sh", ["-c", "printf %s $FOO > env.txt"], ["FOO=bar"])
        exit_now(9)
    wait_child(ec)
    print(read_file("env.txt"))
    del_file("env.txt")
```
```text
bar
```

The child was handed to `sh` with `exec_env` and its environment was only `FOO=bar`; `sh` wrote that same value
into the file and the parent read it. If `exec_env` failed, the child would reach `exit_now(9)`
and the file would stay empty — the guard is the same pattern as Reference 11.

## Reference 12 — Sockets again: wait, sender and batch

Kernel operation queue. `uring_nop(entries)` starts an `io_uring` (425) queue,
maps three rings with `mmap`, writes one `SQE` with the `NOP` operation and sends it with
`io_uring_enter` (426) and waits for the result. It returns the pair `[res, user_data]`:
`res` zero means the operation finished without error and `user_data` is the number we ourselves put
in the `SQE` — meaning the round trip through the kernel happened right.

```ghoghnoos
import gh.os_linux

unsafe:
    let ur = uring_nop(8)
    print(len(ur))
    print(ur[0])
    print(ur[1])
```
```text
2
0
7
```

`2` means the pair came back, `0` means the NOP was done without error and `7` is that `user_data`.
This same foundation is enough for real reading and writing: only the opcode and the `SQE` fields
change and no system call per operation is needed.

A real read from a file on the same queue. `uring_read(path, size)` opens the file,
writes one `SQE` with the `READV` operation (1) and a pointer to an `iovec`, sends it with
one `io_uring_enter` and returns as much as really came as text.

```ghoghnoos
import gh.os_linux

unsafe:
    write_file("ring.txt", "hello")
    print(uring_read("ring.txt", 32))
    del_file("ring.txt")
```
```text
hello
```

The reading was done by the kernel, not by `read` in a loop; the difference shows when you have a thousand
operations: one `enter` carries them all, instead of a thousand round trips.

Writing too on the same queue. `uring_write(path, text)` writes one `SQE` with the
`WRITEV` operation (2) and a pointer to the text's `iovec`, opens the file for writing and returns the
count of written bytes; error ⇒ -1.

```ghoghnoos
import gh.os_linux

unsafe:
    print(uring_write("ringw.txt", "hi"))
    print(read_file("ringw.txt"))
    del_file("ringw.txt")
```
```text
2
hi
```

`2` is that `iov_len` the kernel wrote and `hi` is what we read back another way — meaning
the full round of writing and reading closed on one queue.

## Reference 13 — Descriptors, processor and process parts

How many bytes are waiting? `readable_bytes(fd)` with `ioctl` and the request
`FIONREAD` (21531) gives the count of bytes ready to read without reading anything; on
a descriptor that does not understand this request, -1. We try it on a pipe.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = new_pipe()
    let r = fd_at(p, 0)
    let w = fd_at(p, 1)
    write_all(w, "hello")
    print(readable_bytes(r))
    print(read_all(r, 5))
    print(readable_bytes(r))
    close(r)
    close(w)
```
```text
5
hello
0
```

`5` before reading, `hello` the data itself, and `0` after the pipe is emptied. This number is what
a server uses to decide to read or wait, without blocking on reading.

How polite to be. `get_nice(pid)` and `set_nice(pid, nice)` read and set
the process priority (240 = `getpriority`, 141 = `setpriority`, with
`PRIO_PROCESS`). A larger number means a smaller share of the processor; lowering it needs administrator,
so we try in the child so our own priority is untouched.

```ghoghnoos
import gh.os_linux

unsafe:
    let nc = fork_child()
    if nc == 0:
        set_nice(0, 12)
        print(get_nice(0))
        exit_now(0)
    wait_child(nc)
```
```text
12
```

`12` is what the child set and read back; the parent process stayed untouched. `set_nice`
zero means success and -1 means you have no permission — the same boundary as in the command-line `nice`.

Who sent it? `recv_from_text(fd, max_len)` is the same packet read (45 =
`recvfrom`) but also returns the sender's address: `[text, "ip:port"]`, or an empty list if
nothing arrived. A server that must answer the same sender needs this address.

```ghoghnoos
import gh.os_linux

unsafe:
    let a = new_socket_domain(2, 2)
    bind_ip(a, 0)
    let ap = local_port(a)
    let b = new_socket_domain(2, 2)
    send_to(b, "ping", 127, 0, 0, 1, ap)
    let r = recv_from_text(a, 64)
    print(len(r))
    print(r[0])
    print(r[1] != "")
    close(a)
    close(b)
```
```text
2
ping
true
```

`2` means two members came back, `ping` the packet itself and `true` means the sender's address came too. With this one
pair you can write a socket that answers everyone right there, without knowing their address
from anywhere else.

Named pipe. `make_fifo(path, mode)` creates a FIFO on disk
(133 = `mknod` with the `S_IFIFO` bit), the same thing two separate programs can read and write
from its two ends. Opening it for reading waits until a writer is found, so here
we only test its creation and type.

```ghoghnoos
import gh.os_linux

unsafe:
    let fp = "/tmp/ghoghnoos-fifo-demo.fifo"
    del_file(fp)
    print(make_fifo(fp, 420))
    print(exists(fp))
    for e in dir_entries("/tmp"):
        if e[0] == "ghoghnoos-fifo-demo.fifo":
            print(e[1])
    del_file(fp)
```
```text
0
true
fifo
```

Sending a batch. `send_many(fd, texts, a, b, c, d, port)` sends several datagram
packets in one call (307 = `sendmmsg`), without one system round trip per packet.
For each packet a 64-byte `mmsghdr` header is made.

```ghoghnoos
import gh.os_linux

unsafe:
    let s = new_socket_domain(2, 2)
    let r = new_socket_domain(2, 2)
    bind_ip(r, 0)
    let rp = local_port(r)
    var batch: [Str] = []
    batch.push("یک")
    batch.push("دو")
    print(send_many(s, batch, 127, 0, 0, 1, rp))
    print("[", recv_text(r, 64), "]", "[", recv_text(r, 64), "]")
    close(s)
    close(r)
```
```text
2
[ یک ] [ دو ]
```

`2` means both packets went with that one call and the receiver read both separately; an empty list
is not accepted either and returns a negative number, because a call of an empty batch has no meaning.

## Reference 14 — Environment, access and command

Sending the file itself. `send_fd(sock, fd)` sends an open descriptor over the
Unix socket (46 = `sendmsg` with the `SCM_RIGHTS` control message) and `recv_fd(sock)` takes it from
the other end. The receiver holds the same open file: it does not know the path and has taken no new permission,
so this is the right way to give a file to another process.

```ghoghnoos
import gh.os_linux

unsafe:
    let pair = new_socket_pair(1)
    let a = fd_at(pair, 0)
    let b = fd_at(pair, 1)
    file_write("/tmp/gh-share.txt", "اشتراک")
    let f = open_read("/tmp/gh-share.txt")
    print(send_fd(a, f))
    print("[", read_all(recv_fd(b), 16), "]")
    close(f)
    close(a)
    close(b)
```
```text
1
[ اشتراک ]
```

`1` means one byte went with the control message and `[ اشتراک ]` means the received descriptor reads the same file
at the same read position. If there is no control message or the socket is closed, `recv_fd` gives a negative
number, so the error test is also one `print`.

Closing a range. `close_range(first, last, flags)` closes all descriptors from
`first` to `last` in one call (436). With two open files, one call replaces two
`close`s and after it both descriptors give "bad descriptor".

```ghoghnoos
import gh.os_linux

unsafe:
    file_write("/tmp/gh-range.txt", "بازه")
    let a = open_read("/tmp/gh-range.txt")
    let b = open_read("/tmp/gh-range.txt")
    print(a, b)
    print(close_range(a, b, 0))
    print(close(a), close(b))
```
```text
3 4
0
-9 -9
```

`3 4` are the numbers of the two fresh descriptors, `0` means the range was closed and `-9 -9` means both
descriptors are no longer there (EBADF). A range that includes the standard descriptors is closed too;
so do not call this function on a range you are not sure about.

Sticking to one processor. `pin_cpu(cpu)` pins the process to one processor
(203 = `sched_setaffinity`) and `first_cpu()` reads the lowest-numbered bit of the current mask
(204), so you can see whether it sat or not.

```ghoghnoos
import gh.os_linux

unsafe:
    let c = first_cpu()
    print(c >= 0)
    print(pin_cpu(c), first_cpu() == c)
    print(pin_cpu(5000) < 0)
```
```text
true
0 true
true
```

`true` means the mask was read, `0 true` means pinning succeeded and the same processor was read back and
the nonexistent number (5000) gives `-22`, which the question `< 0` turns to `true`. Pinning to one
processor is for timing measurements and cache-sensitive work; it has no effect on the processors themselves.

Reading and writing a process's memory. `vm_read(pid, addr, len)` brings the text of that
address into one place (310 = `process_vm_readv`) and `vm_write(pid, addr, s)` puts the text
at that process's address (311). `getpid()` gives the process itself, so it can be tested without
starting a second process.

```ghoghnoos
import gh.os_linux

unsafe:
    let me = getpid()
    let box = __buf(32)
    __pokeb(__ptr(box), 72)
    __pokeb(__ptr(box) + 1, 105)
    print(vm_read(me, __ptr(box), 2))
    print(vm_write(me, __ptr(box) + 2, "!"))
    print(vm_read(me, __ptr(box), 3))
    print(vm_read(me, 8, 4) == "")
```
```text
Hi
1
Hi!
true
```

`Hi` is the two bytes we wrote, `1` means one byte was written, `Hi!` shows both
ways work on the same memory and `true` means an unmapped address (8) gives empty text,
not a crash. `pid` zero is not accepted and `-3` comes back; for another process you must be its
co-owner, otherwise you get `-1`. Its use is reading a child process's state and debugging,
not poking at other people's processes.

An anonymous file in memory. `mem_fd(name, flags)` creates a file that is on
no path and vanishes when its last descriptor is closed (319 = `memfd_create`);
`seal_fd(fd, mask)` seals it (1033 = `fcntl` with `F_ADD_SEALS`).

```ghoghnoos
import gh.os_linux

unsafe:
    let fd = mem_fd("box", 2)
    print(fd > 2)
    print(write_all(fd, "sealed"))
    print(seek_to(fd, 0))
    print(read_all(fd, 6))
    print(seal_fd(fd, 8))
    print(write_all(fd, "x"))
```
```text
true
6
0
sealed
0
-1
```

`true` means the descriptor was created, `6` the count of written bytes, `0` the return to the start of the file,
`sealed` the same data, `0` means it was sealed and `-1` means writing after the seal was rejected. We gave `flags` as `2`
so the seal is allowed; with zero, `seal_fd` gives `-1`. The masks are `1` forbidding further seals,
`2` forbidding shrinking, `4` forbidding growth and `8` forbidding writing. This file
is the best choice for temporary data and for sending to a child with `send_fd`, because it neither pollutes the disk
nor stays behind if the program crashes.

File size and free space. `file_len(fd)` gives the open file's size
(8 = `lseek` from the end) and `alloc_range(fd, mode, offset, len)` reserves space or punches
a hole (285 = `fallocate`) without writing data.

```ghoghnoos
import gh.os_linux

unsafe:
    let fd = mem_fd("sparse", 2)
    print(write_all(fd, "abcd"))
    print(seek_to(fd, 0))
    print(file_len(fd))
    print(alloc_range(fd, 0, 0, 12))
    print(file_len(fd))
    print(seek_to(fd, 0))
    print(read_all(fd, 4))
    print(alloc_range(fd, 3, 0, 4))
    print(file_len(fd))
```
```text
4
0
4
0
12
0
abcd
0
12
```

`4` is the count of written bytes and `0` the return to the start, `4` the file size, `0` means reserving
succeeded and `12` means the file grew without a byte being written. `abcd` says the old data stayed
untouched and `0` after `mode = 3` means it was punched and the size stayed at `12`. `mode`
zero grows, `1` keeps the size, `3` punches and `4` zeroes the range.

Extended file attributes. `set_xattr(path, name, value, flags)` attaches a name/value pair
to a file (188 = `setxattr`), `get_xattr` reads (191),
`list_xattr` gives the names (194) and `del_xattr` removes (197). The attribute travels with the file
and is not counted in the file's data and size.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = "xattr.probe"
    let fd = open_write(p)
    write_all(fd, "hi")
    close(fd)
    print(set_xattr(p, "user.k", "v1", 0))
    print(get_xattr(p, "user.k"))
    print(list_xattr(p))
    print(del_xattr(p, "user.k"))
    print(get_xattr(p, "user.k") == "")
    del_file(p)
```
```text
0
v1
["user.k"]
0
true
```

`0` means the attribute was written, `v1` the same value, the list has one name, `0` means it was removed and
`true` means it is no longer there. `flags` zero replaces, `1` writes only if it does not exist and `2` only
if it exists. The name must have a namespace: `user.` for a user program, and `trusted.` and
`security.` which only the administrator writes. On a file system that does not support the attribute you get
`-1`.

Which processor we are on. `this_cpu()` is the number of the processor the
process is running on at this moment (309 = `getcpu`). With `pin_cpu` from Reference 14
it forms a pair: after pinning, it gives the same number.

```ghoghnoos
import gh.os_linux

unsafe:
    let c = first_cpu()
    print(this_cpu() >= 0)
    print(pin_cpu(c))
    print(this_cpu() == c)
```
```text
true
0
true
```

`true` means the number was read, `0` means pinning succeeded and `true` means it is the same processor
we asked for. Without pinning, the number can change between two calls because threads run on
different processors; for timing or cache-sensitive work, pin first then read.

The process environment. Programs, without taking an argument, inherit settings from the environment
(paths, application keys, run mode). This list is in `/proc/self/environ`:
`name=value` pieces in a row, each ending with a zero byte.
`env_list()` gives [name, value] pairs and `env_of(name)` one variable's value.
A missing variable is normal, so it gives no error and returns empty text.

```ghoghnoos
import gh.os_linux

unsafe:
    print("[", env_of("__GH_NO_SUCH_VAR_9X"), "]")
    var bad = 0
    for pair in env_list():
        if len(pair) != 2 or pair[0] == "":
            bad += 1
    print(bad)
```
```text
[  ]
0
```

The first line is `[  ]`: no variable with that name exists and empty text came in place of the value. The second line is `0`:
no piece was malformed, meaning every pair had exactly two pieces and a non-empty name. Take
the value of `PATH` with `env_of("PATH")` and if it is empty set your own default; a program
that relies on environment paths does not work on another machine without this check.

Testing access without opening. Sometimes we only want to know whether it can be read or
written, without opening the file — because opening itself can have an effect (a fresh file created,
locked, or giving a permission error that must be told apart from a missing file). `can_access(path, mode)`
tests this (439 = `faccessat2`) and its bits are the usual ones: `0` existence, `4`
read, `2` write, `1` execute and their combination with `|`. Three shortcuts `can_read`, `can_write` and
`can_exec` give the same for the common modes.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = "access.probe"
    let fd = open_write(p)
    write_all(fd, "x")
    close(fd)
    print(can_read(p), can_write(p), can_exec(p))
    print(can_access(p + ".missing", 0), can_access("/", 1))
```
```text
true true false
false true
```

The first line is `true true false`: the file we just created is readable and writable but not executable,
because the default creation mode is `0644` and has no execute bit. The second line is `false true`: the path
`access.probe.missing` does not exist (so it does not even give "existence") and the root `/` is executable for everyone,
because without it you cannot reach the paths below it.

Running a command and getting its result. `run_shell(command)` runs the command with
`/bin/sh -c`, so pipes and redirection and `&&` work as in a terminal,
and returns the pair `[exit code, output]`. Under it are four jobs: a pipe (`pipe2`), `fork`,
`execve` and `wait4`; stderr goes to the same pipe so the order of errors and output is not lost.

```ghoghnoos
import gh.os_linux

unsafe:
    let r = run_shell("echo hi")
    print(r[0], trim(r[1]))
    let e = run_shell("exit 3")
    print(e[0], len(e[1]))
```
```text
0 hi
3 0
```

The first line is `0 hi`: exit code zero and the text `hi` without newline. The second line is `3 0`: exit code three and
empty output — `exit 3` prints nothing. Telling these two apart is the main job: empty output is not proof
of success and a zero code says nothing without reading the output.

The `gh.process` module. `run_shell` was at the system level; the `gh.process` module gives the same
with everyday names and puts two things on top: running in another directory (`run_in`) and putting a command
in the background (`spawn`), whose exit code is then taken with `wait`. The directory name is
quoted with `shell_quote`, so spaces and `$` and `;` in it do not break the command.

```ghoghnoos
import gh.process

unsafe:
    let a = run("echo ok")
    print(a[0], trim(a[1]))
    let b = run_in("/", "pwd")
    print(b[0], trim(b[1]))
    let p = spawn("false")
    print(p > 0, wait(p))
```
```text
0 ok
0 /
true [1, 0]
```

The first line is `0 ok`. The second line is `0 /`: `pwd` in the `/` directory prints `/` itself. The third line
is `true [1, 0]`: `spawn` gave a positive child number and `wait` returned the pair [exit code 1, signal 0]
— `false` always gives code 1, so the number does not depend on the machine. The background child's
output goes to `/dev/null`, otherwise it would fill somebody else's pipe.

The `gh.fs` module. It gives reading and writing a whole file, appending, size, memory
mapping, locking and watching directory changes in one place, and turns errors into safe values:
empty text, `false` and `-1`. Its lock is **non-blocking** (`LOCK_NB`): a busy file gives `-1` rather than
putting the program to sleep — a blocking lock is the most common reason for "the program is stuck".

```ghoghnoos
import gh.fs

unsafe:
    print(write("fs.probe", "abc"), append("fs.probe", "de"))
    print(size("fs.probe"), map_text("fs.probe"))
    let lf = lock_exclusive("fs.probe")
    print(lf >= 0, lock_exclusive("fs.probe"))
    print(unlock(lf), remove("fs.probe"))
```
```text
true true
5 abcde
true -1
0 true
```

The first line is `true true`: both writing and appending succeeded. The second line is `5 abcde`: the size became five bytes
and the memory map gave the same content. The third line is `true -1`: the first lock was taken but the second —
from the same process and on a second descriptor — gave `-1` at once, because the lock is on the "file descriptor"
not on the process. The fourth line is `0 true`: unlocking gave zero and the file was deleted.

---

## Reference 15 — Pattern in linear time: `gh.regex`

A pattern is for example `^[a-z]+\d+$`: "lowercase letter from the start, then digits to the end".
Where is the problem? The common implementation steers the pattern like a hand puppet: wherever it gets no match
it goes back and takes the other way. The pattern `(a+)+b` on text full of "a" makes this exponential —
the program hangs for minutes. `gh.regex` translates the pattern once to a state machine and execution
is one pass over the text: there is no backtracking, so even a malicious pattern stays fast.

The `gh.regex` module. The function `regex_matches` asks whether the pattern sits somewhere in the text,
`regex_span` gives the place of the leftmost match (start and end, end exclusive),
`regex_spans` all places in a row and `regex_count` their count:

```ghoghnoos
import gh.regex

print(regex_matches("^[a-z]+\\d+$", "ghoghnoos7"))
print(regex_matches("^[a-z]+\\d+$", "7ghoghnoos"))
print(regex_span("\\d+", "ab42cd7"))
print(regex_spans("[a-z]+", "ab12cd"))
print(regex_count("o", "ghoghnoos"))
```
```text
true
false
(2, 4)
[0, 2, 4, 6]
3
```

The first line is `true`: lowercase letter, then digit, from start to end. The second line is `false`: a digit came at the start
and the pattern did not match. The third line is `(2, 4)`: the digits from position 2 to 4 of the text. The fourth line gives three letter pieces
with the start and end of each. The fifth line counts three "and"s.

Pattern structure: `abc` those letters in a row, `.` any character, `[abc]` one of them,
`[^abc]` one that is not among them, `[a-z]` a range, `\d \w \s` digit, word character and space
(with an uppercase letter, the inverse: `\D \W \S`), `*` zero or more, `+` one or more,
`?` maybe, `a|b` one of two ways, parentheses group, `^` and `$` mean the start and end of the text.
The malicious example is tested too — the pattern `(a+)+b` on 400 characters in a fraction of a second:

```ghoghnoos
import gh.regex

var evil = ""
var ei = 0
while ei < 400:
    evil = evil + "a"
    ei = ei + 1
print(regex_matches("(a+)+b", evil + "b"))
```
```text
true
```






---

## Reference 16 — Kernel pipes: `tee` and `syncfs`

A message that must reach two readers gets out of the pipe with `read` and the second reader sees
nothing. The cheap way is `tee`: the pipe's content is copied into the second pipe and stays untouched
in the first. `syncfs` too, unlike `fsync`, does not write only one file; it puts all the dirty pages
of that same file system on disk, for places where you have written several files in a row.

`tee_fd` and `sync_fs` are from `gh.os_linux`. The second number of each line is the result of the system
call: zero means success and -9 means invalid descriptor (`EBADF`):

```ghoghnoos
import gh.os_linux

unsafe:
    let a = new_pipe()
    let b = new_pipe()
    write_all(fd_at(a, 1), "hello")
    print(tee_fd(fd_at(a, 0), fd_at(b, 1), 5, 0), read_all(fd_at(b, 0), 5), read_all(fd_at(a, 0), 5))
    let f = open_write("/tmp/ghoghnoos-syncfs.txt")
    write_all(f, "abc")
    print(sync_fs(f), sync_fs(0 - 1))
```
```text
5 hello hello
0 -9
```

The first line is `5 hello hello`: five bytes were copied and both pipes gave the same `hello` — the first
pipe stayed untouched too. The second line is `0 -9`: zero on an open file, and on an invalid descriptor
-9, which is that `EBADF`.

---

## Reference 17 — Nanosecond waiting: `poll_ready_ns` and `timer_left`

`poll_ready_ns` is the same wait as `poll_ready`, but its timeout is nanoseconds and can be empty
too: a negative number means wait forever and zero means ask just once. `timer_left` also asks
the kernel itself how much of the timer is left and what its period is; the output is four numbers
`[seconds left, nanoseconds left, period seconds, period nanoseconds]`.

The first line is zero because there is nothing in the empty pipe and the timeout is 20 ms;
after writing one byte, the same question gives one ready descriptor at once. The third line is the timer's period:
one second and zero nanoseconds, and whatever the remaining is, it is between zero and one second:

```ghoghnoos
import gh.os_linux

unsafe:
    let p = new_pipe()
    print(len(poll_ready_ns([fd_at(p, 0)], false, 20000000)))
    write_all(fd_at(p, 1), "x")
    print(len(poll_ready_ns([fd_at(p, 0)], false, 0)))
    let t = timer_new(1, 0)
    print(timer_set(t, 1000000000, 1000000000))
    let q = timer_left(t)
    print(q[0] <= 1, q[2], q[3])
    close(t)
    close(fd_at(p, 0))
    close(fd_at(p, 1))
```
```text
0
1
0
true 1 0
```

---

## Reference 18 — Durability on disk: `fsync_fd`, `fdatasync_fd` and `sync_range`

Writing to a file means writing to the kernel's cache; until the disk confirms, a power cut takes it
away. There are three levels of confirmation: `fsync_fd` writes all data and metadata of a file,
`fdatasync_fd` only the data (cheaper), and `sync_range` only one range of the file.

All three give zero on an open descriptor and -9 on an invalid descriptor, meaning
`EBADF`:

```ghoghnoos
import gh.os_linux

unsafe:
    let fd = open_write("/tmp/ghoghnoos-sync.txt")
    write_all(fd, "abc")
    print(fsync_fd(fd), fdatasync_fd(fd), sync_range(fd, 0, 3, 0))
    print(fsync_fd(0 - 1), fdatasync_fd(0 - 1), sync_range(0 - 1, 0, 0, 0))
    close(fd)
```
```text
0 0 0
-9 -9 -9
```

---

## Reference 19 — Copy and allocation: `copy_range_at` and `reserve_range`

`copy_range` reads and writes the file from the current position; `copy_range_at` does the same with
a chosen position and does not move the file position, so data never passes through the program's memory.
`reserve_range` also reserves space on disk ahead of time (`fallocate`) so later writes have no place
for "disk full".

The copy gives five bytes `5` and the second file's content is the same "hello";
`reserve_range` with `mode` zero grows the file size to 100 and on an invalid descriptor -9
is given:

```ghoghnoos
import gh.os_linux

unsafe:
    let fd = open_write("/tmp/ghoghnoos-a.txt")
    write_all(fd, "hello")
    close(fd)
    let rf = open_read("/tmp/ghoghnoos-a.txt")
    let wf = open_write("/tmp/ghoghnoos-b.txt")
    print(copy_range_at(rf, 0, wf, 0, 5))
    close(rf)
    close(wf)
    print(file_text("/tmp/ghoghnoos-b.txt"))
    let fd2 = open_write("/tmp/ghoghnoos-c.txt")
    print(reserve_range(fd2, 0, 0, 100), file_size("/tmp/ghoghnoos-c.txt"))
    print(reserve_range(0 - 1, 0, 0, 10))
    close(fd2)
```
```text
5
hello
0 100
-9
```

---

## Reference 20 — Controlling memory pages: `advise_map`, `page_lock` and `page_unlock`

A memory map is not just an address; you can tell the kernel how to treat it. `advise_map`
gives a hint (2 = sequential, meaning read ahead; 1 = random; 4 = not needed soon),
`page_lock` keeps pages in physical memory so they do not go to swap — for keys and
sensitive buffers — and `page_unlock` takes the same lock off.

All three give zero on the map of a ten-byte file; `advise_map` on an invalid address
is negative and `unmap` returns the map with zero:

```ghoghnoos
import gh.os_linux

unsafe:
    let f = open_write("/tmp/ghoghnoos-adv.txt")
    write_all(f, "0123456789")
    close(f)
    let rf = open_read("/tmp/ghoghnoos-adv.txt")
    let m = mmap_file(rf, 10)
    print(m > 0, advise_map(m, 10, 2), page_lock(m, 10), page_unlock(m, 10))
    print(advise_map(0, 10, 2) < 0)
    print(unmap(m, 10))
    close(rf)
```
```text
true 0 0 0
true
0
```

---

## Reference 21 — Allowed processors: `allowed_cpus` and `pin_cpu`

`cpu_count` only counted; `allowed_cpus` gives the numbers themselves, so you can pin to
the fast or low-numbered processors. `pin_cpu` pins the process to one processor and
is needed for jitter-free measurement.

The list is not empty and its numbers are non-negative, pinning to the first processor gives zero,
and after it the list has only that one processor:

```ghoghnoos
import gh.os_linux

unsafe:
    let cpus = allowed_cpus()
    print(len(cpus) > 0, cpus[0] >= 0)
    print(pin_cpu(cpus[0]))
    let after = allowed_cpus()
    print(len(after), after[0] == cpus[0])
```
```text
true true
0
1 true
```

---

## Reference 22 — Map growth and anonymous buffer: `map_grow` and `mmap_anon`

`mmap_file` takes its size once; `map_grow` grows it later and with the
"move allowed" flag the kernel gives a fresh address and carries the old content with it. `mmap_anon`
also gives a map not attached to any file and the kernel has zeroed all its bytes —
a buffer for temporary work without a file being created.

The map of "0123456789" after growth has kept its first byte (`48` is the character code
of "0"), the anonymous map is zero and both give zero with `unmap`:

```ghoghnoos
import gh.os_linux

unsafe:
    let f = open_write("/tmp/ghoghnoos-grow.txt")
    write_all(f, "0123456789")
    close(f)
    let r = open_read("/tmp/ghoghnoos-grow.txt")
    let m = mmap_file(r, 10)
    let big = map_grow(m, 10, 4096)
    print(big > 0, __peekb(big) == 48)
    let anon = mmap_anon(4096)
    print(anon > 0, __peekb(anon))
    print(unmap(anon, 4096), unmap(big, 4096))
    close(r)
```
```text
true true
true 0
0 0
```

---

## Reference 23 — Locking all memory: `lock_all` and `unlock_all`

`page_lock` was page by page; `lock_all` locks all of the process's mappings at once
(flag 1 = what is there now, 2 = every new mapping) and `unlock_all` frees them all.
If `resource_limit(8)` (RLIMIT_MEMLOCK) does not allow, the kernel rejects with ENOMEM (negative)
— and this is the reliable way to test without depending on the environment.

Lock all with flag 4 (an invalid flag) gives EINVAL and unlock all
returns zero:

```ghoghnoos
import gh.os_linux

unsafe:
    print(lock_all(4) < 0)
    print(unlock_all())
```
```text
true
0
```

---

## Reference 24 — Process name in the kernel: `set_task_name` and `task_name`

Every process has a short name in the kernel (up to 15 characters) that `htop` and shell prompts show;
it has nothing to do with the file name. `set_task_name` sets it and `task_name`
returns the same — the round trip must be identical.


```ghoghnoos
import gh.os_linux

unsafe:
    print(set_task_name("qq-probe"))
    print(task_name())
```
```text
0
qq-probe
```

---

## Reference 25 — Scattered reading and writing: `write_parts_at` and `read_part_at`

`write_all` wrote from the file cursor and each piece wanted one call. `write_parts_at`
writes several pieces in **one** call at a chosen file position (328 = pwritev2) and
`read_part_at` reads from any address (327 = preadv2) — the file cursor does not move,
so several jobs at once on one file do not mix each other up.

A six-byte file, two pieces "ab" and "cd" are written at position 2
(four bytes), then the whole file is read and the same two bytes from position 2:

```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/vec-sample.txt"
    let c = open_write(p)
    write_all(c, "XXXXXX")
    close(c)
    let fd = open_rw(p)
    print(write_parts_at(fd, ["ab", "cd"], 2))
    print(read_part_at(fd, 8, 0))
    print(read_part_at(fd, 2, 2))
    close(fd)
```
```text
4
XXabcd
ab
```

---

## Reference 26 — Scheduling priority: `get_priority` and `set_priority`

The kernel gives every process a "nice": smaller means getting a turn sooner (range -20
to 19). `get_priority` gives the current value and `set_priority` changes it. Raising
the priority (lowering nice) is rejected without root, but setting the **same** current value
is always allowed and this is the safe way to test.


```ghoghnoos
import gh.os_linux

unsafe:
    let nice = get_priority()
    print(nice <= 19, set_priority(nice))
    print(get_priority() == nice)
```
```text
true 0
true
```

---

## Reference 27 — User and group ids: `user_ids` and `group_ids`

A process has three user ids — real, effective (the one permissions are judged with)
and saved — and three group ids. `user_ids` and `group_ids` give all three at once;
for an ordinary process these three are the same, and an empty list means the call was rejected.


```ghoghnoos
import gh.os_linux

unsafe:
    let u = user_ids()
    print(len(u), u[0] == u[1], u[1] == u[2])
    let g = group_ids()
    print(len(g), g[0] == g[1])
```
```text
3 true true
3 true
```

---

## Reference 28 — Which page is in memory: `map_resident`

A memory map may not have come from disk yet. `map_resident(addr, len)` with
mincore (27) says for each 4096-byte page of the range whether it is in physical memory (1) or
not (0). A fresh anonymous map is all zero and touching one page makes it 1 —
and this is the reliable way to test. An invalid address gives an empty list.


```ghoghnoos
import gh.os_linux

unsafe:
    let mm = mmap_anon(8192)
    let r = map_resident(mm, 8192)
    print(len(r), r[0], r[1])
    __poke(mm, 42)
    print(map_resident(mm, 8192)[0])
    print(map_resident(12345, 4096) == [])
    unmap(mm, 8192)
```
```text
2 0 0
1
true
```

---

## Reference 29 — Process interval timer: `interval_set` and `interval_left`

The `timerfd` timer depended on a descriptor; the interval timer is the process itself and reports
with a signal. `interval_set(which, sec, usec)` sets it — `which` 0
real time, 1 processor time, 2 user and system time — and `interval_left(which)`
gives the remaining time to the next deadline as [seconds, microseconds].

The unset processor-time timer is zero, then 3600 seconds are set
and the same is read back:

```ghoghnoos
import gh.os_linux

unsafe:
    let z = interval_left(1)
    print(len(z), z[0], z[1])
    print(interval_set(1, 3600, 0))
    let v = interval_left(1)
    print(v[0] == 3600)
```
```text
2 0 0
0
true
```

---

## Reference 30 — Waiting with a signal mask: `poll_ready_mask`

`poll_ready` waits until ready or timeout, but if a signal arrives at that very moment,
the wait breaks. `poll_ready_mask` with ppoll (271) does the same job
and changes the signal mask only during the wait (signal bit n = `1 << (n-1)`)
and then puts it back to the before state. A zero mask is like `poll_ready_ns`.


```ghoghnoos
import gh.os_linux

unsafe:
    let ev = event_new(0, 0)
    event_add(ev, 1)
    print(poll_ready_mask([ev], false, 0, 0) == [ev])
    let ev2 = event_new(0, 0)
    print(poll_ready_mask([ev2], false, 0, 1 << 9) == [])
```
```text
true
true
```

## Reference 31 — Process group and session: `process_group`, `session_of` and `group_list`

Every process is in a *process group* and every group in a *session*. The Ctrl-C signal reaches the whole
group, and the terminal is shared among sessions. `process_group()` gives my own group
number (getpgrp, 111), `session_of(pid)` a process's session (getsid,
124; zero means myself), and `group_list()` the supplementary groups (getgroups, 115).


```ghoghnoos
import gh.os_linux

unsafe:
    let pg = process_group()
    let sid = session_of(0)
    print(pg > 0, sid > 0, sid == session_of(pg))
    let g1 = group_list()
    print(g1 == group_list())
```
```text
true true true
true
```

## Reference 32 — Page access: `protect`

Sometimes a buffer must be sealed after filling: so that the kernel does not let anyone (not even the
program itself, through a wrong pointer) write it again. `protect(addr, len, prot)`
changes the access of a map's pages (mprotect, 10). `prot` is a bit set: 1 read,
2 write, 4 execute; zero means no access. The map stays in place and so does its content.


```ghoghnoos
import gh.os_linux

unsafe:
    let m = mmap_anon(4096)
    print(m > 0)
    print(protect(m, 4096, 3), protect(m, 4096, 0), protect(m, 4096, 3))
    print(protect(0, 4096, 3) < 0)
    print(unmap(m, 4096))
```
```text
true
0 0 0
true
0
```

## Reference 33 — Clocks: `clock_ns` and `clock_res_ns`

`mono_ns` reads only one clock. `clock_ns(clock)` reads any clock
(clock_gettime, 228): zero wall (CLOCK_REALTIME), one monotonic, two this process's
processor time, three this thread, four raw monotonic that a clock setting does not affect.
`clock_res_ns(clock)` gives that clock's resolution (clock_getres, 229): no
measurement more exact than that has meaning.


```ghoghnoos
import gh.os_linux

unsafe:
    print(clock_ns(0) > 1600000000000000000)
    print(clock_ns(2) >= 0, clock_res_ns(1) > 0)
    print(clock_res_ns(99) < 0, clock_ns(99) < 0)
```
```text
true
true true
true true
```

## Reference 34 — Duplicating a descriptor with flags: `dup3_fd`

`dup2_fd` puts the descriptor on any number, but takes no flag. If
you want to say right there "close this copy at `exec`", `dup3_fd(fd, into,
flags)` is one call (dup3, 292): first it closes `into`, then puts `fd` on it
and applies the flag. `O_CLOEXEC` is the octal value `0o2000000`,
which is 524288. `into` equal to `fd` itself is rejected.


```ghoghnoos
import gh.os_linux

unsafe:
    let fd = open_read("/etc/hostname")
    print(fd > 0)
    print(dup3_fd(fd, 100, 0) == 100, dup3_fd(fd, 100, 524288) == 100)
    print(dup3_fd(fd, fd, 0) < 0)
    print(close(100), close(fd))
```
```text
true
true true
true
0 0
```

## Reference 35 — Resource limits: `limit_get` and `limit_set`

Every process has limits: how many file descriptors, how much stack, how many processes. Each limit is two numbers:
"soft" which the process itself can lower, and "hard" which only rises with high
privilege. `limit_get(resource)` gives the `[soft, hard]` pair (getrlimit, 97) and
`limit_set(resource, soft, hard)` changes it (setrlimit, 160). Resource 7 is the limit
of file descriptors. The value -1 means unlimited.


```ghoghnoos
import gh.os_linux

unsafe:
    let nl = limit_get(7)
    print(len(nl), nl[0] > 0, nl[1] >= nl[0])
    print(limit_set(7, nl[0], nl[1]))
    print(limit_set(7, 1000000000, 1) < 0)
    print(len(limit_get(99)))
```
```text
2 true true
0
true
0
```

## Reference 36 — Scheduling policy: `scheduler_of` and `set_scheduler`

Every process says how the kernel should give its turn: 0 normal (SCHED_NORMAL), 1 real-time priority
(FIFO), 2 round-robin (RR), 3 batch (SCHED_BATCH), 5 idle (SCHED_IDLE) and 6 deadline
(SCHED_DEADLINE); the number 4 is unused. `scheduler_of(pid)` reads the same
(sched_getscheduler, 145; zero means myself) and `set_scheduler(pid, policy, prio)`
changes it (sched_setscheduler, 144); for the normal policy priority must be zero and
raising it without privilege gives EPERM.

We tested on this kernel: an unprivileged user gets 3 and 5 (both zero), but 1 without root privilege
gives `EPERM` and 6 and any number outside the list `EINVAL`. One trap: going back from idle (5) to
normal is not possible without `CAP_SYS_NICE` (`EPERM`); so in the example we first take 3 and go back
and do not touch 5.


```ghoghnoos
import gh.os_linux

unsafe:
    print(scheduler_of(0) == 0, scheduler_of(getpid()) == 0)
    print(set_scheduler(0, 0, 0))
    print(set_scheduler(0, 3, 0), scheduler_of(0))
    print(set_scheduler(0, 0, 0), scheduler_of(0))
    print(scheduler_of(999999) < 0, set_scheduler(0, 9, 0) < 0)
```
```text
true true
0
0 3
0 0
true true
```

## Reference 37 — Memory barrier: `memory_barrier`

When two threads on separate cores exchange data, one's write is not always immediately
visible to the other. `memory_barrier(0, 0)` asks what commands the kernel supports
(membarrier, 324) and gives a bit mask; bit 1 means "global".
`memory_barrier(1, 0)` executes it: all threads of the process see the writes before
this point, without anyone taking a signal.


```ghoghnoos
import gh.os_linux

unsafe:
    let sup = memory_barrier(0, 0)
    print(sup > 0, (sup & 1) == 1)
    print(memory_barrier(1, 0))
    print(memory_barrier(99, 0) < 0)
```
```text
true true
0
true
```

## Reference 38 — Priority range: `prio_max`, `prio_min` and `rr_interval`

Before setting a policy with `set_scheduler`, you must know what priority range it
accepts: the normal policy only 0, and FIFO and round-robin 1 to 99. `prio_max(policy)` and
`prio_min(policy)` ask this (146/147) and `rr_interval(pid)` gives the time slice of
each turn in the round-robin policy in nanoseconds (148).


```ghoghnoos
import gh.os_linux

unsafe:
    print(prio_max(1), prio_min(1))
    print(prio_max(0), prio_min(0))
    print(prio_max(9) < 0)
    print(rr_interval(0) >= 0)
```
```text
99 1
0 0
true
true
```

---

## Reference 39 — Process capabilities: `capabilities`

In Linux being root means having a set of "capabilities". `capabilities(pid)` (125 =
capget) gives the process's effective and permitted capabilities as two 64-bit numbers; bit n means
capability number n. The effective set is always a subset of the permitted and a nonexistent process gives an empty
list, so to ask "am I allowed?" it is enough to look for that bit in the effective one.


```ghoghnoos
import gh.os_linux

unsafe:
    let caps = capabilities(0)
    print(len(caps) == 2)
    print((caps[1] & caps[0]) == caps[0])
    print(len(capabilities(999999)))
```
```text
true
true
0
```

---

## Reference 40 — Shared memory: `shm_new`, `shm_attach`, `shm_detach` and `shm_control`

Two processes can see one page of memory at once: `shm_new(key, size, flags)`
(29 = shmget) creates the segment, `shm_attach(id, 0, 0)` (30 = shmat) gives a pointer
read and written with `__poke` and `__peek`, `shm_detach` (67) detaches
and `shm_control(id, 0)` (31 = shmctl with `IPC_RMID`) marks the segment to be
deleted. Key zero means a private anonymous segment, and the flag `IPC_CREAT|0600` is the number 896.
The fresh segment's pages are zero, so reading before writing gives zero.


```ghoghnoos
import gh.os_linux

unsafe:
    let id = shm_new(0, 4096, 896)
    print(id > 0)
    let addr = shm_attach(id, 0, 0)
    __poke32(addr, 305419896)
    print(__peek32(addr))
    print(shm_detach(addr))
    print(shm_control(id, 0))
    let id2 = shm_new(0, 4096, 896)
    let a2 = shm_attach(id2, 0, 0)
    print(__peek32(a2))
    print(shm_control(id2, 0))
```
```text
true
305419896
0
0
0
0
```

---

## Reference 41 — Signal stack: `alt_stack_set` and `alt_stack_get`

When a signal arrives and the normal stack is full — for example because of endless recursion —
the signal handler also runs on the same stack and the program crashes. The solution is a separate stack:
`alt_stack_set(sp, size, flags)` (131 = sigaltstack) sets the alternate stack and
`alt_stack_get()` reads the same setting as `[address, flag, size]`. Flag
zero means on and flag 2 (`SS_DISABLE`) means off; when off the size is zero
too, so only the flag is the sign of being on. The alternate stack is separate from the signal
being sent with `SA_ONSTACK`.


```ghoghnoos
import gh.os_linux

unsafe:
    let mem = __buf(8192)
    print(alt_stack_set(__ptr(mem), 8192, 0))
    let s = alt_stack_get()
    print(len(s))
    print(s[2])
    print(alt_stack_set(0, 0, 2))
    print(alt_stack_get()[1])
```
```text
0
3
8192
0
2
```

---

## Reference 42 — Thread id: `thread_id` and `set_tid_address`

Until now every program had one thread, so the process id and thread id were the same. `thread_id()`
(186 = gettid) gives the id the kernel schedules with and which separates after creating
a new thread. `set_tid_address(addr)` (218) registers an address the kernel
zeroes when the thread ends — the same thing `join` learns the thread's end with —
and returns the thread id.


```ghoghnoos
import gh.os_linux

unsafe:
    print(thread_id() > 0)
    print(thread_id() == getpid())
    print(set_tid_address(0) == thread_id())
```
```text
true
true
true
```

---

## Reference 43 — Semaphore: `sem_new`, `sem_control` and `sem_change`

A semaphore is an atomic counter with which two processes do not take their turn at the same time. `sem_new`
(64 = semget) creates a set with a given count, `sem_control(id, num, 16, 5)` (66 =
semctl with `SETVAL`) sets the value and command 12 (`GETVAL`) reads it, and `sem_change`
(65 = semop) takes or frees the value. Taking more than is available with flag 2048
(`IPC_NOWAIT`) returns at once with `EAGAIN` and does not touch the counter; without that
flag the process waits. Command 0 (`IPC_RMID`) deletes the set.


```ghoghnoos
import gh.os_linux

unsafe:
    let sem = sem_new(0, 1, 896)
    print(sem >= 0)
    print(sem_control(sem, 0, 16, 5))
    print(sem_control(sem, 0, 12, 0))
    print(sem_change(sem, 0, -2, 0))
    print(sem_control(sem, 0, 12, 0))
    print(sem_change(sem, 0, -9, 2048) < 0)
    print(sem_control(sem, 0, 12, 0))
    print(sem_control(sem, 0, 0, 0))
```
```text
true
0
5
0
3
true
3
0
```

---

## Reference 44 — Message queue: `msg_queue`, `msg_send`, `msg_recv` and `msg_control`

A semaphore makes turns at the same time but does not move data. A message queue does both
jobs: `msg_queue(key, flags)` (68 = msgget) creates the queue, `msg_send(id, kind, text,
size, flags)` (69 = msgsnd) sends a message with a positive 64-bit type and
`msg_recv(id, kind, size, flags)` (70 = msgrcv) takes it. `kind` zero means
the first message of the queue and a positive number means the first message of that type, so several senders can
share a queue without stealing each other's messages. An empty queue gives empty text and
`msg_control(id, 0)` (71 = msgctl with `IPC_RMID`) deletes the queue.


```ghoghnoos
import gh.os_linux

unsafe:
    let q = msg_queue(0, 896)
    print(q >= 0)
    print(msg_send(q, 1, "abcd", 4, 0))
    print(msg_recv(q, 0, 16, 0))
    print(msg_recv(q, 0, 16, 2048) == "")
    print(msg_control(q, 0))
```
```text
true
0
abcd
true
0
```

---

## Reference 45 — Changing ids: `set_uid`, `set_gid`, `set_all_uids` and `set_all_gids`

Ids can be read, so they must be settable. `set_uid(uid)` (105) and `set_gid(gid)`
(106) set the real, effective and saved id at once and `set_all_uids`/`set_all_gids`
(117/119 = setresuid/setresgid) do the same explicitly with all three ids. Without
the `CAP_SETUID` capability only setting the same current id is accepted and any other id
gets `EPERM` — meaning the program can lower its own access but not raise it. This
lowering is one-way: after going to the low-capability id, going back is not possible.


```ghoghnoos
import gh.os_linux

unsafe:
    let u = getuid()
    let g = getgid()
    print(set_uid(u), set_gid(g))
    print(set_all_uids(u), set_all_gids(g))
    print(set_uid(-1) < 0, set_gid(-1) < 0)
    print(getuid() == u, getgid() == g)
```
```text
0 0
0 0
true true
true true
```

The flag -100 (that is `(uid_t)-1`) is an invalid id and the kernel rejects it for **every** user, so
the output is the same for root and non-root; here it was tested with id 1000. If instead of `-1` you put the number
`u + 1`, the result depends on being root (success for root and `EPERM` for the rest) and
that is why it is not in the example.

---

## Reference 46 — Wall clock and ticks: `wall_ms` and `cpu_ticks`

`clock_ns` gives the clock with nanosecond precision, but reading the wall clock with the old interface
is still needed: `wall_ms()` (96 = gettimeofday) reads seconds and microseconds from the 16-byte
structure and gives milliseconds. This clock can be moved back and forth, so for
measuring intervals you must use the monotonic clock (1), not this. `cpu_ticks()`
(100 = times) is the global counter of processor ticks since the system started, not this
process's share; `self_usage` gives the process's share.


```ghoghnoos
import gh.os_linux

unsafe:
    let w = wall_ms()
    print(w > 1600000000000)
    let w2 = wall_ms()
    print(w2 >= w)
    print(abs(w - clock_ns(0) / 1000000) < 5000)
    print(cpu_ticks() > 0)
```
```text
true
true
true
true
```

---

## Reference 47 — Restraining the process: `dumpable`, `parent_death_signal` and `persona`

Three small settings that make a program's behavior safer on the system. `dumpable()`
(157 = prctl with job 3) says whether the kernel can dump the program's memory to a file
when it crashes; a program that has keys in memory stops that with `dumpable_set(0)`.
`parent_death_signal_set(15)` says that if the parent dies this signal should reach the child
so the child is not left orphaned, and `parent_death_signal()` reads the same (the kernel puts the value
in the buffer, not in the return value). `persona()` (127 = personality) is asked with
0xffffffff and `persona_set` sets it.


```ghoghnoos
import gh.os_linux

unsafe:
    print(dumpable())
    print(dumpable_set(0))
    print(dumpable())
    print(dumpable_set(1))
    print(parent_death_signal_set(15))
    print(parent_death_signal())
    print(persona() >= 0)
    print(persona_set(persona()))
```
```text
1
0
0
0
0
15
true
0
```

---

## Reference 48 — Setting the clock: `set_time` and `clock_set_ns`

Both functions move the clock forward or back and both are the system administrator's work:
`set_time(sec, usec)` (164 = settimeofday with a 16-byte structure) sets the wall clock
and `clock_set_ns(clock, sec, nsec)` (227 = clock_settime) the clock with the given number;
0 is the wall clock. An ordinary program is not allowed and gets -1
without the clock moving. An important point: because the wall clock can be changed, for
measuring intervals the same `clock_ns(1)` (monotonic clock) is right, not `wall_ms`.


```ghoghnoos
import gh.os_linux

unsafe:
    let before = wall_ms()
    print(set_time(0, 0))
    print(clock_set_ns(0, 0, 0))
    print(wall_ms() >= before)
```
```text
-1
-1
true
```

---

## Reference 49 — Syncing with disk: `sync_fd` and `sync_files`

Writing to a file first goes to page memory and then sits on disk; if power goes between
these two, the data is lost. `sync_fd(fd)` (306 = syncfs) syncs only the file system of
that descriptor and `sync_files()` (162 = sync) all file systems.
Neither takes a meaningful argument: zero means synced and -1 means error (for example
an invalid descriptor).


```ghoghnoos
import gh.os_linux

unsafe:
    let fd = open_write("/tmp/gh_sync_demo.txt")
    write_all(fd, "salam")
    print(sync_fd(fd))
    close_range(fd, fd, 0)
    print(sync_files())
    print(sync_fd(0 - 1) < 0)
```
```text
0
0
true
```

---

## Reference 50 — Signal behavior: `signal_handle`

`signal_handle(sig, handler, flags)` (13 = rt_sigaction) sets a signal's behavior:
handler 0 means the default behavior (`SIG_DFL`) and 1 means ignore (`SIG_IGN`). The address of a real
function cannot be given, because the language has no way to hand its own code address to the kernel.
`SIGKILL` (9) and `SIGSTOP` (19) cannot be changed and get -22. Ignoring stays
until the end of the program, so if it was temporary bring it back with handler 0.


```ghoghnoos
import gh.os_linux

unsafe:
    print(signal_handle(13, 1, 0))
    print(signal_to(getpid(), 13))
    print(signal_handle(13, 0, 0))
    print(signal_handle(9, 0, 0) < 0)
    print(signal_handle(0, 0, 0) < 0)
```
```text
0
0
0
true
true
```

---

## Reference 51 — Taking a signal: `signal_wait`

`signal_wait(sig)` (128 = rt_sigtimedwait with a zero time structure) takes a signal that was
blocked with `block_signal` out of the queue and gives its number. A blocked signal is not deadly,
so the program takes it in its event loop instead of dying. An empty queue gives -11
(EAGAIN) without waiting, so it can be called once per round.


```ghoghnoos
import gh.os_linux

unsafe:
    print(signal_wait(10) < 0)
    print(block_signal(10))
    print(signal_to(getpid(), 10))
    print(signal_wait(10))
    print(signal_wait(10) < 0)
```
```text
true
0
0
10
true
```

---

## Reference 52 — Readable wait: `wait_readable`

`wait_readable(fd, usec)` (23 = select) waits up to `usec` microseconds for one
descriptor to become readable: 1 means ready, 0 means the timeout passed and -1 means error. Timeout 0
means ask right now and do not sleep. For several descriptors at once the same `epoll` is better; this
function is for one descriptor and without building a driver. A negative descriptor gets -1
before anything else, because shifting bits for a negative number is a runtime error.


```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/gh_readable_demo.txt"
    let w = open_write(p)
    write_all(w, "x")
    close_range(w, w, 0)
    let fd = open_read(p)
    print(wait_readable(fd, 0))
    print(wait_readable(0 - 1, 0) < 0)
    print(wait_readable(fd, 1000))
    close_range(fd, fd, 0)
```
```text
1
true
1
```

---

## Reference 53 — Host name: `host_name` and `set_host_name`

`host_name()` is the second field of `uname` (byte 65) — the "system version machine" that `uname()`
gives does not have the host name. `set_host_name(name)` (170 = sethostname) changes
it and is the system administrator's work: an ordinary program gets -1 and the name stays untouched.
A name longer than 64 characters gives -22 and zero means it was changed.


```ghoghnoos
import gh.os_linux

unsafe:
    let h = host_name()
    print(len(h) > 0)
    print(set_host_name("nope") < 0)
    print(host_name() == h)
```
```text
true
true
true
```

---

## Reference 54 — Scheduler priority: `sched_priority` and `set_sched_priority`

`scheduler_of`/`set_scheduler` spoke of and set the policy; the priority inside that
policy is here. `sched_priority(pid)` (143 = sched_getparam) reads the priority and
`set_sched_priority(pid, prio)` (142 = sched_setparam) sets it with the current policy.
For the normal policy the priority is always zero and any other value gets -22; for FIFO and
round-robin the range is 1 to 99 and raising it without privilege gives -1 (EPERM).


```ghoghnoos
import gh.os_linux

unsafe:
    print(sched_priority(getpid()))
    print(set_sched_priority(getpid(), 0))
    print(set_sched_priority(getpid(), 50) < 0)
    print(sched_priority(999999) < 0)
```
```text
0
0
true
true
```

---

## Reference 55 — Signal with data: `queue_signal` and `signal_wait_value`

`kill` and `send_signal` carry only the signal number. `queue_signal(pid, sig, value)`
(129 = rt_sigqueueinfo) sends a number with the signal too and the receiver reads it with
`signal_wait_value(sig)`, which gives the pair `[signal number, value]`. The signal must
be blocked in the receiver (`block_signal`), otherwise it runs before reading and the value is
lost. A nonexistent process gets -3 (ESRCH).


```ghoghnoos
import gh.os_linux

unsafe:
    print(block_signal(12))
    print(queue_signal(getpid(), 12, 4242))
    print(signal_wait_value(12))
    print(signal_wait_value(12)[0] < 0)
```
```text
0
0
[12, 4242]
true
```

---

## Reference 56 — Kernel clock state: `clock_state` and `clock_shift`

`clock_state()` (159 = adjtimex with mode zero) gives four numbers: `freq` in parts
per million, `maxerror`, `constant` and `tick` in microseconds. Reading it needs no
privilege. `clock_shift(ns)` moves the clock and needs CAP_SYS_TIME; without it
it gives -1 (EPERM) and the clock stays untouched.


```ghoghnoos
import gh.os_linux

unsafe:
    let st = clock_state()
    print(st[1] > 0, st[3] > 0)
    print(clock_shift(1000))
```
```text
true true
-1
```

---

## Reference 57 — Signal to one thread: `queue_thread_signal`

`queue_signal`'s destination is the whole process; `queue_thread_signal(tgid, tid, sig, value)`
(297 = rt_tgsigqueueinfo) carries the same data to a specific thread. `thread_id()` gives the current
thread's id. Reading is as before with `signal_wait_value` and a nonexistent thread
gets -3 (ESRCH).


```ghoghnoos
import gh.os_linux

unsafe:
    print(block_signal(12))
    print(queue_thread_signal(getpid(), thread_id(), 12, 7777))
    print(signal_wait_value(12))
```
```text
0
0
[12, 7777]
```

---

## Reference 58 — Current processor: `current_cpu`

`allowed_cpus()` said where we *can* run; `current_cpu()` (309 = getcpu)
says where we are running right now and also gives the NUMA node: `[cpu, node]`. After
pinning the process to one processor with `pin_cpu`, it reports the same.


```ghoghnoos
import gh.os_linux

unsafe:
    let cpus = allowed_cpus()
    print(pin_cpu(cpus[0]))
    let cur = current_cpu()
    print(cur[0] == cpus[0], cur[1] >= 0)
```
```text
0
true true
```

---

## Reference 59 — File cache hint: `advise_file` and `read_ahead`

`advise_file(fd, offset, len, advice)` (221 = fadvise64) tells the kernel how to read
this range: 0 normal, 3 read now, 4 do not read, 6 one-time use. `read_ahead`
(187) brings a range into the cache ahead of time; zero means it accepted, not that it
read the data. An unknown advice gets -22 (EINVAL).


```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/adv-demo.txt"
    print(file_write(p, "hello world 0123456789"))
    let fd = open_read(p)
    print(advise_file(fd, 0, 0, 3))
    print(advise_file(fd, 0, 0, 99) < 0)
    print(read_ahead(fd, 0, 32))
    close(fd)
```
```text
22
0
true
0
```

---

## Reference 60 — Same descriptor: `fds_same`

`dup_fd` gives a fresh descriptor on the same file whose cursor and status are shared; two
separate `open`s are not like that. `fds_same(a, b)` (312 = kcmp with type KCMP_FILE) says this:
zero means both are the same descriptor and a positive number means not — the kernel for "not" gives sometimes 1
and sometimes 2, so judge the answer with `> 0`, not with the exact number.


```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/kcmp-demo.txt"
    print(file_write(p, "abc"))
    let a = open_read(p)
    let b = open_read(p)
    print(fds_same(a, dup_fd(a)))
    print(fds_same(a, b) > 0)
    close(a)
    close(b)
```
```text
3
0
true
```

---

## Reference 61 — Symbolic link and mode: `make_link`, `link_target`, `set_mode`

`make_link(target, path)` (88) creates a symbolic link and does not need the target file to exist;
`link_target(path, size)` (89) reads its destination and gives empty text for a path without a link.
`set_mode(path, 420)` (90) sets permissions; 420 is that 0644 and `file_mode`
reads it back.


```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/link-demo-target.txt"
    let l = "/tmp/link-demo-alias.txt"
    file_write(p, "abc")
    del_file(l)
    print(make_link(p, l))
    print(link_target(l, 256) == p)
    print(set_mode(p, 420))
    print(file_mode(p))
    del_file(l)
```
```text
0
true
0
420
```

---

## Reference 62 — File ownership: `set_owner` and `set_link_owner`

`set_owner(path, uid, gid)` (92 = chown) changes the owner and `set_link_owner`
(94 = lchown) does the same on the symbolic link itself, not its target. The number -1 means "do not touch
this one". A non-root user can only give ownership to the same current owner or not touch
it; asking for root ownership gets -1 (EPERM).


```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/own-demo.txt"
    file_write(p, "abc")
    print(set_owner(p, 0 - 1, 0 - 1))
    print(set_owner(p, getuid(), 0 - 1))
    print(set_owner(p, 0, 0 - 1) < 0)
```
```text
0
0
true
```

---

## Reference 63 — Nanosecond waiting: `epoll_wait_ns`

`epoll_wait` takes the timeout in milliseconds; `epoll_wait_ns(ep, max_events, ns)`
(441 = epoll_pwait2) takes the timeout in nanoseconds and negative means forever. For latency-
sensitive work where one millisecond is coarse. Only watchable descriptors (pipe, socket)
are accepted; a regular file gives -1.


```ghoghnoos
import gh.os_linux

unsafe:
    let p = new_pipe()
    let ep = epoll_new()
    print(epoll_watch(ep, fd_at(p, 0), 1, 5))
    print(len(epoll_wait_ns(ep, 4, 20000000)))
    print(write_all(fd_at(p, 1), "x"))
    let ev = epoll_wait_ns(ep, 4, 20000000)
    print(len(ev), ev[0], ev[1])
```
```text
0
0
1
2 1 5
```

Each event has two incomes — the mask and the registered id — so the list of one event has two members;
details are in Reference 100.

---

## Reference 64 — Accepting with flags: `accept_fd_flags`

`accept_fd` gives a fresh descriptor; `accept_fd_flags(fd, flags)` (288 = accept4) does the same
with flags — 2048 non-blocking, 524288 close on exec. The flag reaches the accepted
descriptor, not the queue, so for "do not wait" the listening socket itself must be made
non-blocking; then an empty queue gives -11 (EAGAIN).


```ghoghnoos
import gh.os_linux

unsafe:
    let sp = "/tmp/acc-demo.sock"
    del_file(sp)
    let srv = new_socket(2049)
    print(bind_path(srv, sp), listen_fd(srv, 4))
    print(accept_fd_flags(srv, 524288) < 0)
    let cli = new_socket(1)
    print(connect_path(cli, sp))
    let a = accept_fd_flags(srv, 524288)
    print(a > 0)
    close(a)
    close(cli)
    close(srv)
    del_file(sp)
```
```text
0 0
true
0
true
```

---

## Reference 65 — Descriptor from another process and mode with flags

`pid_fd` gives a descriptor for a process and `pid_get_fd` opens that process's open descriptor in
this process too (438 = `pidfd_getfd`): a fresh number that points to the same file
and must be closed. For your own process permission is always there; for another process it gives -1.

`set_mode_at(dirfd, path, mode, flags)` (452 = `fchmodat2`) sets permissions like `set_mode`
but the path can be relative to `dirfd` and it has flags: 256 means do not follow the symbolic link.
On a symbolic link itself this flag is rejected, because a link has no permissions of its own.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/gh141.txt"
    let l = "/tmp/gh141.link"
    del_file(p)
    del_file(l)
    file_append(p, "abc")
    let fd = pid_get_fd(pid_fd(getpid()), open_read(p))
    print(fd > 0)
    print("[", read_all(fd, 3), "]")
    close(fd)
    print(set_mode_at(-100, p, 384, 0), file_mode(p) % 512)
    print(make_link(p, l))
    print(set_mode_at(-100, l, 384, 256) < 0)
    print(set_mode_at(-100, l, 420, 0), file_mode(p) % 512)
    del_file(l)
    del_file(p)
```
```text
true
[ abc ]
0 384
0
true
0 420
```

---

## Reference 66 — Name and link with relative path: `link_at`, `symlink_at`, `rename_at2`

Three calls whose path is relative to `dirfd` (-100 means from the current root):

- `link_at(old_dirfd, target, new_dirfd, path, flags)` (265 = `linkat`): hard link;
  the second name points to the same file. A duplicate name gives -17 and two separate file systems -18.
- `symlink_at(target, new_dirfd, path)` (266 = `symlinkat`): symbolic link; the text that is
  stored does not need to exist.
- `rename_at2(old_dirfd, old_path, new_dirfd, new_path, flags)` (316 = `renameat2`):
  with flag 0 it overwrites, with 1 it rejects if the destination exists, and with 2 it swaps two names;
  an unknown flag is -22.

```ghoghnoos
import gh.os_linux

unsafe:
    let a = "/tmp/gh142-a.txt"
    let b = "/tmp/gh142-b.txt"
    let l = "/tmp/gh142.link"
    let h = "/tmp/gh142-hard.txt"
    del_file(a)
    del_file(b)
    del_file(l)
    del_file(h)
    file_append(a, "A")
    file_append(b, "B")
    print(link_at(-100, a, -100, h, 0))
    print(link_at(-100, a, -100, h, 0) < 0)
    print(symlink_at(a, -100, l), "[", link_target(l, 256), "]")
    print(rename_at2(-100, a, -100, b, 2), "[", file_text(a), file_text(b), "]")
    print(rename_at2(-100, a, -100, b, 1) < 0)
    del_file(h)
    del_file(l)
    del_file(a)
    del_file(b)
```
```text
0
true
0 [ /tmp/gh142-a.txt ]
0 [ B A ]
true
```

---

## Reference 67 — Directory and removing a name with flags: `make_dir_at`, `unlink_at`

`make_dir_at(dirfd, path, mode)` (258 = `mkdirat`) creates a directory and its path is relative to
`dirfd`; `mode` is decimal (0755 = 493). An existing directory is -17 and a missing parent directory -2.

`unlink_at(dirfd, path, flags)` (263 = `unlinkat`) removes a name: with flag 0
a file or link, and with 512 (AT_REMOVEDIR = 0x200) an empty directory. A directory without that flag gives -21
(EISDIR), so if you forget the flag the directory stays in place.

```ghoghnoos
import gh.os_linux

unsafe:
    let d = "/tmp/gh143"
    let f = d + "/f.txt"
    del_file(f)
    del_dir(d)
    print(make_dir_at(-100, d, 493))
    print(make_dir_at(-100, d, 493) < 0)
    print(make_dir_at(-100, "/tmp/gh143/x/y", 493) < 0)
    file_append(f, "x")
    print(unlink_at(-100, f, 0))
    print(unlink_at(-100, d, 0) < 0)
    print(unlink_at(-100, d, 512))
```
```text
0
true
true
0
true
0
```

---

## Reference 68 — Disk priority: `io_priority`, `set_io_priority`

`set_priority` changed the processor scheduling priority; disk I/O priority is separate and
is read with `io_priority()` (252 = `ioprio_get`) and set with `set_io_priority(prio)`
(251 = `ioprio_set`). The number is a two-part package: the class in bits 13 and
up and the level in the low three bits. The value 0 means "no special priority" and the idle class is 24576.

```ghoghnoos
import gh.os_linux

unsafe:
    print(io_priority())
    print(set_io_priority(24576), io_priority())
    print(set_io_priority(57344) < 0)
    print(set_io_priority(0), io_priority())
```
```text
0
0 24576
true
0 0
```

---

## Reference 69 — Named pipe node: `make_node_at`

`make_node_at(dirfd, path, mode, dev)` (259 = `mknodat`) creates a special node and its path is
relative to `dirfd`. `mode` has the type and permissions together: named pipe 4096 (S_IFIFO)
plus 420 (0644) becomes 4516. A device node also needs `dev` and administrator permission. We do not open
the pipe in this example, because opening a pipe blocks until the other side comes.

```ghoghnoos
import gh.os_linux

unsafe:
    let fp = "/tmp/gh145.fifo"
    unlink_at(-100, fp, 0)
    print(make_node_at(-100, fp, 4516, 0))
    print(file_type(fp) - file_type(fp) % 4096, file_mode(fp) % 4096)
    print(make_node_at(-100, fp, 4516, 0) < 0)
    print(unlink_at(-100, fp, 0))
    print(file_type(fp) < 0)
```
```text
0
4096 420
true
0
true
```

---

## Reference 70 — Integer arithmetic: `gcd`, `lcm`, `ipow`, `isqrt`, `sign_i`

`abs`, `min` and `max` are in the language itself; five more arithmetic functions are in `gh.math`:

- `gcd(a, b)` greatest common divisor with the Euclidean algorithm, always non-negative.
- `lcm(a, b)` least common multiple; if one is zero it is zero.
- `ipow(base, n)` power with an integer exponent; base^0 is always 1 and a negative exponent gives zero.
- `isqrt(n)` integer square root by binary search (for 15 it is 3), and `sign_i(n)` the sign.

```ghoghnoos
import gh.math

print(gcd(48, 18), gcd(-48, 18))
print(lcm(4, 6), lcm(0, 5))
print(ipow(2, 10), ipow(2, -3))
print(isqrt(15), isqrt(16), isqrt(-4))
print(sign_i(-9), sign_i(0), sign_i(3))
```
```text
6 6
12 0
1024 0
3 4 -1
-1 0 1
```

---

## Reference 71 — Post-quantum key: `gh.mlkem`

Today's cryptography is built on the hardness of two number problems that a large quantum computer solves both in
a short time. `gh.mlkem` gives a method whose hardness depends on a different problem and stands up against that
computer too: the two sides, without exchanging the shared key, reach one shared
32-byte key.

Three jobs are done: **keygen** (you give a 32-byte seed `d` and a seed `z`, you get a public/private key pair),
**encapsulation** (with the public key and a random 32-byte message, you get the shared key and a "ciphertext") and
**decapsulation** (with the private key and the same ciphertext, exactly the same shared key comes back).

```ghoghnoos
import gh.mlkem
import gh.crypto

let d = unhex("000102030405060708090A0B0C0D0E0F000102030405060708090A0B0C0D0E0F")
let z = unhex("101112131415161718191A1B1C1D1E1F101112131415161718191A1B1C1D1E1F")
let keys = mlkem768_keygen(d, z)
print("ek", len(keys[0]), "dk", len(keys[1]))

let m = unhex("4142434445464748495051525354555657585960616263646566676869707172")
let out = mlkem768_encaps(keys[0], m)
print("k", len(out[0]), "c", len(out[1]))
print("decaps", mlkem_eq(mlkem768_decaps(keys[1], out[1]), out[0]))

var bad = out[1]
bad[0] = (bad[0] + 1) % 256
print("tamper", mlkem_eq(mlkem768_decaps(keys[1], bad), out[0]))
```
```text
ek 1184 dk 2400
k 32 c 1088
decaps true
tamper false
```

The `decaps true` line means the two sides reached one key. The `tamper false` line matters more: we changed one byte of
the ciphertext and the private key, instead of giving an error, returned a different shared key. This is "implicit rejection":
the eavesdropper does not notice the ciphertext was tampered with, but the key it builds does not match the sender's key and
the conversation fails right there — without anything about the private key leaking.

Three standard sizes are available: `mlkem512_*`, `mlkem768_*` and `mlkem1024_*`. The larger number gives more
security and a larger ciphertext. Each family has three functions: `_keygen(d, z)`, `_encaps(ek, m)` and
`_decaps(dk, c)`. You give the message `m` yourself so the tests are deterministic; in real use it is 32 random bytes.

---

## Reference 72 — Filesystem type and space: `fs_type`, `disk_space_fd`

`disk_space(path)` gave the four numbers of that path's file system. Two fresh functions open the same
information further.

`fs_type(path)` (137 = `statfs`) reads the structure's first field: the magic number of the file
system type. `0xEF53` means ext4, `0x01021994` means tmpfs, `0x58465342` means xfs and
`0x9123683E` means btrfs. Zero means the path was not read; since zero is itself not a type, zero always means
"I do not know".

`disk_space_fd(fd)` (138 = `fstatfs`) is the same four numbers of `disk_space`, but from the descriptor of
an open file: for a file whose name we do not have, or whose name may move before the moment of reading.
An invalid descriptor gives an empty list, not four zeros.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/gh148.txt"
    file_write(p, "0123456789")
    let fd = open_read(p)
    print(fs_type("/tmp") > 0)
    print(fs_type(p) - fs_type("/tmp"))
    let a = disk_space("/tmp")
    let b = disk_space_fd(fd)
    print(len(b), b[0] == a[0], b[1] == a[1])
    print(len(disk_space_fd(fd + 5000)))
    print(close(fd), unlink_at(-100, p, 0))
```
```text
true
0
4 true true
0
0 0
```

The first line says `/tmp` has a known type. The second line is zero because the fresh file was created in that same
file system of `/tmp`; the magic number differs across machines, so we print the difference
not itself — this example's output is the same everywhere. The third line: four numbers, and its first two are exactly
those two numbers of `disk_space` on the same path; the rest are equal too, because it is one file system. The fourth line
is zero because `fd + 5000` is not an open descriptor. The last line is both zeros: closing and removing the file.

The block size (`b[0]`) and the block count (`b[1]`) can be multiplied to get the total capacity in bytes;
`b[3]` is the space available to the unprivileged user, which for "how much room do I have" is more correct than `b[2]`.

---

## Reference 73 — Signal-free timer: `ptimer_open`, `ptimer_arm`, `ptimer_left`, `ptimer_remove`

`timer_fd` gave a descriptor we woke up by reading. The POSIX timer is nothing but
a descriptor: an id in the kernel that counts and — if you want — sends a signal. This family
is signal-free: its notification is `SIGEV_NONE`, so the timer only counts and reading the remainder is our job.

```ghoghnoos
import gh.os_linux

unsafe:
    let t = ptimer_open(1)
    print(t >= 0, ptimer_open(99) < 0)
    print(ptimer_arm(t, 3000000000, 0))
    let a = ptimer_left(t)
    print(len(a), a[0] > 0, a[0] <= 3000000000, a[1])
    print(ptimer_arm(t, 2000000000, 1000000000))
    print(ptimer_left(t)[1])
    print(len(ptimer_left(t + 4000)))
    print(ptimer_remove(t), ptimer_remove(t) < 0)
```
```text
true true
0
2 true true 0
0
1000000000
0
0 true
```

`ptimer_open(clock)` (222 = `timer_create`) takes the clock: 0 real time, 1 monotonic, 7
non-sleeping. The first line says two things: a valid id was created and `99` was rejected. The second line is zero,
meaning it was armed. The third line: a two-member list, remainder positive and at most those three seconds, and a repeat period
of zero — because this arming was one-time. The fifth line is exactly one billion: the repeat period in
nanoseconds came back as we wanted. `t + 4000` is an invalid id, so an empty list comes and
`len` becomes zero. The last line: successful removal is zero and removing again -1.

Two real traps found by testing on this very kernel:

- **Arming with zero does not stop the timer.** The `timer_settime` documentation says `it_value = 0` stops the
  timer; on this kernel (7.0.0-44-generic) the timer keeps counting and `ptimer_left`
  still gives a decreasing number. We tried three ways: the `gh.os_linux` wrapper, the raw call
  `__syscall(223, …)`, and a separate program that calls `timer_settime` itself — all three gave the same
  answer, so neither the `gh.os_linux` wrapper nor the raw call is at fault; on this kernel the behavior
  is the same as you see in the example below. To stop, `ptimer_remove` it and if needed rebuild.
- **A negative clock id is not an error.** `-7` was not rejected, because negative ids are processor or thread clocks
  and the kernel accepts them; to test the error path you must give a large invalid number like `99`.

Example of this trap: arm for two seconds, then arm with zero, and read the remainder — which does not become
zero:

```ghoghnoos
import gh.os_linux

unsafe:
    let t = ptimer_open(1)
    print(ptimer_arm(t, 2000000000, 0))
    print(ptimer_arm(t, 0, 0))
    print(ptimer_left(t)[0] > 0)
    print(ptimer_remove(t))
```
```text
0
0
true
0
```

The remainder is in nanoseconds (`[left_ns, every_ns]`), so multiply by one billion yourself to
compare with seconds. For waking via a descriptor, `timer_fd` is simpler; for measuring elapsed
time or in-program deadlines, this same id is enough and no signal disturbs the program's flow.

---

## Reference 74 — Changing ids: `set_real_eff_uid` and the `set_fs_*` family

`user_ids()` and `group_ids()` read the three ids: real, effective and saved. These four
functions write them, and all have one security rule: changing to an id other than your own ids
needs root privilege.

```ghoghnoos
import gh.os_linux

unsafe:
    let u = user_ids()
    let g = group_ids()
    print(len(u), len(g), u[0] == u[1])
    print(set_real_eff_uid(u[1], u[1]), set_real_eff_gid(g[1], g[1]))
    print(set_fs_uid(u[1]) == u[1], set_fs_gid(g[1]) == g[1])
    let nonroot = u[1] != 0
    print((set_real_eff_uid(u[1] + 1, u[1] + 1) < 0) == nonroot)
    let prev = set_fs_uid(u[1] + 1)
    set_fs_gid(g[1] + 1)
    print(prev == u[1])
    set_fs_uid(u[1])
    set_fs_gid(g[1])
    print(user_ids() == u, group_ids() == g)
```
```text
3 3 true
0 0
true true
true
true
true true
```

This example does not print the ids, it prints only the **comparison result**; that is why its output
is the same for the root user and an ordinary user (here tested with id 1000). First line: three ids
of each, and the real id is the same as the effective. The second line is two zeros: setting your own id always
succeeds and does not change identity. The third line is `true true`: `set_fs_uid` and `set_fs_gid` return the
**previous** value and the previous one was the same current id. The fourth line compares expectation with reality:
for an unprivileged user the change to `u[1] + 1` must fail and for root must succeed,
and `true` means exactly that happened. The fifth line is the main trap of this family: `set_fs_uid(u[1] + 1)` also
looks "successful", because its output is again the previous id; so it becomes `true`, but the identity
was not changed. The last line also shows none of the three ids moved.

The difference of the two families: `set_real_eff_uid`/`set_real_eff_gid` (113/114) change the process's own
identity — it is the effective one, it returns errors and going back is harder. `set_fs_uid`/`set_fs_gid`
(122/123) only decide with which id a fresh file is created; the effective id stays
untouched and no error is reported. For creating a file with another owner, this second one is the right way,
not changing the process identity.

---

## Reference 75 — Owner with relative path: `set_owner_at`

`set_owner` and `set_link_owner` changed the owner with an absolute path. `set_owner_at`
(260 = `fchownat`) takes the path relative to a directory descriptor, and it has flags: zero means
follow the symbolic link, 256 (`AT_SYMLINK_NOFOLLOW`) means change the link itself. 512
(`AT_REMOVEDIR`) is the directory-removal flag and has nothing to do with this family; `fchownat` rejects it with
`EINVAL`, so do not give 512 here. With this one function both the work of `chown` and the work of
`lchown` is possible, without building the full path name.

```ghoghnoos
import gh.os_linux

unsafe:
    let u = user_ids()
    let g = group_ids()
    file_write("/tmp/gh151.txt", "x")
    let d = open_dir("/tmp")
    print(set_owner_at(d, "gh151.txt", u[1], g[1], 0))
    print(set_owner_at(d, "gh151.txt", u[1], g[1], 256))
    print(set_owner_at(d, "gh151.txt", u[1], g[1], 512) < 0)
    print(set_owner_at(d, "nope-gh151.txt", u[1], g[1], 0) < 0)
    print(set_owner_at(d + 5000, "gh151.txt", u[1], g[1], 0) < 0)
    let nonroot = u[1] != 0
    print((set_owner_at(d, "gh151.txt", u[1] + 1, g[1], 0) < 0) == nonroot)
    print(close(d), unlink_at(-100, "/tmp/gh151.txt", 0))
```
```text
0
0
true
true
true
true
0 0
```

The first line is zero: the owner is the same current owner and allowed for non-root. The second line is also zero and shows
flag 256 is accepted (on a regular file it does the same job as zero). The third line tests that same
flag with the number 512 and gives `true`: `EINVAL`. The fourth line tests a missing path
and the fifth an invalid descriptor — both give negative, one `ENOENT` and the other `EBADF`. The
sixth line compares expectation with reality: `u[1] + 1` is another owner and an unprivileged user has no permission
(`EPERM`), so for them `true` and for root `false`, and the comparison prints `true` in both cases.
The last line closes the descriptor and removes the test file
with `AT_FDCWD` (-100 meaning "current directory").

The returned number on the error path is not just "negative": `ENOENT` is -2, `EBADF` is -9 and `EINVAL` is
-22, so if you want to know the reason keep the number itself; in this example we only test its sign
so the output stays the same on different machines.

---

## Reference 76 — Lock with flags and cache warming: `page_lock_flags`, `prefetch_range`

`page_lock` (149 = `mlock`) brings all pages of the range into memory at once and keeps them.
For a buffer that maybe never all gets needed this is wasteful; `mlock2` (325) gives the same lock with a
flag and flag 1 (`MLOCK_ONFAULT`) says the page is locked at first touch.
`lock_on_fault(addr, len)` is the shorthand for exactly this: it calls exactly `page_lock_flags(addr, len, 1)`
and its name says what it does.

`prefetch_range` (187 = `readahead`) is another family: it locks nothing, only tells the kernel to
read this file range from disk so the next read is not slow. For a large file on a
cold disk, this one call can shorten the next wait.

```ghoghnoos
import gh.os_linux

unsafe:
    let mb = __buf(8192)
    print(page_lock_flags(__ptr(mb), 8192, 0), page_lock_flags(__ptr(mb), 8192, 2) < 0)
    print(lock_on_fault(__ptr(mb), 8192), page_unlock(__ptr(mb), 8192))
    file_write("/tmp/gh152.txt", "0123456789")
    let pf = open_read("/tmp/gh152.txt")
    print(prefetch_range(pf, 0, 64), prefetch_range(pf, 0, 0))
    print(prefetch_range(pf + 5000, 0, 64) < 0)
    let pp = new_pipe()
    print(prefetch_range(fd_at(pp, 0), 0, 64) < 0)
    print(close(pf), close(fd_at(pp, 0)), close(fd_at(pp, 1)), unlink_at(-100, "/tmp/gh152.txt", 0))
```
```text
0 true
0 0
0 0
true
true
0 0 0 0
```

The first line: flag zero was accepted and flag 2, which is unknown, got `EINVAL`. The second line: flag 1
was accepted and `page_unlock` freed it. The third line is two zeros: warming the first sixty-four bytes
and the same with length zero — this kernel does not count length zero an error, it just does nothing. The fourth line is the
invalid descriptor. The fifth line is the most important trap of this call: a pipe is not a file and `readahead` on it
fails; so before warming, make sure the descriptor is a regular file. The last line closes everything
and removes the test file.

Locking has a quota: `resource_limit(8)` (RLIMIT_MEMLOCK) gives the cap of locked bytes and more than it
gets `EPERM`, just as `lock_all` would. With `page_lock_flags` flag 1 you can nominate a large
buffer and spend the quota only on pages that are actually
read.

---

## Reference 77 — Scheduling attributes in one structure: `sched_attr_of` and `set_sched_attr`

`set_scheduler`/`scheduler_of` only saw the policy and `get_priority`/`set_priority` only
nice. `sched_getattr`/`sched_setattr` (315/314) give all together: the
`sched_attr` structure that holds policy, nice, real-time priority, flags and (for the deadline policy) times
in itself.

```ghoghnoos
import gh.os_linux

unsafe:
    let sx = sched_attr_of(0)
    print(len(sx), sx[0] <= 6, sx[3])
    print(sx[0] == scheduler_of(0))
    print(set_sched_attr(0, sx[0], sx[1], sx[2]))
    print(len(sched_attr_of(999999)))
```
```text
4 true 0
true
0
0
```

The first line: four members, a policy in the allowed range (0 to 6) and zero flags.
The second line is `true` because both ways of reading the policy reach one number: the fresh structure
and the old `sched_getscheduler`. The third line is zero: setting exactly the current values is
always allowed, even for an unprivileged user. The fourth line is zero because process 999999
does not exist and `sched_attr_of` gives an empty list on the error path.

The structure is filled with size 48 bytes (SCHED_ATTR_SIZE_VER0). If later kernel versions add a fresh
field, the requested size becomes larger and the kernel says with `E2BIG` the buffer is small —
so if one day you get an "empty list" while the process exists, first make the size larger.

Note: for real-time policies (1 and 2) the priority is 1 to 99 and taking it needs root privilege;
for the normal policy (0) and batch (3) and idle (5) the priority must stay zero and the rest of the behavior setting is
summed up in this same nice. (4 is unused and 6 is the deadline policy which wants its own priority and times.)
---

## Reference 78 — `gh.mikhi`: the Mikhi role

`gh.mikhi` does two jobs: it makes decorative geometric motifs (SVG and a stylesheet with colors from the stylesheet's variables) and has a layer for hardening code reading. Everything comes from one deterministic seed, so the same seed always gives the same motif.

`gh.mikhi` does two jobs: it makes decorative geometric motifs (SVG and a stylesheet with colors from the stylesheet's variables) and has a layer for hardening code reading. Everything comes from one deterministic seed, so the same seed always gives the same motif.

```ghoghnoos
import gh.mikhi

let s = mikhi_seed(7)
let pattern = mikhi_tile(MikhiTile.Spiral, 48, s)
print(starts_with(pattern, "<svg"), contains(pattern, "mk-tile-spiral"), len(pattern) > 300)

let src = "fn secret(x: Int) -> Int:\n    return x + 41\n\nprint(secret(1))\n"
let locked = mikhi_lock(src, s)
print(contains(locked, "secret"), len(locked) > len(src), len(src))
```
```text
true true true
false true 62
```

The second line is the three metrics: in the locked code the name `secret` is no longer there, the text has grown longer (seed-derived names sit in place of the original names) and the original text was 62 characters. The lock is built of two layers — `mikhi_rename` for names and `mikhi_encode` for strings and numbers — and the locked program still gives the same result. But this is obfuscation, not encryption: whoever runs the program has the decoder too. The decorative motifs come with `mikhi_glyphs`, `mikhi_border`, `mikhi_tile`, `mikhi_pattern`, `mikhi_animate` and `mikhi_palette`.

### The third layer and integral build

`mikhi_seal(code, s, checks)` hashes the program text before the check mark with BLAKE3 and splits the hash into several XOR shares; each check tests a separate 8-character (32-bit) window of the hash with its own shares, so patching one point does not switch all of them off. `mikhi_build` at level 3 builds eight independent checks that together cover the eight hash windows and test all 64 characters (256 bits) of the hash. The response to a mismatch is printing a warning and continuing, not destroying data. `mikhi_build(src, s, level, mode)` gives both modes in one place: mode `decorative`, `security` or `both`, and level 1 (names) to 3 (names + data + integrity); invalid input is returned with `Result`, not by crashing. `scripts/crypto-test.sh` builds the level-3 program with the compiler, compares the interpreter's and the native binary's output with the original program and, by tampering with the text, sees the eight warnings.

```ghoghnoos
import gh.mikhi

let s = mikhi_seed(7)
let src = "print(\"hi\")\n"
match mikhi_build(src, s, 3, "security"):
    Ok(code):
        print(len(code) > len(src), contains(code, "mikhi-seal"))
    Err(e):
        print("err", e)

match mikhi_build(src, s, 4, "security"):
    Ok(_):
        print("accepted")
    Err(e):
        print("rejected")
```
```text
true true
rejected
```

**Limits.** This layer raises the cost of reading and tampering; it does not make analysis impossible. Anything that runs on an attacker's own machine is eventually readable by that attacker, given time and a debugger, so this library makes no "unbreakable" claim. What it does give: friction against casual copying, naive static analysis and simple diffing between builds. What it does not give: resistance to a determined attacker with a debugger and full control of their own machine. This raises the cost of reading and tampering; it does not make analysis impossible. Anything that runs on an attacker's own machine is eventually readable by that attacker, given time and a debugger, so this library makes no "unbreakable" claim. What it does give: friction against casual copying, naive static analysis and simple diffing between builds. What it does not give: resistance to a determined attacker with a debugger and full control of their own machine.

---

## Reference 79 — Compiler message vocabulary changes


The eight frequent long messages were shortened so they read like a Persian sentence and tell the way right there; their total went from 491 characters to 388 characters (21% shorter) and their meaning did not change, so the translations in the other 29 languages too stay valid.

| Before | After |
|---|---|
| A borrow can only be taken from a specific place (variable, field or index), not from a temporary value | A borrow is taken only from a variable, field or index, not from a temporary value |
| A borrow ("&") cannot be kept in a variable; hand it to the call right there | Do not put a borrow ("&") in a variable; give it to the function right there |
| A borrow ("&") cannot be returned from a function; return the value's holder or make a copy | A borrow ("&") cannot be returned from a function; return the owner of the value or take a copy |
| A constant value must be a constant expression (a number, string, bool or their combination) | A constant value must itself be constant: a number, text, bool or their combination |
| An empty list has no type; write its type, for example `let xs: [Int] = []` | An empty list has no type; write: `let xs: [Int] = []` |
| An empty Map has no type; write its type, for example `let m: Map[Str, Int] = {}` | An empty Map has no type; write: `let m: Map[Str, Int] = {}` |
| The None type is not clear; write its type, for example `let x: Option[Int] = None` | The None type is not clear; write: `let x: Option[Int] = None` |
| The full Result type is not clear; write its type, for example `let r: Result[Int, Str] = Ok(1)` | The full Result type is not clear; write: `let r: Result[Int, Str] = Ok(1)` |

One separate change of these eight also came in this period and that one changed meaning: the `Dynamic` message earlier said "run with the run command", but `run` itself calls the native code generator and gives the same error; now it says "run with the interp command", meaning the only command that actually works (step 34). This key was translated at the same time in all 30 catalogs, so no translation stayed old.

---
## Reference 80 — Random bytes from the kernel: `random_hex` and `random_below`

A number you keep in a variable and add "one unit" to is worthless for keys and tokens: anyone who sees the program once guesses the next number. `random_hex(n)` takes `n` bytes from the kernel itself (318 = getrandom) and gives 2n hexadecimal characters; `random_below(n)` a number in the range 0 to `n - 1`. The kernel gives from its own entropy pool, so two calls in a row are not the same and the value is good for session id, salt and key.

```ghoghnoos
import gh.os_linux

unsafe:
    let h = random_hex(12)
    print(len(h), h != random_hex(12))
    print(random_below(1), random_below(6) < 6, random_below(1000) < 1000)
```
```text
24 true
0 true true
```

`random_hex(0)` gives empty text and `random_below` with a boundary of zero or one, zero. The division remainder is slightly biased (for 6 and 1000 its difference is unmeasurable), so for coin tossing, spreading work and sampling it is good, and for building a cryptographic key you must give the bytes themselves to the algorithm, not their remainder.

## Reference 81 — Heap boundary and file hint: `heap_end` and `advise_fd`

`heap_end()` (12 = brk with a zero argument) gives the upper boundary of the program's heap without changing anything; the number is page-aligned and serves for the report "how much memory I took". `advise_fd(fd, offset, len, advice)` (221 = posix_fadvise) tells the kernel what to do with the open file: 3 means bring into memory ahead, 2 means I will read sequentially, 4 means throw the data away. A known advice gives zero and unknown negative 22 (EINVAL), and `len` zero means to the end of the file.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/gh-advise.txt"
    let fd = open_write(p)
    write_all(fd, "abcdefgh")
    print(advise_fd(fd, 0, 0, 3), advise_fd(fd, 0, 4, 2), advise_fd(fd, 0, 0, 99))
    print(close(fd), unlink_at(-100, p, 0))
    print(heap_end() % 4096 == 0, heap_end() > 0)
```
```text
0 0 -22
0 0
true true
```

These hints are not coercion: the kernel can ignore them and none of them changes the content. For a large file read once in a row, 2 makes reading slightly cheaper; for a file no longer needed, 4 lowers memory pressure.

---

## Reference 82 — Peer identity and socket kind: `peer_cred` and `socket_kind`

On a Unix socket the peer does not claim who it is; the kernel itself says it. `peer_cred(fd)` (55 = getsockopt with option 17 = SO_PEERCRED) reads the `ucred` structure and gives a three-number list: the process, user and group id of the peer, the ones it had at the moment of `connect` and which do not change afterwards. Because the kernel fills the value, the peer cannot forge it; that is why a service listening on a Unix socket rests its access decision on this, not on a message that arrived. `socket_kind(fd)` is the same getsockopt with option 3 = SO_TYPE: 1 stream, 2 datagram. On a descriptor that is not a socket it gives a negative, so it serves to reject bad input before reading and writing.

```ghoghnoos
import gh.os_linux

unsafe:
    let sp = new_socket_pair(1)
    print(socket_kind(fd_at(sp, 0)), socket_kind(fd_at(sp, 1)))
    let pc = peer_cred(fd_at(sp, 0))
    print(len(pc), pc[0] == getpid(), pc[1] == getuid(), pc[2] == getgid())
    let p = "/tmp/gh-cred.txt"
    let f = open_write(p)
    print(socket_kind(f) < 0, len(peer_cred(999999)))
    print(close(f), unlink_at(-100, p, 0), close(fd_at(sp, 0)), close(fd_at(sp, 1)))
```
```text
1 1
3 true true true
true 0
0 0 0 0
```

A socket that `new_socket_pair` makes has both ends in this same process, so the peer identity is this process itself and comparing with `getpid`, `getuid` and `getgid` gives three `true`; on a socket connected to another process, the same three numbers give its ids. A missing descriptor gives an empty list and the kind of a regular file is negative, not 1 or 2.

---

## Reference 83 — A second name and asking access: `hard_link` and `access_at`

`make_link` made a symbolic link: a small file that holds another path. `hard_link` is something else (86 = link): a second name for the same node on disk. Afterwards the two paths have one inode, the link count of one went up, size and content are one, and if you delete one the other stays with the same content. A repeated second name is refused with -17 and two paths on two different filesystems with -18.

`access_at` (269 = faccessat) tells the kernel "if I open this file right now, do I have permission?" — without opening it. It has two advantages over `can_access`: it checks a path relative to an open folder descriptor with a short name, and it accepts flag 512 (AT_EACCESS) to check with the effective id, not the real id. `mode` is bits: 4 read, 2 write, 1 execute, 0 existence only. A missing file gives `false`, like a missing permission.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/gh-link.txt"
    let q = "/tmp/gh-link2.txt"
    let f = open_write(p)
    write_all(f, "hi")
    print(close(f))
    print(hard_link(p, q), file_ino(p) == file_ino(q), file_size(q))
    print(hard_link(p, q), unlink_at(-100, q, 0), file_size(p))
    let d = open_dir("/tmp")
    print(access_at(d, "gh-link.txt", 4, 0), access_at(d, "gh-link.txt", 1, 0), access_at(d, "nope", 4, 0))
    print(can_access(p, 4), can_access(p, 1))
    print(close(d), unlink_at(-100, p, 0))
```
```text
0
0 true 2
-17 0 2
true false false
true false
0 0
```

The second line makes the hard link: both names have one inode and the size of the second name is the same 2 bytes. The third line does the same work again and gets -17, then removes the second name and the first stays untouched with the same 2 bytes. The fourth line is three questions: read yes, execute no (the file is 0644 and has no execute bit) and a missing name no. The same two answers are repeated with `can_access` via the absolute path.

---

## Reference 84 — A signal to one thread: `signal_thread` and `thread_alive`

`kill` (62) gives the signal to the process group and the kernel itself picks a thread that the signal does not close; when only one specific thread should wake, this is not enough. `signal_thread(pid, tid, sig)` (234 = tgkill) makes the target exact: `pid` is the group and `tid` the thread. The kernel checks that the thread belongs to the same group, so it cannot carry a signal to a thread of another process — the same hole old `tkill` had. Zero means delivered and -3 (ESRCH) means no such thread in that group.

Number zero means "no signal": no signal goes and the answer only says whether such a thread exists — the same work `kill -0` does. `thread_alive` returns the same as a `Bool` and serves before sending a real signal (or before waiting on a thread that may be dead).

```ghoghnoos
import gh.os_linux

unsafe:
    let me = getpid()
    let th = thread_id()
    print(signal_thread(me, th, 0), thread_alive(me, th))
    print(signal_thread(me, 999999, 0), thread_alive(me, 999999))
    print(thread_alive(me, th), thread_alive(me + 100000, th))
```
```text
0 true
-3 false
true false
```

The process is single-threaded, so `thread_id()` is the same `getpid()` and its own thread is alive: zero and `true`. Id 999999 is not in this group, so -3 and `false`; and a group that does not exist also gives `false`, even if the hypothetical thread were alive — the kernel checks the "same group" condition.

---

## Reference 85 — A semaphore with a deadline: `sem_change_timed`

`sem_change` (65 = semop) has two states and both are sharp: either the operation happens or with `IPC_NOWAIT` it gives `EAGAIN` at once; if the flag is zero and the semaphore is not ready, it waits forever — and if the process that should release it dies, the waiter stays forever. `sem_change_timed` (220 = semtimedop) is the same atomic operation with a deadline: `ms` zero means "right now", a positive number means "wait this long", and if it did not become possible in that time it gives -11 (EAGAIN). Negative `ms` is the same unlimited behavior of `sem_change`.

The operation structure is the same six-byte `sembuf` and the deadline a sixteen-byte `timespec` (seconds and nanoseconds). The millisecond is broken into these two numbers, so deadlines shorter than one second are exact too.

```ghoghnoos
import gh.os_linux

unsafe:
    let se = sem_new(0, 1, 896)
    print(sem_control(se, 0, 16, 1))
    print(sem_change_timed(se, 0, -1, 0, 0), sem_change_timed(se, 0, -1, 0, 0))
    print(sem_change_timed(se, 0, 1, 0, 0), sem_control(se, 0, 12, 0))
    print(sem_control(se, 0, 0, 0))
```
```text
0
0 -11
0 1
0
```

The fresh set is made with one semaphore and value 1 (`SETVAL`). The first take succeeds and the value becomes zero, so the second take with a zero deadline gives the same -11 that `IPC_NOWAIT` gave, but without needing the flag. The release raises the value by one and `GETVAL` reads the same 1; the last line cleans the set with `IPC_RMID`.

---

## Reference 86 — A secret in the keyring: `key_add`, `key_read` and `key_unlink`

Passwords and keys must not come on the command line (any user sees them with `ps`) and must not stay in a file. The kernel keyring is the middle place: the secret sits in kernel memory, has an id, and only the same process (and root) can read it. `key_add(kind, name, value)` (248 = add_key) makes the key and returns its id; `key_read(id)` (250 = keyctl with command 11 = KEYCTL_READ) first asks the length with an empty buffer and then reads exactly that much, so a secret with zero bytes inside also comes back whole; and `key_unlink(id)` (command 9) detaches the key from the ring so it is freed when its last link goes.

The keyring of these functions is the "process" ring (-2), not session or user: with the end of the same process the key goes too and nothing stays for later processes. A missing key, a revoked key and a detached key all three give an empty text, not an error — reading a gone secret is nothing to report, just "there is nothing".

```ghoghnoos
import gh.os_linux

unsafe:
    let k = key_add("user", "gh-secret", "s3cr3t")
    print(k > 0, key_read(k))
    print(key_unlink(k), key_read(k) == "", key_read(999999999) == "")
```
```text
true s3cr3t
0 true true
```

The first line takes a positive id and reads the same written secret. The second line detaches the key (0), reading the same id again gives an empty text and an id that never existed gives the same. For a short-lived secret this is enough; nothing was written to disk and it was not seen in the process list either.

---

## Reference 87 — A process with `clone3` and the futex list: `clone_child3` and `robust_list_of`

`fork` (57) has one call and nothing else is chosen. `clone3` (435) takes all choices in one place in an eleven-field structure: sharing flags, the pidfd id, stack address, TLS and the child-end signal. `clone_child3(flags, exit_signal)` builds the same structure with zeroed fields and fills only those two: `flags` zero means nothing is shared with the father (the same fork behavior) and `exit_signal` equal to 17 (SIGCHLD) means the father is told when the child dies. In the child zero returns and in the father the child id.

`robust_list_of(pid)` (274 = get_robust_list) reads the list the kernel walks when a thread dies: for each futex in it it sends one `FUTEX_WAKE`, so waiters wake and the lock of a dead owner is not left ownerless. The list is two numbers: the head of the chain and the length of each node; a node is three 64-bit pointers, so the length is a multiple of 24, and if nobody set a list it is zero. This is what a debugging tool reads to find hanging locks.

```ghoghnoos
import gh.os_linux

unsafe:
    let rl = robust_list_of(getpid())
    print(len(rl), rl[1] % 24)
    let cp = clone_child3(0, 17)
    if cp == 0:
        exit_now(7)
    let st = wait_child(cp)
    print(len(st) == 2, st[0])
```
```text
2 0
true 7
```

The first line takes two numbers and the node length is divisible by 24. The second line makes the child: the second process itself gets zero and exits at once with code 7, the father takes the child id, waits on it with `wait_child` and reads the same 7. Both prints come only from the father, because the child left before reaching them.

---

## Reference 88 — Rootless seccomp: `no_new_privs`, `bpf_insn` and `seccomp_filter`

Seccomp means "after this point, the kernel asks a filter before every system call". The filter is a small BPF program: each instruction 8 bytes, a 16-bit code and a 32-bit value, and the last instruction says "allow" or "refuse" or "pull". `bpf_insn(prog, index, code, k)` writes one instruction in its place and `seccomp_filter(prog, len)` (317 = seccomp, mode 1 = SECCOMP_SET_MODE_FILTER) installs the program.

It also works without root, on one condition: before installing, `no_new_privs()` (157 = prctl with job 38) must be set — the same promise that says "even by running a setuid program I gain no fresh privilege". This promise is one-way and cannot be taken back; the filter also stays until the end of the process and its children inherit it.

```ghoghnoos
import gh.os_linux

unsafe:
    let prog = __buf(8)
    print(bpf_insn(prog, 0, 6, 2147418112))
    print(no_new_privs(), seccomp_filter(prog, 1))
    print(getpid() > 0, thread_id() > 0)
```
```text
0
0 0
true true
```

The written instruction has code 6 (BPF_RET|BPF_K: return at once) and value 2147418112 which is the same 0x7FFF0000 = SECCOMP_RET_ALLOW, so the one-instruction filter allows everything. Both calls return zero and after installing `getpid` and `thread_id` still work. The same skeleton with more instructions (checking the call number, counting arguments and a refuse answer) builds the restriction layer.

---

## Reference 89 — Raw file reading: `read_raw_at`

A file is not always text: an executable header, an image, an archive and every binary thing have bytes that are not valid text. `read_part_at` runs the result through `text()` and stops right there with "invalid conversion" — right for a text file and blocking for the rest. `read_raw_at(fd, size, at)` (327 = preadv2) is the same read from an arbitrary place without the bytes being checked; the result is a string that `__peek` and `__peekb` can read directly and wherever text is needed, the caller itself applies `text()`.

When counting, `len` counts characters and zeros inside the data cut it short; for binary data `bytes_len` says the truth. It is exactly this difference that the sample below shows.

```ghoghnoos
import gh.os_linux

unsafe:
    let fd = open_read("bin/ghoghnoos")
    let h = read_raw_at(fd, 4, 0)
    print(bytes_len(bytes(h)), __peek(__ptr(h)) & 4294967295)
    print(close(fd))
```
```text
4 1179403647
0
```

The first four bytes of every ELF file are that magic which makes the number 1179403647 (0x464C457F) and four bytes were counted. With `read_part_at` this same call gave "invalid conversion" before reaching the number; this is why the tool `language/tools/elf_deps.gh` and the gate `scripts/elf-test.sh` are built on it: the built executable needs no dynamic library and the language reads this from the file itself, not from the output of an external tool.

---

## Reference 90 — The personality of a process: `persona`, `persona_set` and `exec_pages_readable`

The kernel keeps a "personality" for each process (135 = personality): a few bits that change the behavior of pages. Reading is with argument 0xFFFFFFFF and changes nothing; writing returns the value before the change, so to restore, give the same returned value again. Two important bits: 0x0040000 (READ_IMPLIES_EXEC) means "every readable page be executable too" and 0x0080000 (ADDR_NO_RANDOMIZE) which has no effect after the process has started.

For a code generator this is a direct question: if the first bit is on, the kernel itself makes every readable page executable and separating the writable from the executable (W^X) has no meaning on this process; if it is off, the separation is a real border and must be kept in the executable structure. `exec_pages_readable()` returns the same bit as a `Bool`.

```ghoghnoos
import gh.os_linux

unsafe:
    print(persona() & 65535 == 0, exec_pages_readable())
    print(persona_set(262144) != 0 - 1, exec_pages_readable())
    print(persona_set(0) != 0 - 1, exec_pages_readable())
```
```text
true false
true true
true false
```

First line: the base personality on this kernel is zero (PER_LINUX) and the read-execute bit is off. The second line turns the bit on and it is read the same moment; the third line turns it back and the answer is again `false`. Both calls return the previous value, not zero — exactly what is needed for restoring.

---

## Reference 91 — The map seal and the file cache: `seal_map` and `cache_stat`

Two other ends of the same memory chain: one seals a range that must no longer be moved or have its access opened, and the other asks whether the pages of a file have come from disk or are still in the cache.

`seal_map(addr, len, flags)` (462 = mseal) seals the mapped range. After that the kernel no longer allows `protect` (changing access) or freeing (`munmap`) on the same range and both are refused with EPERM; writing in the current access and `advise_map` stay free — it is a seal of access, not of content. The flag is for now only zero; anything else gives EINVAL.

`cache_stat(fd, from, len)` (451 = cachestat) gives five numbers: the count of pages in the cache, dirty (written but not yet reached disk), being written, evicted and freshly evicted. Unlike `map_resident`, which asks about the residency of a map of this process, this one asks about the cache of the file itself and works with a descriptor; an invalid descriptor gives an empty list.

```ghoghnoos
import gh.os_linux

unsafe:
    let m = mmap_anon(8192)
    print(seal_map(m, 8192, 1) < 0)
    print(seal_map(m, 8192, 0) == 0)
    print(protect(m, 8192, 0) < 0, advise_map(m, 8192, 4) == 0)

    let p = "/tmp/gh-cachestat.txt"
    file_write(p, "abcdefgh")
    let fd = open_read(p)
    print(len(read_part_at(fd, 8, 0)))
    let cs = cache_stat(fd, 0, 4096)
    print(len(cs) == 5, cs[0] >= 1, cs[1] == 0)
    print(len(cache_stat(9999, 0, 4096)) == 0)
    close(fd)
```
```text
true
true
true true
8
true true true
true
```

The fourth line proves that eight bytes of the file were really read — it is this reading that brings the page into the cache and `cs[0]` becomes at least one. The pages are not dirty (`cs[1] == 0`) because we only read, we did not write. In the first line flag one is refused and this shows the defensive role of the seal: code that later wants to change the access of the range stops with an error instead of silence.

---

## Reference 92 — Multi-sleep, the memory of another process and a secret file: `futex_wait_many`, `advise_process`, `mem_fd_secret`

Three tools for concurrency and memory outside the reach of the process itself.

`futex_wait_many(vals, addrs, timeout_ns)` (449 = futex_waitv) sleeps on several cells at once: `vals` and `addrs` are of the same length and the thread stays asleep as long as all cells stay equal to their expectation. The output is raw: -11 means one of the values was unequal at that moment, -110 means time ran out, -22 means malformed input, like a count of zero. This is not a sequence of `futex_wait`; the kernel keeps both addresses in one queue, so one `futex_wake` is enough to wake both.

`advise_process(pidfd, addr, len, advice)` (440 = process_madvise) gives the same advice of `advise_map` on the memory of another process, through the process descriptor (434). 20 = make cold, 21 = evict. The output is the count of covered bytes and -9 means an invalid descriptor.

`mem_fd_secret(flags)` (447 = memfd_secret) gives an anonymous file whose content never goes to the page cache or to swap. A note measured on kernel 7.0.0 of this machine: the descriptor itself and `close` work right, but writing in its mapped page gives SIGBUS.

```ghoghnoos
import gh.os_linux

unsafe:
    let cell = __buf(8)
    print(futex_wait_many([99], [__ptr(cell)], 200000000) == -11)
    print(futex_wait_many([0], [__ptr(cell)], 150000000) == -110)

    let m = mmap_anon(4096)
    __poke(m, 1)
    print(advise_process(pid_fd(getpid()), m, 4096, 21) == 4096)
    print(advise_process(9999, m, 4096, 21) == -9)

    let sfd = mem_fd_secret(0)
    print(sfd >= 0, close(sfd) == 0)
```
```text
true
true
true
true
true true
```

First line: the cell is zero and the expectation 99 — so the thread does not sleep even a moment and gets -11. The second line has the right expectation and nobody wakes it, so it sleeps 150 milliseconds and gets -110. The third line accepts evicting the page on ourselves (4096 bytes) and the fourth with descriptor 9999 does not. `pid_fd(0)` does not work here and gives -22: zero is not a process number for pidfd_open.

---

## Reference 93 — A file sandbox inside the program: `landlock_abi`, `landlock_ruleset`, `landlock_allow`, `landlock_restrict`

Landlock lets a program, before any other work, lock itself in a file cage: after that, even if an intrusion path is found, there is no access to files outside the rules. It has three steps and one version measurement.

`landlock_abi()` (444 with flag 1) gives the version of the capability on this kernel — on this machine it is 8. A positive number means it exists; zero or negative means this kernel has no Landlock and another way must be found.

`landlock_ruleset(handled)` builds the ruleset. `handled` is the access bits the set manages: 1 execute, 2 write, 4 read, 8 list reading, 16 remove directory, 32 remove file, and 64 to 4096 for making kinds. Every bit that is on and no rule has allowed, is closed after applying.

`landlock_allow(ruleset_fd, path_fd, allowed)` adds a rule "under this path"; `path_fd` is the descriptor of a folder. `landlock_restrict(ruleset_fd)` applies the set to this process and its children and has no return. On kernels 5.13 to 6.x a `no_new_privs(1)` before it is required; this kernel accepts without it, but for portability always call it.

```ghoghnoos
import gh.os_linux

unsafe:
    print(landlock_abi() >= 1)
    let inside = "/tmp/gh-landlock.txt"
    file_write(inside, "ok")
    let rs = landlock_ruleset(4 + 8)
    print(landlock_allow(rs, open_read("/tmp"), 4 + 8) == 0)
    print(landlock_restrict(rs) == 0)
    print(open_read(inside) >= 0, open_read("/etc/hostname") == -13)
```
```text
true
true
true
true true
```

The set manages only file reading and list reading (4+8) and the rule allows only under `/tmp`. After closing, the file made in `/tmp` opens but `/etc/hostname` is refused with -13 (EACCES) — the same border we wanted, now from inside the program itself. Writing and closing stems are not managed in this set and stay free; if you want them, also add bits 2 and 16 and 32 to `handled`.

---

## Reference 94 — Extended attributes with a descriptor: `fd_set_xattr`, `fd_get_xattr`, `fd_list_xattr`, `fd_del_xattr`

From Reference 90 on, each was one corner of the file; an extended attribute is the name/value pair stuck to the file itself that moves with `tar` and `cp -a`. `set_xattr`, `get_xattr`, `list_xattr` and `del_xattr` work with a path and there is also a descriptor version (190, 193, 196, 199): when the file is open, no path is read anymore, so a changed name or a changed symbolic link cannot aim at a different file.

`fd_set_xattr(fd, name, value, flags)`: flag zero replaces, 1 only if absent and 2 only if present. `fd_get_xattr(fd, name)` the value string or an empty string if absent. `fd_list_xattr(fd)` the list of names. `fd_del_xattr(fd, name)` zero means removed.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/gh-xattr-fd.txt"
    file_write(p, "x")
    let fd = open_read(p)
    print(fd_set_xattr(fd, "user.a", "1", 0) == 0)
    print(fd_get_xattr(fd, "user.a"))
    print(fd_set_xattr(fd, "user.a", "2", 1) == -17)
    print(fd_list_xattr(fd))
    print(fd_del_xattr(fd, "user.a") == 0, len(fd_list_xattr(fd)))
    close(fd)
```
```text
true
1
true
["user.a"]
true 0
```

The third line is the heart of the matter: flag 1 means "only if absent" and the attribute is already there, so the kernel gives -17 (EEXIST) — the same guard against overwriting. The fourth line shows the namespaced name (`user.`) comes back as it is, and the fifth that after removing, the list is empty.

---

## Reference 95 — Extended attributes on the link itself: `set_link_xattr`, `get_link_xattr`, `list_link_xattr`, `del_link_xattr`

`get_xattr` and its sisters follow the symbolic link: a path is given and the attribute is read from the file the link points to. Sometimes, though, the attribute belongs to the link itself — the same thing `cp -P` moves and `cp -L` goes around. The four scalar calls are for this (189, 192, 195, 198): `set_link_xattr(path, name, value, flags)`, `get_link_xattr(path, name)`, `list_link_xattr(path)` and `del_link_xattr(path, name)`. They do not follow the link, so they do not see the attribute of the target.

They also have a real border you should know: reading on the link works, but writing and removing do not — the sample below puts the attribute `user.a` on the target file and then reads the same link path with both families. The ordinary read sees the value, the link read does not; and writing on the link itself comes back with -1 (EPERM), because the kernel does not accept a `user.`-space attribute on a symbolic link.

```ghoghnoos
import gh.os_linux

unsafe:
    let tp = "/tmp/gh-lxattr-target.txt"
    let lp = "/tmp/gh-lxattr-link"
    file_write(tp, "t")
    symlink_at(tp, -100, lp)
    print(set_xattr(tp, "user.a", "1", 0) == 0)
    print(get_xattr(lp, "user.a"), get_link_xattr(lp, "user.a") == "")
    print(list_xattr(lp), list_link_xattr(lp))
    print(set_link_xattr(lp, "user.l", "9", 0) == -1, del_link_xattr(lp, "user.l") == -1)
```
```text
true
1 true
["user.a"] []
true true
```

## Reference 96 — The memory protection key: `memory_key`, `protect_key` and `free_memory_key`

The permission of a page can be changed with `mprotect`, but that work touches the page table and is an expensive breach. Modern processors have a cheaper way: every mapping can be bound to one of 16 "memory protection keys" and software with one instruction changes the access of all pages of the same key in the same thread. The kernel gives three calls for this: `memory_key(flags, rights)` (330) takes a fresh key, `protect_key(addr, size, prot, key)` (329) protects the mapping with that key and `free_memory_key(key)` (331) gives the key back.

Key zero means "no key" and any process without extra permission can take up to 15 keys. `rights` is three bits: 1 forbids writing, 2 reading and writing, 4 execution. A key outside the range of 16 gets `EINVAL` (-22) and a freed key gives the same -22 a second time, because it no longer belongs to this process.

```ghoghnoos
import gh.os_linux

unsafe:
    let k = memory_key(0, 0)
    print(k > 0, k < 16)
    let m = mmap_anon(4096)
    print(protect_key(m, 4096, 0, k) == 0)
    print(protect_key(m, 4096, 0, 16) == -22)
    print(free_memory_key(k) == 0)
    print(free_memory_key(k) == -22)
    unmap(m, 4096)
```
```text
true true
true
true
true
true
```

These keys are exactly what strict libraries use to keep sensitive data unreadable for most of the run time: the mapping is closed with a key, before every access one instruction opens the access and then it is closed again, and no system call is in between.

## Reference 97 — Several messages in one call: `recv_many`

Every `recv` brings one message; if a server has a thousand small packets in the queue, a thousand system calls are needed. The `recvmmsg` call (299) empties this queue in one go: it takes an array of memory descriptors and fills up to `count` messages. `recv_many(fd, count, size, flags)` is this and returns the list of texts.

The difference of the two socket kinds shows right here: a datagram socket keeps the border of messages, so two separate writings become two messages; a stream socket has no border and whatever is in the queue comes as one piece. An invalid descriptor or a count of zero gives an empty list.

```ghoghnoos
import gh.os_linux

unsafe:
    let d = new_socket_pair(2)
    write_all(fd_at(d, 0), "one")
    write_all(fd_at(d, 0), "two")
    let m = recv_many(fd_at(d, 1), 4, 8, 64)
    print(m.len(), m[0], m[1])
    let s = new_socket_pair(1)
    write_all(fd_at(s, 0), "one")
    write_all(fd_at(s, 0), "two")
    let q = recv_many(fd_at(s, 1), 4, 8, 64)
    print(q.len(), q[0])
    print(recv_many(0 - 1, 4, 8, 64).len(), recv_many(fd_at(d, 1), 0, 8, 64).len())
```
```text
2 one two
1 onetwo
0 0
```

## Reference 98 — The stable id of a file: `file_handle`

A path is a name and names change; the kernel keeps a stable "handle" and a mount number for every object in the filesystem. `file_handle(path, flags)` (303 = `name_to_handle_at`) reads it and gives `[handle length, kind, mount number]`: if two paths have one mount number, they are on one mounted filesystem, even if one is a symbolic link or a fresh name.

Not every filesystem gives a handle: procfs and most virtual filesystems give `EOPNOTSUPP` (-95) and a missing path `ENOENT`. In both cases an empty list is returned, which makes the test "has a handle or not" a one-liner.

```ghoghnoos
import gh.os_linux

unsafe:
    let a = file_handle("/etc/hostname", 0)
    let b = file_handle("/etc/passwd", 0)
    let c = file_handle("/tmp", 0)
    print(a.len(), a[1], a[2] == b[2], a[2] == c[2])
    print(file_handle("/nope", 0).len(), file_handle("/proc/self/status", 0).len())
```
```text
3 1 true false
0 0
```

## Reference 99 — Installing the list of stable futexes: `set_robust_list`

`robust_list_of` (274) only reads the list; its writing pair `set_robust_list(head)` (273) installs the same list for this thread. The thread library does this when making a stable lock, so that if a thread dies in the middle of work, the kernel frees its taken locks and the next thread understands a lock was left half-done.

The kernel accepts only a 24-byte structure — the head of the list, the futex offset and the waiting list, each one 64-bit pointer — and knows any other length as `EINVAL` (-22); it does not check alignment though, so a moved address is accepted too. `set_robust_list` writes the three fields in the same buffer (a self-referencing head and two zeros) and returns zero; after that `robust_list_of(0)` shows the address of that same buffer. A fresh process before this gives head zero and length 24.

Installing is not one-way — it is replaced every time — but removing it with a zero address is also `EINVAL`. So the buffer you give must live until the end of the process, because the kernel itself goes looking for it at exit.

```ghoghnoos
import gh.os_linux

unsafe:
    let head = __buf(24)
    print(set_robust_list(head), robust_list_of(0)[0] == __ptr(head))
    print(__syscall(273, __ptr(head), 8, 0, 0, 0, 0))
    print(robust_list_of(0)[1])
```
```text
0 true
-22
24
```

## Reference 100 — Waiting on several descriptors with `epoll`

A server program must not burn one thread for every descriptor. `epoll_new()` (291 = epoll_create1) makes a "waiting handler" on which descriptors are registered with `epoll_watch(ep, fd, events, data)` (233 = epoll_ctl with operation 1 = add), `epoll_edit` (operation 3 = modify) puts the fresh mask and id in place of the old one, `epoll_unwatch` (operation 2 = delete) takes the descriptor off, and `epoll_wait(ep, n, ms)` (232 = epoll_wait) waits until an event arrives or the deadline ends; zero milliseconds means ask right now and negative means forever.

The event mask is built with a sum: 1 readability (EPOLLIN) and 4 writability (EPOLLOUT), so 5 is both. The structure of each event is 16 bytes — the mask (4 bytes), four reserved bytes, then the 64-bit id you yourself gave — and the output of `epoll_wait` has two items for each event: the mask and that same id. With this id it becomes clear whose news which descriptor brings, without walking the list again.

The handler reports only events of registered descriptors and a zero mask means "keep the registration but bring no news". Editing an unregistered descriptor is `ENOENT` (-2) and an invalid handler `EBADF` (-9). This order of operations is measured: writing 2 and 3 swapped makes "delete" actually edit the registration and give a confusing error afterwards.

```ghoghnoos
import gh.os_linux

unsafe:
    let pr = new_socket_pair(1)
    let a = fd_at(pr, 0)
    let b = fd_at(pr, 1)
    let ep = epoll_new()
    print(ep >= 0, len(epoll_wait(ep, 4, 0)))
    print(epoll_watch(ep, b, 1, 77))
    write_all(a, "x")
    let got = epoll_wait(ep, 4, 0)
    print(len(got), got[0], got[1])
    print(epoll_edit(ep, b, 4, 77))
    let out = epoll_wait(ep, 4, 0)
    print(len(out), out[0], out[1])
    print(epoll_unwatch(ep, b), len(epoll_wait(ep, 4, 0)))
    print(epoll_watch(9999, b, 1, 0))
```
```text
true 0
0
2 1 77
0
2 4 77
0 0
-9
```

## Reference 101 — Copyless writing in a pipe with `vmsplice`

`splice` and `tee` move bytes between descriptors; `vmsplice_mem(fd, ptr, len, flags)` (278 = vmsplice) closes the third end — it writes from the program's own memory straight into the pipe. Unlike `write`, which copies the content into kernel memory, here the pages of the same buffer are pinned to the pipe, so the buffer must live until the other side reads. `vmsplice_text(fd, text, flags)` does the same for text and reserves a terminated copy with zero.

The flags are the flags of splice: 1 move, 2 without waiting and 4 means "I have more". The output is the count of accepted bytes, a zero length gives zero and an invalid descriptor `EBADF` (-9).

```ghoghnoos
import gh.os_linux

unsafe:
    let p = new_pipe()
    let r = fd_at(p, 0)
    let w = fd_at(p, 1)
    print(vmsplice_text(w, "abc", 0))
    print(read_all(r, 3))
    print(vmsplice_mem(9999, __ptr("xy"), 2, 0))
    print(vmsplice_mem(w, __ptr("z"), 0, 0))
    print(vmsplice_mem(w, __ptr("q"), 1, 2))
    print(read_all(r, 1))
```
```text
3
abc
-9
0
1
q
```

## Reference 102 — Scattered reading and writing: `readv_at` and `writev_at`

Sometimes the data you write is spread over several buffers — the header in one and the load in another. `writev_at(fd, at, fds, lens)` (296 = pwritev) pours them one after another into the file at place `at`, without your needing first to gather them in one big buffer; `readv_at` (295 = preadv) the other way round, reads the file and pours it piece by piece into the buffers of the list. Both give the total count of bytes and the border of the buffers is kept.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/gh-v179.txt"
    file_write(p, "")
    let f = open_rw(p)
    let b1 = __buf(4)
    let b2 = __buf(4)
    __poke(__ptr(b1), 0x61616161)
    __poke(__ptr(b2), 0x62626262)
    print(writev_at(f, 0, [__ptr(b1), __ptr(b2)], [4, 4]))
    let c1 = __buf(4)
    let c2 = __buf(4)
    print(readv_at(f, 0, [__ptr(c1), __ptr(c2)], [4, 4]))
    print(__peek32(__ptr(c1)) == 0x61616161, __peek32(__ptr(c2)) == 0x62626262)
    print(writev_at(9999, 0, [__ptr(b1)], [4]))
    close(f)
```
```text
8
8
true true
-9
```

## Reference 103 — Waiting with a set of bits: `select_ready`

`select_ready(fds, for_write, timeout_ns)` (270 = pselect6) is the old family of `select`: instead of the event list of `poll`, it puts the descriptors in a set of bits and after returning reads the ready bits. It returns the list of ready descriptors in the same order you gave them; an empty list means none of them became ready in this time. Negative `timeout_ns` means forever and zero means ask only once.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = new_pipe()
    let r = fd_at(p, 0)
    let w = fd_at(p, 1)
    write_all(w, "x")
    print(len(select_ready([r], false, 0)))
    print(len(select_ready([w], true, 0)))
    print(len(select_ready([w], false, 0)))
    print(len(select_ready([], false, -1)))
```
```text
1
1
0
0
```

## Reference 104 — File times relative to a folder: `set_file_times_at`

`set_file_times_at(dirfd, path, atime, mtime)` (261 = futimesat) sets the access and change times relative to the folder descriptor `dirfd`; `dirfd` equal to `0 - 100` is the same AT_FDCWD. Its precision is the microsecond: the time structure has two 64-bit fields (seconds and microseconds), not `timespec`; on this kernel the shape of `timespec` answers `-22`.

```ghoghnoos
import gh.os_linux

unsafe:
    let d = open_dir("/tmp")
    file_write("/tmp/gh-v181.txt", "x")
    print(set_file_times_at(d, "gh-v181.txt", 1000000000, 2000000000))
    print(file_mtime("/tmp/gh-v181.txt"))
    print(set_file_times_at(d, "gh-v181_none.txt", 5, 5) < 0)
```
```text
0
2000000000
true
```

## Reference 105 — Waiting with a signal mask: `epoll_pwait`

`epoll_pwait(ep, max_events, timeout_ms, sigmask)` (281) is the same `epoll_wait` but it applies the 8-byte signal mask `sigmask` during the wait; a signal not in the mask breaks the wait. A zero mask means the same usual behavior. The output is flat like `epoll_wait`: each event has two members (descriptor and data), so one event means a two-member list. An invalid descriptor gives `-9`.

```ghoghnoos
import gh.os_linux

unsafe:
    let ep = epoll_new()
    let p = new_pipe()
    let r = fd_at(p, 0)
    let w = fd_at(p, 1)
    epoll_watch(ep, r, 1, 0)
    print(len(epoll_pwait(ep, 4, 0, 0)))
    write_all(w, "x")
    print(len(epoll_pwait(ep, 4, 0, 0)))
    print(epoll_pwait(ep, 4, 0, 0))
    let b = __buf(64)
    print(__syscall(281, 9999, __ptr(b), 4, 0, 0, 8))
```
```text
0
2
[1, 0]
-9
```

## Reference 106 — Moving the futex waiters: `futex_requeue`

`futex_requeue(addr, wake_n, move_n, addr2)` (202 with job 3) moves the waiters of one address: the first `wake_n` wake and the next `move_n` go to the queue of `addr2`. With `wake_n` zero nobody wakes and only the move happens. This is the work of the pattern "hand the lock to another". The output is the count of moved ones; an invalid address gives `-14`.

```ghoghnoos
import gh.os_linux

unsafe:
    let sh = __syscall(9, 0, 4096, 3, 33, 0 - 1, 0)
    let kid = fork_child()
    if kid == 0:
        __poke32(sh, 1)
        futex_wait(sh + 4, 0, 0)
        __poke32(sh + 12, 1)
        exit_now(0)
    var i = 0
    while __peek32(sh) == 0 and i < 100000000:
        i = i + 1
    var moved = 0
    var j = 0
    while moved == 0 and j < 100000000:
        moved = futex_requeue(sh + 4, 0, 1, sh + 8)
        j = j + 1
    print(moved)
    print(futex_wake(sh + 8, 1))
    wait_child(kid)
    print(__peek32(sh + 12))
    print(futex_requeue(sh + 4, 0, 1, sh + 8))
    print(futex_requeue(0, 0, 1, sh + 8) == -14)
```
```text
1
1
1
0
true
```

## Reference 107 — Separating part of the process state: `unshare_parts`

`unshare_parts(flags)` (272) separates part of the state shared with the father so a change in that part reaches only this process. The flags are the same `CLONE_*`: `1024` the descriptor table (CLONE_FILES), `512` filesystem information (CLONE_FS) and `2048` semundo semantics (CLONE_SYSVSEM). A namespace (`131072` = CLONE_NEWNS) without administrative access gives `-1` and a zero flag separates nothing.

```ghoghnoos
import gh.os_linux

unsafe:
    print(unshare_parts(1024))
    print(unshare_parts(512))
    print(unshare_parts(2048))
    print(unshare_parts(131072))
    print(unshare_parts(0))
```
```text
0
0
0
-1
0
```

## Reference 108 — A fresh sample of the mount tree: `open_tree`

`open_tree(path)` (428) gives a fresh descriptor to the mount tree of `path`; it works like `openat` but is bound to the mount itself and can later be moved with `move_mount`. A missing path gives `-2` (ENOENT).

```ghoghnoos
import gh.os_linux

unsafe:
    let t = open_tree("/tmp")
    print(t >= 3)
    print(close(t))
    print(open_tree("/no/such/tree") == -2)
```
```text
true
0
true
```

## Reference 109 — Opening with a path-resolution restriction: `open_resolved`

`open_resolved(path, flags, mode, resolve)` (437 = openat2) is the same opening of a file but the `resolve` field in the 24-byte `open_how` structure binds the way of following the path: `4` = RESOLVE_NO_SYMLINKS means no symbolic link in the path may be followed (a link gives `-40` = ELOOP), `2` = RESOLVE_NO_XDEV, `8` = RESOLVE_NO_MAGICLINKS and `10` = RESOLVE_BENEATH. A missing path gives `-2`.

```ghoghnoos
import gh.os_linux

unsafe:
    let p = "/tmp/gh-v187-link-" + str(getpid())
    del_file(p)
    symlink_at("/tmp", 0 - 100, p)
    print(open_resolved(p, 65536, 0, 4))
    print(open_resolved(p, 65536, 0, 0) >= 3)
    print(open_resolved("/no/such", 0, 0, 0))
    del_file(p)
```
```text
-40
true
-2
```

## Reference 110 — A memory barrier in threads: `membarrier_cmd`

`membarrier_cmd(op)` (324) puts a memory barrier in all threads of the process. Job `0` is a query and returns the mask of supported jobs (`1023` on this kernel, whose odd bit means the fast private barrier is supported); job `1` is the barrier itself and gives `0`; a missing job is `-22` (EINVAL).

```ghoghnoos
import gh.os_linux

unsafe:
    let mb = membarrier_cmd(0)
    print(mb > 0, mb % 2 == 1)
    print(membarrier_cmd(1))
    print(membarrier_cmd(34))
```
```text
true true
0
-22
```

## Reference 111 — Reading without waiting: `read_nowait_at`

`read_nowait_at(fd, size, at)` (327 = preadv2 with flag 8 = RWF_NOWAIT) reads only data ready in the page cache; if not, instead of waiting for the disk it gives `-11` (EAGAIN). On a regular file freshly written it gives the same ordinary reading, an invalid descriptor is `-9` and an unsupported flag on particular files `-95` (EOPNOTSUPP).

```ghoghnoos
import gh.os_linux

unsafe:
    file_write("/tmp/gh-v188.txt", "hello")
    let f = open_read("/tmp/gh-v188.txt")
    print(read_nowait_at(f, 5, 0))
    print(read_nowait_at(9999, 5, 0))
    close(f)
    del_file("/tmp/gh-v188.txt")
```
```text
5
-9
```

## Reference 112 — Executing from a descriptor: `exec_at`

`exec_at(dirfd, path, args, flags)` (322 = execveat) you give the start of the path yourself: with flag 4096 (AT_EMPTY_PATH) the very open file of `dirfd` is executed and `path` is ignored; without the flag, `path` is searched relative to the same descriptor. `args` is the same full arguments and the zeroth element becomes the program name. Like `exec_now` it never returns on success, so it is called inside a child; an invalid descriptor only returns a negative number.

```ghoghnoos
import gh.os_linux

unsafe:
    let f = open_read("/bin/sh")
    let c = fork_child()
    if c == 0:
        exec_at(f, "", ["sh", "-c", "printf ok > /tmp/gh-v189.txt"], 4096)
        exit_now(127)
    print(wait_child(c)[0])
    close(f)
    print(file_text("/tmp/gh-v189.txt"))
    del_file("/tmp/gh-v189.txt")
    print(exec_at(-1, "", ["x"], 4096) < 0)
```
```text
0
ok
true
```

## Reference 113 — A thread, time and the end of the group: `thread_signal` and `epoch_now` and `exit_group_now`

Three short calls, each filling a specific empty place. `thread_signal(tid, sig)` (200 = tkill) sends the signal with the thread's own id and the kernel finds the group; number zero checks the existence of the thread and a missing thread gives -3. `epoch_now()` (201 = time) gives the seconds passed since 1970 without a buffer — the simplest wall clock that jumps back and forth. `exit_group_now(code)` (231 = exit_group) closes all threads of the process at once with one code; `exit_now` only takes this thread.

```ghoghnoos
import gh.os_linux

unsafe:
    print(thread_signal(getpid(), 0))
    print(thread_signal(999999, 0) < 0)
    print(epoch_now() > 1577836800)
    let c = fork_child()
    if c == 0:
        exit_group_now(7)
        exit_now(9)
    print(wait_child(c)[0])
```
```text
0
true
true
7
```

## Reference 114 — A fresh session: `new_session`

`new_session()` (112 = setsid) makes the process the leader of its own fresh session and group and cuts the controlling terminal, so closing the terminal does not kill the daemon. The session id equals the id of the process itself. An existing group leader cannot make a session and gets -1 (EPERM); so its right place is a fresh child of `fork_child`.

```ghoghnoos
import gh.os_linux

unsafe:
    print(set_proc_group(0, 0))
    print(new_session() < 0)
    let c = fork_child()
    if c == 0:
        if new_session() == getpid():
            exit_now(0)
        exit_now(1)
    print(wait_child(c)[0])
```
```text
0
true
0
```

## Reference 115 — The NUMA memory policy: `memory_policy` and `memory_nodes` and `set_memory_policy`

On a multi-node system, the kernel can decide from which nodes the memory of a process comes. `memory_policy()` (239 = get_mempolicy with flag zero) gives the current mode: 0 default, 1 preference of one node, 2 interleaved. `memory_nodes()` (the same 239 with flag 4 = MPOL_F_MEMS_ALLOWED) gives the bitmask of allowed nodes; on a single-node system its value is 1. `set_memory_policy(mode, flags)` (238 = set_mempolicy) changes the mode and because it gives no node mask, masked modes like bind are refused with -22 (EINVAL).

```ghoghnoos
import gh.os_linux

unsafe:
    print(set_memory_policy(0, 0))
    print(memory_policy())
    print(memory_nodes() % 2)
    print(set_memory_policy(99, 0) < 0)
    print(set_memory_policy(2, 0) < 0)
```
```text
0
0
1
true
true
```

## Reference 116 — Binding one memory range to a NUMA policy: `bind_range`

`bind_range(addr, size, mode, flags)` (237 = mbind) does the same work `set_memory_policy` did for the whole process, but only for one range. `addr` must be page-aligned; a misaligned range gets -22 (EINVAL). With mode zero the previous constraint on the same range is lifted and with mode 1 the local node is preferred, because no node mask is given; masked modes like bind and an unknown mode get -22.

```ghoghnoos
import gh.os_linux

unsafe:
    let a = __syscall(9, 0, 4096, 3, 34, 0 - 1, 0)
    print(bind_range(a, 4096, 0, 0))
    print(bind_range(a + 1, 4096, 0, 0) < 0)
    print(bind_range(a, 4096, 99, 0) < 0)
    print(bind_range(a, 4096, 1, 0))
```
```text
0
true
true
0
```

## Reference 117 — Reading the security state: `seccomp_mode` and `no_new_privs_on` and `capability_allowed`

Four security questions whose answers are read without any permission. `seccomp_mode()` (157 = prctl with job 21) gives the seccomp mode: 0 off, 1 strict, 2 filter. `no_new_privs_on()` (job 39) reads the same constraint `no_new_privs()` set. `capability_allowed(cap)` (job 23) says whether the capability is in the bounding set of the process; an invalid number like 63 gets the answer `false`. `child_subreaper()` (job 37) and `mem_deny_write_exec()` (job 66) are two less-used constraints. None of them change the state.

```ghoghnoos
import gh.os_linux

unsafe:
    print(seccomp_mode() >= 0)
    print(no_new_privs())
    print(no_new_privs_on())
    print(capability_allowed(63))
    print(child_subreaper() == true or child_subreaper() == false)
    print(mem_deny_write_exec() >= 0)
```
```text
true
0
true
false
true
true
```

## Reference 118 — The irreversible constraints: `set_child_subreaper` and `set_mem_deny_write_exec`

Two constraints for which the kernel only accepts turning on and there is no taking off, so both are tested in a child. `set_child_subreaper(on)` (job 36 of prctl) makes the process a subreaper: from now on its children's children that become orphans come to it, not to init. Any nonzero value turns it on and the kernel does not keep the exact value; reading it is with `child_subreaper()` (job 37). `set_mem_deny_write_exec(flags)` (job 65) sets the MDWE constraint: from then on no page that is at once writable and executable is given; it is accepted only once with value 1, calling it again or removing it gets -1, and reading it is with `mem_deny_write_exec()` (job 66).

```ghoghnoos
import gh.os_linux

unsafe:
    let sc = fork_child()
    if sc == 0:
        if set_child_subreaper(1) != 0:
            exit_now(1)
        if child_subreaper() == false:
            exit_now(2)
        exit_now(0)
    print(wait_child(sc)[0])
    let sd = fork_child()
    if sd == 0:
        if set_mem_deny_write_exec(1) != 0:
            exit_now(5)
        if mem_deny_write_exec() != 1:
            exit_now(6)
        exit_now(0)
    print(wait_child(sd)[0])
```
```text
0
0
```

## Reference 119 — Timing, transparent huge pages and the thread address

Three more jobs of `prctl`, all three measured in a test, not assumed from documentation. `timing_mode()` (job 29) always gives zero and `set_timing(mode)` (job 30) keeps no constraint on this kernel: it accepts any value, returns the odd value `50000` instead of zero and reading after it is again zero. `thp_disabled()` (job 42) says whether transparent huge pages are off for this process and `set_thp_disabled(off)` (job 41) with 1 turns them off and with 0 on again — unlike the write-no-execute constraint, this one can be taken back. `tid_address()` (job 40) gives the address of `clear_child_tid` of the thread in a one-member list; the kernel writes it into the buffer of the second argument and a zero address gets `EFAULT`, and the main thread, because it was not made with the system thread library, has the value zero — so an empty list means error and `[0]` means this thread has no such address set.

```ghoghnoos
import gh.os_linux

unsafe:
    print(len(tid_address()))
    print(tid_address()[0])
    print(timing_mode())
    print(set_timing(1))
    print(timing_mode())
    print(thp_disabled())
    print(set_thp_disabled(1))
    print(thp_disabled())
    print(set_thp_disabled(0))
    print(thp_disabled())
```
```text
1
0
0
50000
0
false
0
true
0
false
```

## Reference 120 — The Landlock path-rule helper: `landlock_allow_path`

The three steps of opening a folder with O_PATH, adding the under-path rule and closing the descriptor, in one call: `landlock_allow_path(ruleset_fd, allowed, path)` is the equivalent of `openat` with flag 65536, `landlock_allow(fd, dir, allowed)` and `close(dir)`, and zero means the rule was added. A missing path or an invalid set descriptor gives a negative. The applied constraint has no return, so its real test is in a child: reading `/etc/hostname` after the constraint gets -13 (EACCES) but reading `/tmp`, for which we set an allow rule, stays in its place.

```ghoghnoos
import gh.os_linux

unsafe:
    print(landlock_abi() >= 1)
    print(landlock_allow_path(-1, 4, "/tmp") < 0)
    print(landlock_allow_path(-1, 4, "/نبود") < 0)
    let lc = fork_child()
    if lc == 0:
        let rs = landlock_ruleset(4)
        if rs < 0:
            exit_now(3)
        if landlock_allow_path(rs, 4, "/tmp") != 0:
            exit_now(4)
        if landlock_restrict(rs) != 0:
            exit_now(5)
        if __syscall(257, -100, __ptr(cstr("/etc/hostname")), 0, 0, 0, 0) >= 0:
            exit_now(6)
        if __syscall(257, -100, __ptr(cstr("/tmp")), 0, 0, 0, 0) < 0:
            exit_now(7)
        exit_now(0)
    print(wait_child(lc)[0])
```
```text
true
true
true
0
```

## Reference 121 — Kernel asynchronous I/O: `aio_setup` and `aio_read` and `aio_destroy`

An asynchronous I/O context (AIO) hands over a job and brings the result later, without the thread waiting. `aio_setup(max_events)` (206) makes a context and gives an id that differs in every run; zero means error (zero's event is `22-`). `aio_read(ctx, fd, offset, nbytes)` (209 + 208 with a 5-second deadline) hands over one reading iocb and gives the count of bytes read; not sent is `1-` and not finished in the deadline `2-`. `aio_ready_events(ctx)` (208 without waiting) is the count of finished jobs in the queue. `aio_destroy(ctx)` (207) frees the context; a second time it gets `22-` and reading on a freed context `1-`.

```ghoghnoos
import gh.os_linux

unsafe:
    let ac = aio_setup(32)
    print(ac > 0)
    let afd = __syscall(257, -100, __ptr(cstr("/etc/passwd")), 0, 0, 0, 0)
    print(aio_read(ac, afd, 0, 32))
    print(aio_ready_events(ac))
    print(aio_destroy(ac))
    print(aio_destroy(ac))
    print(aio_setup(0))
    print(aio_read(ac, afd, 0, 32))
```
```text
true
32
0
0
-22
0
-1
```

## Reference 122 — Cancelling an asynchronous job and its error edges: `aio_cancel`

The AIO loop is closed with a full cancel: `aio_cancel(ctx, iocb)` (210) tries to pick off a job not yet finished. Measured on this kernel: an iocb not sent through the kernel — even on a live context — gives `22-` (EINVAL), because the kernel knows only a job it itself has in its queue. With this function, the error edges of asynchronous reading are complete too: an offset beyond the file gives zero (end of file), an invalid descriptor `1-`, and reading on a freed context `1-`.

```ghoghnoos
import gh.os_linux

unsafe:
    let bc = aio_setup(32)
    let bfd = __syscall(257, -100, __ptr(cstr("/etc/passwd")), 0, 0, 0, 0)
    let biocb = __buf(64)
    __poke(__ptr(biocb), 0)
    __poke(__ptr(biocb) + 8, 0)
    __poke(__ptr(biocb) + 16, bfd * 4294967296)
    print(aio_cancel(bc, __ptr(biocb)))
    print(aio_read(bc, bfd, 0, 32))
    print(aio_read(bc, bfd, 999999, 32))
    print(aio_read(bc, 9999, 0, 32))
    print(aio_destroy(bc))
    print(aio_read(bc, bfd, 0, 32))
```
```text
-22
32
0
-1
0
-1
```

## Reference 123 — An io_uring queue with a polling thread: `uring_poll_setup`

In the usual mode, the software starts the queue itself with `io_uring_enter`; with flag 16 (`IORING_SETUP_SQPOLL`) the kernel makes a thread of its own that pulls the queue without pause and no enter call is needed anymore. `uring_poll_setup(entries)` (425) makes such a queue. Measured on this kernel: the queue is made and its `close` gives zero; but until the descriptor is closed, the program stays hanging at the end because the kernel thread is still alive — so closing the queue is part of the work with this mode, not optional cleanup. A zero input gives `22-`.

```ghoghnoos
import gh.os_linux

unsafe:
    let uc = uring_poll_setup(8)
    print(uc > 0)
    print(close(uc))
    print(uring_poll_setup(0))
```
```text
true
0
-22
```

## Reference 124 — Order and uniqueness with your own comparison: `sort_by`, `dedup`, `min_by` and `max_by`

`xs.sorted()`, which you saw in step 31, works only for lists of `Int`, `Float` and `Str` and always ascending. For everything else — structs, several keys, descending — we have four functions of `gh.lists` where you give the comparison yourself: `sort_by(xs, less)`, `dedup(xs)`, `min_by(xs, less)` and `max_by(xs, less)`. The value `less(a, b)` means "a comes before b". None of them touch the input list and all return a fresh list or value.

`sort_by` is stable: members with equal keys keep their original order. `dedup` keeps the first appearance of every value and takes off later repeats, so the list does not need to be sorted beforehand. `min_by` and `max_by` give an `Option` value and on ties the first minimum/maximum; an empty list gives `None`.

A language note seen in this same measurement: the parameter type `T` does not come out from an empty list alone. The type of an empty list comes from the annotation or from the expected result type — `let empty: [Int] = []` or `let e: [Int] = empty()` (Reference 363) — but `sort_ord([])` is still ambiguous and the list must be typed.

```ghoghnoos
import gh.lists

print(sort_by([3, 1, 2], (a, b) => a < b))
print(sort_by([3, 1, 2], (a, b) => a > b))
print(sort_by([(2, "b"), (1, "a")], (p, q) => p.0 < q.0))
print(dedup([1, 2, 1, 3, 2]))
print(min_by([4, 2, 7], (a, b) => a < b), max_by([4, 2, 7], (a, b) => a < b))
let empty: [Int] = []
print(min_by(empty, (a, b) => a < b))
```
```text
[1, 2, 3]
[3, 2, 1]
[(1, "a"), (2, "b")]
[1, 2, 3]
Some(2) Some(7)
None
```

## Reference 125 — New shapes for a list: `zip_all`, `chunk_all`, `flat_map` and `count_if`

Four more functions of `gh.lists` turn work that used to be written every time with a loop and `push` into one sentence. `zip_all(xs, ys)` pairs two lists up to the shorter one and gives a list of tuples; a length difference is not an error, extra members are set aside. `chunk_all(xs, n)` breaks the list into pieces of `n` members and the last piece stays shorter; if `n` is less than 1 an empty list is returned, not an endless loop. `flat_map(xs, f)` turns each member into a list and spreads them all in one list. `count_if(xs, f)` counts how many members meet the condition.

Because `sort_by` and `chunk_all` both give a fresh list, putting them one after the other spoils nothing: sort, then chunk.

```ghoghnoos
import gh.lists

print(zip_all([1, 2, 3], ["a", "b"]))
print(chunk_all([1, 2, 3, 4, 5], 2))
print(chunk_all([1, 2], 0))
print(flat_map([1, 2], (n) => [n, n]))
print(count_if([1, 2, 3, 4], (n) => n % 2 == 0))
print(chunk_all(sort_by([5, 3, 9, 1], (a, b) => a < b), 3))
```
```text
[(1, "a"), (2, "b")]
[[1, 2], [3, 4], [5]]
[]
[1, 1, 2, 2]
2
[[1, 3, 5], [9]]
```

## Reference 126 — Percent-encoding an address: `url_encode` and `url_decode`

Whenever you put something inside an address — the value of a query parameter, a user name, the path of a file on a server — characters like space, `/`, `?`, `&` and `=` change the meaning of the address and Persian text must be percent-encoded byte by byte. `gh.web` has two functions for this: `url_encode(s)` turns every byte other than `A-Z a-z 0-9 - _ . ~` into uppercase `%XX`, and `url_decode(s)` brings it back and turns a multi-byte UTF-8 sequence into one character again. So `url_decode(url_encode(s))` is the same `s` for every valid text.

Two rules seen in the measurement and not by chance: `url_decode` does not take the `+` sign as a space (this is the rule of web forms, not addresses; if you want it, turn `+` into space yourself) and an invalid `%XX` stays untouched so damaged data is not changed silently — `%zz` stays `%zz` and `%4`, which is one digit short, too.

```ghoghnoos
import gh.web

print(url_encode("a b/آ"))
print(url_decode("a%20b%2F%D8%A2"))
print(url_encode("Aa0-_.~"))
print(url_encode("?&=#"))
print(url_decode("100%"), url_decode("%zz"), url_decode("a+b"))
print(url_encode("é"), url_decode("%C3%A9"))
let s = "کلید=مقدار و فاصله"
print(url_decode(url_encode(s)) == s)
```
```text
a%20b%2F%D8%A2
a b/آ
Aa0-_.~
%3F%26%3D%23
100% %zz a+b
%C3%A9 é
true
```

## Reference 127 — Descriptive statistics on a float list: `mean`, `variance`, `stddev` and `median`

Four functions of `gh.math` are what is needed for reading a numeric column. `sum_f(xs)` adds up, `mean(xs)` gives the arithmetic mean, `variance(xs)` and `stddev(xs)` the variance and standard deviation of the **population** (dividing by `n`, not `n-1`), and `median(xs)` the median. `median` sorts the list itself and does not touch the input list.

For an empty list none of them give zero: `mean`, `variance`, `stddev` and `median` give `None` so "I have no data" is not confused with "the value is zero"; only `sum_f([])`, which is a sum, gives `0.0`. For an even count, the median is the mean of the two middle values and for an odd count the middle one itself.

```ghoghnoos
import gh.math

print(mean([1.0, 2.0, 3.0]))
print(sum_f([1.5, 2.5]), sum_f([]))
print(mean([]))
print(variance([2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]))
print(stddev([2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]))
print(median([4.0, 1.0, 3.0]), median([4.0, 1.0, 3.0, 2.0]))
let xs = [3.0, 1.0, 2.0]
print(median(xs), xs)
```
```text
Some(2.0)
4.0 0.0
None
Some(4.0)
Some(2.0)
Some(3.0) Some(2.5)
Some(2.0) [3.0, 1.0, 2.0]
```

## Reference 128 — Writing JSON: `json_write` and its constructors

`gh.json` has only read so far; now its opposite exists too. `json_write(j)` turns a `Json` value into compact text without spaces and `json_string`, `json_number`, `json_boolean`, `json_array` and `json_object(keys, items)` make a `Json` value from scratch — for an API reply or writing settings, without joining strings by hand and forgetting to escape `"` and `\`.

Three things that became clear in the measurement: numbers are written in the language's float form, so the number `2` read with `json_parse` comes out as `2.0` (both are valid JSON and equal in value); `json_write(json_parse(t))` gives the same `t` for valid compact text; and the key order is the same order you gave in `json_object`. Persian strings and control characters are escaped by the same rule of `json_quote`.

```ghoghnoos
import gh.json

print(json_write(json_object(["a", "b"], [json_number(1.0), json_string("m")])))
print(json_write(json_array([json_boolean(true), json_boolean(false)])))
print(json_write(json_array([])), json_write(json_object([], [])))
match json_parse("{\"n\":2.0,\"s\":\"x\"}"):
    Some(rt):
        print(json_write(rt))
    None:
        print("bad")
```
```text
{"a":1.0,"b":"m"}
[true,false]
[] {}
{"n":2.0,"s":"x"}
```

## Reference 129 — Recursive walking of a folder: `walk_paths`

`list_dir` sees only one folder and returns folders with `/` at the end; for "all files of this tree" you had to build a queue and stack yourself. `walk_paths(root)` in `gh.fs` does this work: it returns the relative path of all files under `root`, recursively and **sorted**, and does not put folders in the list. Paths are relative to `root`, so moving the tree changes nothing in the output.

Three conventions: a missing root gives an empty list (not an error), hidden entries (a name starting with a dot) are set aside like `list_dir`, and the order is always alphabetical so the program output stays the same from run to run.

```ghoghnoos
import gh.fs

let base = "/tmp/gh-walk-sample"
make_dir(base)
make_dir(base + "/a")
make_dir(base + "/a/b")
unsafe:
    write(base + "/top.txt", "t")
    write(base + "/a/x.txt", "x")
    write(base + "/a/b/deep.txt", "d")
let ws = walk_paths(base)
print(ws.len())
for p in ws:
    print(p)
print(walk_paths("/tmp/gh-walk-missing").len())
```
```text
3
a/b/deep.txt
a/x.txt
top.txt
0
```

## Reference 130 — Slicing and searching a list: `partition`, `windows`, `positions` and `sum_by`

Four jobs that used to be written by hand every time are now in `gh.lists`. `filter` gives only one side; `partition(xs, f)` gives both sides at once in one walk: a tuple whose first member is the matching ones and second the rest, both in the original order. `windows(xs, n)` gives sliding windows of size `n` — `windows([1, 2, 3], 2)` becomes `[[1, 2], [2, 3]]` — and for `n` less than 1 or greater than the list length, an empty list. `positions(xs, f)` gives the index instead of the value itself and `sum_by(xs, f)` the sum of `f` over each member; `sum_by` of an empty list is 0, not `None`, because it is a sum.

The tuple of `partition` can be destructured directly: `let (yes, no) = partition(...)`. A note that came up while writing it: `windows` on a list shorter than the window must give empty and not a partial window, or else its consumer thinks the data is complete.

```ghoghnoos
import gh.lists

print(partition([1, 2, 3, 4], (n) => n % 2 == 0))
let (yes, no) = partition(["a", "b", "c"], (s) => s == "b")
print(yes, no)
print(windows([1, 2, 3], 2))
print(windows([1, 2], 3), windows([1, 2, 3], 0))
print(positions(["a", "b", "a"], (s) => s == "a"))
let empty: [Int] = []
print(sum_by([1, 2, 3], (n) => n * n), sum_by(empty, (n) => n))
```
```text
([2, 4], [1, 3])
["b"] ["a", "c"]
[[1, 2], [2, 3]]
[] []
[0, 2]
14 0
```

## Reference 131 — base64: `base64_encode` and `base64_decode`

base64 turns three bytes into four characters and because its 64-character alphabet is all printable, binary data can pass through text that accepts only text characters: the PEM body in a certificate, the Authorization value in HTTP, the payload section in JWT. Both functions are in `gh.crypto` and work with bytes, not text — the input is an `[Int]` vector of bytes and the decoding output is the same, because the result of decoding is not always text and must not pretend to be a valid `Str`. If the decoded bytes are UTF-8 text, `bytes_from(...)` returns them as `Str`.

`base64_encode` gives the standard alphabet of RFC 4648 (`A-Z a-z 0-9 + /`) and the `=` suffix and the output length is always a multiple of four; an empty list gives the empty string. `base64_decode` is tolerant, as much as PEM needs: it skips characters outside the alphabet — line breaks, spaces and `=` — and goes on, so a body broken into lines of 64 characters gives the same result as the same single-line body.

Its history is that `x509` had a private version of this same decoder for reading system certificates; now that version is taken off and `x509` uses this shared function, so a bug in interpreting outside data does not exist in two places.

```ghoghnoos
import gh.crypto

print(base64_encode([102, 111, 111, 98, 97, 114]))
print(base64_encode([0, 255, 1, 2]))
print(base64_decode("Zm9vYmFy"))
print(base64_decode("Zm9v\nYmFy"))
print(base64_decode("Zg=="))
```
```text
Zm9vYmFy
AP8BAg==
[102, 111, 111, 98, 97, 114]
[102, 111, 111, 98, 97, 114]
[102]
```

## Reference 132 — hex: `hex_encode` and `hex_decode`

Hashes, raw keys, file ids and certificate fingerprints are all written as bytes but come as hex in text; so the byte↔hex round trip is among the basics of the work. `hex_encode` turns each byte into two lowercase digits (`0-9 a-f`) and `hex_decode` brings it back. Both are in `gh.crypto` next to base64 and work with `[Int]` of bytes, not with `Str`.

An important difference from the internal decoder: `hex_decode` is strict and gives `Option[[Int]]`. A valid input is `Some` of the bytes — uppercase and lowercase are both accepted — and anything else `None`: odd length, a character outside `0-9a-f`, and even one space or line break in between. Inside `gh.crypto` itself there is a tolerant `unhex` that skips space and line breaks of a PEM body; that one is for data we already know is hex, but the public function must be able to say "this is not hex", or else the difference between "no bytes" and "damaged input" is lost and the error surfaces later and elsewhere.

```ghoghnoos
import gh.crypto

print(hex_encode([0, 15, 255]))
print(hex_encode([222, 173, 190, 239]))
match hex_decode("DEADBEEF"):
    Some(bs):
        print("ok", bs)
    None:
        print("bad")
match hex_decode("abc"):
    Some(bs):
        print("ok", bs)
    None:
        print("bad")
```
```text
000fff
deadbeef
ok [222, 173, 190, 239]
bad
```

## Reference 133 — Rotation, interleaving and separator: `rotate`, `interleave` and `intersperse`

Three frequent jobs that were written from scratch every time with `for` and `push`. `rotate(xs, k)` rotates the list: positive `k` to the left, negative to the right, and any value sits on the length — `rotate(xs, 6)` on four members is the same as `rotate(xs, 2)`, because `%` is taken and a negative remainder is moved once toward positive. An empty list stays empty. This function has a simple implementation: element `i` of the list goes to place `(i + k) % n`, so the move happens in place and no element falls out.

`interleave(xs, ys)` puts one of this and one of that. Its difference from `zip_all` is right here: `zip_all` stops when the shorter one ends, `interleave` appends the rest of the longer — `interleave(["a"], ["x", "y", "z"])` becomes `["a", "x", "y", "z"]`. `intersperse(xs, sep)` puts the separator only between members, not before or after them; for an empty or single-member list, the separator comes nowhere.

```ghoghnoos
import gh.lists

print(rotate([1, 2, 3, 4], 1))
print(rotate([1, 2, 3, 4], -1))
print(rotate([1, 2, 3, 4], 6))
print(interleave([1, 2, 3], [7, 8]))
print(interleave(["a"], ["x", "y", "z"]))
print(intersperse([1, 2, 3], 0))
print(intersperse(["a"], "-"))
```
```text
[2, 3, 4, 1]
[4, 1, 2, 3]
[3, 4, 1, 2]
[1, 7, 2, 8, 3]
["a", "x", "y", "z"]
[1, 0, 2, 0, 3]
["a"]
```

## Reference 134 — Bits as a number: `bit_len`, `is_pow2` and `next_pow2`

Before this, `popcount`, `lowbit` and `highbit` were in the language itself and were not enough: every time code needed to know "how many bits are enough for this number" or "what should the next power-of-two size be", the same three lines were written again. `bit_len(n)` is the number of bits needed to write `n`: zero for 0, 8 for 255, 9 for 256 and 64 for any negative number — because in two's-complement representation the sign bit counts too. It sits on `highbit`, which gives one value on both engines and every architecture.

`is_pow2(n)` counts only 1 and up as a power of two; not 0 and not negatives, because being a power of two is not a property of signed values. `next_pow2(n)` is the smallest power of two greater than or equal to `n` and for every `n` less than 2 gives 1; this is what hash table and buffer sizes are rounded with. It also has a real edge: the largest power of two that fits in `Int` is 2^62, so for a number larger than that it returns 0 — 0 is never a power of two, so "does not fit" is not confused with "rounded to 0".

```ghoghnoos
import gh.math

print(bit_len(255))
print(bit_len(-1))
print(is_pow2(64), is_pow2(48))
print(next_pow2(1000))
print(next_pow2(4611686018427387905))
```
```text
8
64
true false
1024
0
```

## Reference 135 — Flattening, cutting by condition, finding and sorting: `flatten`, `take_while`, `drop_while`, `find_first`, `index_of_last`, `sort_int`

Six jobs that used to be done each time with handwritten `for`. `flatten(xss)` brings a list of lists down one level and keeps the inner order of each list and the order of the lists themselves; an empty list and a list of empty lists both give empty. `take_while(xs, f)` and `drop_while(xs, f)` are a pair: the first takes until the first member that does not meet the condition and stops right there, the second throws away that same part and keeps the rest — even members that meet the condition later. Their difference from `keep_if` is this "stopping": `keep_if` walks the whole list.

`find_first(xs, f)` gives the first matching member and `None` if none — not zero and not the empty string, because "absent" is not the same as "the value zero". `index_of_last(xs, x)` is the pair of `index_of`: the index of the last appearance, and `None` if none. `sort_int(xs)` is ascending sorting of integers and the short form of `sort_by(xs, (a, b) => a < b)`; its name is explicit because the generic type `T` in this language has no ordering and `sort` without a comparator has no meaning. `sort_int` is stable (two 5s do not swap places), because `sort_by` is insertion and stable.

```ghoghnoos
import gh.lists

print(flatten([[1, 2], [3]]))
print(take_while([2, 4, 5, 6], (n) => n % 2 == 0))
print(drop_while([2, 4, 5, 6], (n) => n % 2 == 0))
print(find_first([3, 8, 5], (n) => n > 4))
print(index_of_last(["a", "b", "a"], "a"))
print(sort_int([3, 1, 2]))
```
```text
[1, 2, 3]
[2, 4]
[5, 6]
Some(8)
Some(2)
[1, 2, 3]
```

## Reference 136 — Five text jobs in `gh.strings`: padding, cutting with "…", counting and blankness

`Str` in the language itself has `len`, `substr`, `char_at` and `find`, but what is needed for building tables and messages was missing: padding to a given width, cutting with three dots, counting repeats and asking "is this input empty?". `gh.strings` is those, and all of them work by character, not by byte — the language's `len` and `substr` are character-based and this is why "سلام" counts as four units, not eight; if it were byte-based, cutting Persian text would fall in the middle of a two-byte character and damaged text would come out.

`pad_left(s, width, fill)` and `pad_right` pad up to width `width` and if the text is longer than the width they do not touch it — the width is a minimum, not a cut. `fill` must be one character; the empty string becomes a space. `truncate(s, n)` gives at most `n` characters and if it cuts, the last character is "…", so the result length is still `n` and does not wobble in a table column. `count_of(s, sub)` counts non-overlapping repeats: in `"aaaa"` the string `"aa"` comes twice, not three times, and the empty substring is zero, not infinity. `is_blank(s)` counts empty or only space/tab/line break as "blank" and is for input validation, not `len(s) == 0`.

```ghoghnoos
import gh.strings

print("[" + pad_left("۱۲۳", 6, " ") + "]")
print("[" + pad_right("ab", 5, ".") + "]")
print(truncate("سلام دنیا", 6))
print(count_of("a-b-c", "-"))
print(is_blank("   "), is_blank(" x "))
```
```text
[   ۱۲۳]
[ab...]
سلام …
2
true false
```

## Reference 137 — Replacing with a pattern: `regex_replace`

`regex_find` gave the first match and `regex_spans` the place of all matches. What is needed for cleaning and shaping text is replacement: wherever the text matches the pattern it is replaced with another string. `regex_replace(pattern, text, repl)` does this job and walks all non-overlapping matches, not only the first.

Three behaviors you should know:

- **Without a match the text comes back untouched** — the same `text`, not the empty string and not an error. So it can be called on any input without asking.
- **An empty `repl` means delete**: `regex_replace("-", "a-b", "")` becomes `"ab"`. The replacement is plain text, not a pattern: `$1` and `\1` have no meaning and are printed as you wrote them.
- **An invalid pattern** (like `(`) gives no match, so the text stays untouched; call `regex_valid` separately if you need to.

The calculation is by character index, like the rest of `gh.regex`, so Persian text stays sound. The two anchor patterns `^` and `$` each give an empty match too, and these are the way to add a prefix and suffix with one call.

```ghoghnoos
import gh.regex

print(regex_replace("-", "a-b-c", "#"))
print(regex_replace("[0-9]+", "a1b22c333", "*"))
print(regex_replace("-", "abc", "#"))
print(regex_replace("^", "ab", ">") + " / " + regex_replace("$", "ab", "<"))
print(regex_replace("دنیا", "درود دنیا، درود", "جهان"))
print(regex_replace("(", "a(b", "!"))
```
```text
a#b#c
a*b*c*
abc
>ab / ab<
درود جهان، درود
a(b
```

## Reference 138 — Reading an ISO time: `parse_iso`

`iso` wrote time as text; its reverse direction is needed too: text that comes from a file, an HTTP header or a database column should return to `DateTime`. `parse_iso(s)` does this work and like every other reader of this library puts the error in the type, not in an exception: the output is `Option[DateTime]`, invalid means `none`.

The format it reads is the format `iso` writes, with a little freedom in two places:

- The date-time separator is accepted as `T` and as a space — because some sources write a space.
- Seconds, fractions of a second and the zone suffix are optional. The suffix `Z` or no suffix means UTC. A fraction of a second becomes `ms`, so `.25` becomes 250 milliseconds.

What it does not accept is more important: month 13, the 30th of February, hour 24, minute 60, a half-finished suffix like `+3:30` and any unreadable character. All of these give `none` and none cause a run error, so it can be called on user input without a guard. A leap year is checked right too, because the day is measured with the same `days_in_month` the calendar works with.

```ghoghnoos
import gh.time

let a = parse_iso("2026-12-09T13:07:45+03:30")
if a is Some(dt):
    print(iso(dt), dt.offset)
print(parse_iso("2026-02-30T00:00:00Z").is_none())
print(parse_iso("2026-12-09T13:07:45.25Z").unwrap().ms)
print(parse_iso("2026-12-09 13:07").unwrap().second)
```
```text
2026-12-09T13:07:45+03:30 210
true
250
0
```

## Reference 139 — Reading a Jalali date: `parse_jalali`

The writing side of this library's Jalali calendar was complete: `jalali_from_datetime` takes a Gregorian date to Jalali and `jalali_fa` writes it as "18 Azar 1405". The reading side was missing, and user input is almost always text. `parse_jalali(s)` reads a Jalali date from text and returns the **Gregorian date**; going back to Jalali is one call of `jalali_from_civil`.

The format is fixed: four-digit year, two-digit month and day, separator `-` or `/` but both alike — `1405-09-18` and `1405/09/18` are both read, `1405-09/18` not. A leading zero is required (`1405-9-18` is rejected) so text of two different formats does not silently become one.

Validation is done with our own calendar, not with a hand table: the month length comes from `jalali_month_len` — the first six months 31, the next five 30 and Esfand 29 or 30 depending on whether the year is leap. So `1405-07-31` (the seventh month has 30 days) and `1404-12-30` (1404 is not leap) both give `none`, but `1399-12-30` (leap) is read.

```ghoghnoos
import gh.time

let d = parse_jalali("1405/09/18").unwrap()
print(d.year, d.month, d.day)
print(parse_jalali("1405-07-31").is_none())
print(parse_jalali("1404-12-30").is_none())
let back = jalali_from_civil(d.year, d.month, d.day)
print(back.year, back.month, back.day)
print(jalali_fa(back))
```
```text
2026 12 9
true
true
1405 9 18
۱۸ آذر ۱۴۰۵
```

## Reference 140 — Reading a Hijri date: `parse_hijri`

This library's lunar calendar is arithmetic (a 30-year cycle), not sighting-based: `hijri_from_civil` takes a Gregorian date to Hijri and `hijri_fa` writes it as "15 Jumada al-Thani 1447". `parse_hijri(s)` gives the reverse direction and like the two readers before it returns `Option[Date]`.

Validation here has another shape and the reason is clear: the length of lunar months in this calendar alternates 30 and 29 and a leap adds one day to Dhu al-Hijjah, so a fixed table does not work. The right job is to take the number to a day count, convert back from the day count and see whether the same year and month and day come out or not. If not — day 30 in a 29-day month — it is `none`. With this one rule, every calendar inconsistency is caught without an extra table.

Two notes you should know: the separator is uniform (`1447-06-15` or `1447/06/15`, not a mix), and because the calendar is arithmetic the start of the month can differ by one day from local crescent sighting; for official Iranian dates use Jalali.

```ghoghnoos
import gh.time

let d = parse_hijri("1447/06/15").unwrap()
print(d.year, d.month, d.day)
print(parse_hijri("1447-06-31").is_none())
print(parse_hijri("1447/12-15").is_none())
let h = hijri_from_civil(d.year, d.month, d.day)
print(hijri_fa(h))
```
```text
2025 12 6
true
true
۱۵ جمادی‌الثانی ۱۴۴۷
```

## Reference 141 — Windows line endings: `split_lines` and `normalize_newlines`

The language's `lines()` method knows only LF as a line ending. For text that comes from this same repository it is right, but a file written on Windows ends each line with CRLF and `lines()` leaves that `\r` at the end: `"a\r\nb".lines()[0]` has length 2, not 1. Key comparison, hashing and search all fail for no reason.

Two jobs in `gh.strings` take this edge off:

- `normalize_newlines(text)` turns every CRLF and lone CR into LF and does not touch the LFs themselves. It makes Windows and Unix text one shape before hashing or comparison.
- `split_lines(text)` first applies the same and then splits; unlike `lines()`, a lone `\r` is a line ending too. The line count is what the editor shows.

The trailing-line convention is like `lines()`: text ending with a newline has one empty last line, so `split_lines(s).join("\n")` returns exactly the same `s`.

```ghoghnoos
import gh.strings

let ls = split_lines("a\r\nb\rc\nd")
print(len(ls), ls[0], ls[1], ls[2], ls[3])
print(normalize_newlines("x\r\ny\rz") == "x\ny\nz")
print(split_lines("a\r\n").join("|"), split_lines("one\rtwo").len())
```
```text
4 a b c d
true
a| 2
```

## Reference 142 — Decimal division and limb order: `dec_div`

`gh.numeric` had add, subtract and multiply for `Decimal` and had no division; every program computing a share, mean or rate ended up doing the division by hand and losing precision. `dec_div(a, b, places)` does this job exactly: it does the division on big integers, not on `Float`, and gives the result with `places` decimals rounded half away from zero — the same rule of `dec_round`. Division by zero, like `big_div`, gives zero and a negative `places` behaves like zero.

Building this function also pulled out an older bug that is more important than the function itself. The limbs of `BigInt` and `Decimal` in this module are stored **least-significant first** (limb zero is the ones). `dec_make`, which strips decimal zeros, started dividing by 10 correctly from the largest limb but wrote the result in that same order — that is, reversed. Its consequence was that every **multi-limb** value with `scale > 0` was built wrong. Measured on the binary of the commit before the fix:

```text
dec_round("1234567890123456789012345678.95", 1)  →  12345679123456789234567890000000001
dec_mul("1234567890123456789012345678.9", "10")  →  123456789234567890345678901000000012
```

Both should be `1234567890123456789012345679` and `12345678901234567890123456789` in that order. Single-limb numbers (`0.1 + 0.2`) were sound and that is why the bug had not been seen so far; the error showed up from 19 digits up. After the fix, both are right and `dec_div` sits on the same sound path.

```ghoghnoos
import gh.numeric

print(dec_to_str(dec_div(dec_from_int(1), dec_from_int(3), 4)))
print(dec_to_str(dec_div(dec_from_int(10), dec_from_int(4), 2)))
print(dec_to_str(dec_div(dec_from_str("-7.5"), dec_from_int(2), 2)))
print(dec_to_str(dec_div(dec_from_str("123456789012345678901234567890"), dec_from_int(7), 5)))
print(dec_to_str(dec_round(dec_from_str("1234567890123456789012345678.95"), 1)))
```
```text
0.3333
2.5
-3.75
17636684144620811271604938270
1234567890123456789012345679
```

## Reference 143 — Reading and writing CSV: `gh.csv`

A table that comes from another tool is almost always CSV, and CSV is simpler than it looks: a cell with a comma must be in quotes, a quote inside a cell is doubled (`""`), and a quoted cell can have a newline. A plain split on `,` and `\n` breaks all of this. The `gh.csv` module implements this same rule of RFC 4180.

- `csv_parse(text)` gives the rows as `[[Str]]`. Empty text gives zero rows, a trailing newline does not add an empty row, and a row shorter than the rest stays short — padding with an empty cell is the program's job, not the reader's.
- `csv_line(fields)` makes one row and `csv_write(rows)` writes all rows with LF. Quotes are put only where needed (comma, quote or newline), so the output is readable for the eye too.
- Windows line endings are made one shape before reading with `normalize_newlines`, so a file made on Windows gives the same result as a Unix file.

The round trip is closed too: `csv_parse(csv_write(rows))` returns the same rows, even when cells have comma, quote or newline.

```ghoghnoos
import gh.csv

let rows = csv_parse("a,b,c\r\n1,2,3\r\n")
print(len(rows), rows[0].join("|"), rows[1].join("|"))
print(csv_parse("\"x,y\",\"he said \"\"hi\"\"\",z\n")[0].join("|"))
print(len(csv_parse("")), len(csv_parse("\n")))
print(csv_line(["a", "b,c", "d\"e"]))
print(csv_parse("a,,b")[0].join("|"))
```
```text
2 a|b|c 1|2|3
x,y|he said "hi"|z
0 1
a,"b,c","d""e"
a||b
```

## Reference 144 — A dotted path in JSON: `json_path`

When a JSON document is several layers deep, following every step with `json_get` and `json_at` means writing the same one line as many times as the document's depth. `json_path(j, "user.tags.1")` does this job with a dotted path: each part is an object key and a part that is only digits is an array index.

- The return is `Option[Json]` so "absent" stays apart from "the value null": a missing key, an index out of range, or a step on a value that is not object or array gives `none`; but reaching a real `null` is `some(null)`.
- The empty path gives the document itself, so the result can be given straight to `json_write` or `json_len`.
- The last step can be taken with `json_text`/`json_write`; note that `json_text` for null gives the empty string and showing `null` is the job of `json_write`.

```ghoghnoos
import gh.json

let doc = json_parse("{\"user\":{\"name\":\"علی\",\"tags\":[\"a\",\"b\"]},\"n\":null}").unwrap()
print(json_text(json_path(doc, "user.name").unwrap()))
print(json_text(json_path(doc, "user.tags.1").unwrap()))
print(json_write(json_path(doc, "n").unwrap()))
print(json_len(json_path(doc, "").unwrap()))
print(json_path(doc, "user.x").is_none(), json_path(doc, "user.name.x").is_none())
print(json_path(doc, "user.tags.9").is_none())
```
```text
علی
b
null
2
true true
true
```

## Reference 145 — Writing with a dotted path: `json_set`

Reading was with `json_path`; writing is with `json_set(j, path, value)` and has the same path rule: object key, digits as array index, empty path means the value itself replaces the document.

- The original document stays untouched and the result is a fresh document (copy on write): every object and array along the path gets a fresh copy and the rest stays shared between the two documents.
- A fresh key is made only in the last part; a missing middle key, an index out of range, or a step on a plain value gives `none`. So wrong paths do not silently change the document.
- The `json_path`/`json_set` pair means reading and writing JSON without a hand loop over the layers.

```ghoghnoos
import gh.json

let doc = json_parse("{\"user\":{\"name\":\"علی\"}}").unwrap()
let renamed = json_set(doc, "user.name", json_parse("\"رضا\"").unwrap()).unwrap()
print(json_text(json_path(renamed, "user.name").unwrap()))
print(json_text(json_path(doc, "user.name").unwrap()))
let added = json_set(doc, "tags", json_parse("[\"a\",\"b\"]").unwrap()).unwrap()
print(json_write(added))
print(json_set(doc, "user.mid.x", json_parse("1").unwrap()).is_none())
```
```text
رضا
علی
{"user":{"name":"علی"},"tags":["a","b"]}
true
```

## Reference 146 — Removing with a dotted path: `json_remove`

The triple is complete: `json_path` reads, `json_set` writes and `json_remove(j, path)` removes — all with one path rule and all copy on write.

- Removing an object member takes the key off the document; removing an array member takes the element and the rest slide left, so later indices are one less.
- The empty path has nothing to remove and gives `none`; a missing key, an index out of range, and a step on a plain value also give `none`. So removing a wrong path does not silently change the document.
- A chain of removals sits on each other's result: each time a fresh document, the previous document untouched.

```ghoghnoos
import gh.json

let doc = json_parse("{\"user\":{\"name\":\"علی\",\"tags\":[\"a\",\"b\"]},\"n\":null}").unwrap()
print(json_write(json_remove(doc, "n").unwrap()))
print(json_write(doc))
print(json_write(json_remove(doc, "user.tags.0").unwrap()))
print(json_remove(doc, "user.x").is_none())
```
```text
{"user":{"name":"علی","tags":["a","b"]}}
{"user":{"name":"علی","tags":["a","b"]},"n":null}
{"user":{"name":"علی","tags":["b"]},"n":null}
true
```

## Reference 147 — Readable writing: `json_pretty`

The output of `json_write` is compact and one-line; for a config file and logs, `json_pretty(j, indent)` breaks each level into several lines and `indent` spaces go in.

- `indent` zero or negative means the same compact output of `json_write`; so the output of both cases is comparable.
- An empty container always stays `{}` and `[]` (not two lines) and a plain value is always one line.
- The key order stays the document's order; changing the order means changing the document.

```ghoghnoos
import gh.json

let doc = json_parse("{\"a\":[1,{\"b\":{}}],\"c\":[]}").unwrap()
print(json_pretty(doc, 2))
```
```text
{
  "a": [
    1.0,
    {
      "b": {}
    }
  ],
  "c": []
}
```

## Reference 148 — Merging two documents: `json_merge`

`json_merge(a, b)` lays the documents on top of each other. The rule is one sentence: wherever both values are objects, the keys become one and nested objects are merged recursively (`b`'s value wins); in every other case `b`'s value takes `a`'s place.

- So arrays are not appended, they are replaced — to "add to the list" you must build the array yourself.
- An object wins over a plain value too: if `a` is a number and `b` is an object, the result is that object `b`.
- Both documents stay untouched; the key order is `a`'s keys first and then `b`'s fresh keys.

```ghoghnoos
import gh.json

let a = json_parse("{\"u\":{\"n\":\"a\",\"age\":30},\"t\":[1]}").unwrap()
let b = json_parse("{\"u\":{\"age\":31,\"c\":\"x\"},\"t\":[2]}").unwrap()
print(json_write(json_merge(a, b)))
print(json_write(a))
```
```text
{"u":{"n":"a","age":31.0,"c":"x"},"t":[2.0]}
{"u":{"n":"a","age":30.0},"t":[1.0]}
```

## Reference 149 — Comparing two documents: `json_equal`

`json_equal(a, b)` says whether two documents are the same or not. The rule has two clauses: type and value must be the same, and for objects **key order does not matter** — the same document in another order is equal.

- For arrays order matters: `[1,2]` is not equal to `[2,1]`.
- Integer and float are one thing in this model, so `1` and `1.0` are equal.
- One key less or more means inequality; but an invalid document gives `none` from `json_parse` right away, so this function only sees valid documents.

```ghoghnoos
import gh.json

let a = json_parse("{\"x\":1,\"y\":[1,2]}").unwrap()
print(json_equal(a, json_parse("{\"y\":[1,2],\"x\":1}").unwrap()))
print(json_equal(a, json_parse("{\"x\":1,\"y\":[2,1]}").unwrap()))
print(json_equal(json_parse("1").unwrap(), json_parse("1.0").unwrap()))
```
```text
true
false
true
```

## Reference 150 — Centering, repeating and one-sided trimming: `gh.strings`

`pad_left` and `pad_right` existed; three everyday text jobs were missing: centering, repeating a number of times, and cutting spaces from only one side.

- `center(s, width, fill)` puts the text in the middle of the width. If the extra room is odd, one space more goes to the right; text longer than the width stays untouched.
- `str_repeat(s, n)` repeats the text n times; zero or negative means the empty string, not an error.
- `trim_start` and `trim_end` cut only one side. A character's "whiteness" is measured with the same definition of `trim` (`trim(ch) == ""`), so these three functions never disagree about Unicode spaces.
- All count by character, not by byte; Persian text counts as one unit in table columns.

```ghoghnoos
import gh.strings

print("[" + center("اب", 5, ".") + "]")
print("[" + center("abc", 6, "-") + "]")
print("[" + str_repeat("ab", 3) + "]")
print("[" + trim_start("  a  ") + "]", "[" + trim_end("  a  ") + "]")
```
```text
[.اب..]
[-abc--]
[ababab]
[a  ] [  a]
```

## Reference 151 — Extension and file name: `file_ext` and `file_stem`

`base_name` and `dir_name` are internal; what `gh.fs` lacked was separating the extension from the name.

- `file_ext(p)` gives the extension **without the dot**: `file_ext("a.tar.gz")` ⇒ `gz`. Only the last dot makes the extension, so the name stays `a.tar`.
- The leading dot of a hidden name is not an extension: `file_ext(".bashrc")` is the empty string and `file_stem(".bashrc")` stays `.bashrc`.
- A dot in a folder of the path makes no extension either: `file_ext("dir.x/a")` is empty.
- `file_stem(p)` gives the name without the extension; a name without an extension stays untouched.
- Both sit on `base_name` and count by character, so a Persian name is separated right too.

```ghoghnoos
import gh.fs

print("[" + file_ext("a.tar.gz") + "]", "[" + file_ext(".bashrc") + "]")
print("[" + file_stem("a.tar.gz") + "]", "[" + file_stem(".bashrc") + "]")
print("[" + file_ext("پرونده.txt") + "]", "[" + file_stem("پرونده.txt") + "]")
```
```text
[gz] []
[a.tar] [.bashrc]
[txt] [پرونده]
```

## Reference 152 — Interpolation and rounding: `lerp` and `round_to`

`clamp_f` and `round_f` were in `gh.math`; two more frequent jobs existed: walking the line between two values, and rounding to a number of decimals.

- `lerp(a, b, t)` walks the line: `t=0` gives `a`, `t=1` gives `b`. A `t` value outside the range is allowed too and the line goes on, so `lerp(10, 0, 2)` gives `-10`. This function calls the same `lerp_f` (Reference 276); for fresh code call `lerp_f` because it keeps the two endpoints more exact.
- `round_to(x, places)` rounds to a number of decimals; `round_f` takes a half upward, so `round_to(2.5, 0)` gives `3.0` and `round_to(-2.345, 2)` gives `-2.35`.
- A negative `places` has meaning too: `-1` means round to tens and `-2` to hundreds, so `round_to(1234.5, -2)` gives `1200.0`.
- A rounded number is printed clean where the decimal representation is exact (`2.35`, `3.1416`).

```ghoghnoos
import gh.math

print(lerp(0.0, 10.0, 0.25), lerp(10.0, 0.0, 2.0))
print(round_to(2.345, 2), round_to(2.5, 0), round_to(1234.5, -2))
```
```text
2.5 -10.0
2.35 3.0 1200.0
```

## Reference 153 — Upper and lower casing characters: `to_upper` and `to_lower`

`gh.unicode` has two character-to-character mapping functions. European alphabets (accented Latin, German, Greek and Cyrillic) are covered; "ß" opens to "SS" and "ÿ" to "Y".

- Persian and Arabic have no upper/lower pair in Unicode, so Persian text comes out of `to_upper` unchanged — not an error, that is what Unicode says.
- Greek has a separate final letter "ς": it goes up to "Σ" but in lowercasing it stays "ς".
- Digits and punctuation stay untouched; the empty text returns empty text.

```ghoghnoos
import gh.unicode

print(to_upper("Hello, World!"), to_lower("Hello, World!"))
print(to_upper("café über zoë"), to_lower("CAFÉ ÜBER ZOË"))
print(to_upper("Σσς"), to_lower("Σσς"))
print(to_upper("قهوه تلخ است"))
```
```text
HELLO, WORLD! hello, world!
CAFÉ ÜBER ZOË café über zoë
ΣΣΣ σσς
قهوه تلخ است
```

## Reference 154 — Uppercasing the first character: `capitalize` and `title_case`

`capitalize` uppercases only the first character and leaves the rest of the text untouched; if the text is already uppercase nothing changes. `title_case` does the same for every word.

- The word border is space, tab (`\t`) and newline (`\n`); consecutive spaces and the space at the start and end of the text are kept, so `title_case` does not spoil the text's structure.
- Both use the same `to_upper` mapping, so "ç" goes to "Ç" and "п" to "П".
- Persian text has no upper/lower pair and comes back unchanged.

```ghoghnoos
import gh.unicode

print("[" + capitalize("") + "]", "[" + capitalize("hello world") + "]")
print("[" + capitalize("ça va") + "]", "[" + capitalize("سلام دنیا") + "]")
print("[" + title_case("the quick brown fox") + "]")
print("[" + title_case("  two  spaces ") + "]")
print("[" + title_case("привет мир") + "]")
```
```text
[] [Hello world]
[Ça va] [سلام دنیا]
[The Quick Brown Fox]
[  Two  Spaces ]
[Привет Мир]
```

## Reference 155 — Case-insensitive comparison: `casefold` and `fold_equal`

`casefold` is Unicode folding: it takes the text to a form made for comparison. It is like `to_lower` with two differences that Unicode sets: "ß" and its uppercase form "ẞ" both open to "ss" and the Greek final sigma "ς" goes to ordinary "σ".

- The result is for comparison, not printing: `casefold("Straße")` gives the value "strasse" which is no longer the correct form of the German word.
- `fold_equal(a, b)` means `casefold(a) == casefold(b)`; so "Straße" and "STRASSE" are equal and "ΣΣΣ" and "σσς" too.
- Persian letters have no separate upper and lower form, so `casefold` does not touch them; `fold_equal("سلام", "سلام")` is right and inequality of two Persian texts comes only from the difference of the letters themselves.

```ghoghnoos
import gh.unicode

print("[" + casefold("Straße") + "]", "[" + casefold("ẞ") + "]")
print("[" + casefold("ΣΣΣ ς") + "]")
print(fold_equal("Straße", "STRASSE"), fold_equal("ΣΣΣ", "σσς"))
print(fold_equal("abc", "abd"))
```
```text
[strasse] [ss]
[σσσ σ]
true true
false
```

## Reference 156 — Pairing and chaining ranges: `zip` and `chain`

`gh.iter` has two more adapters that take ranges and return something range-like; there is no closure and no allocation, each step a copy of a flat struct.

- `zip(a, b)` gives the pairs and ends at the **shorter** of the two sides; if one is empty no pair comes.
- `chain(a, b)` gives all of `a` and then all of `b`; if `a` is empty `b` comes from the start and if `b` is empty only `a`.
- Both are consumed with an ordinary `for` and can be mounted one after another on one range.

```ghoghnoos
import gh.iter

for t in zip(range(0, 4), range(10, 13)):
    print(t.0, t.1)
for v in chain(range(0, 3), range(7, 10)):
    print(v)
```
```text
0 10
1 11
2 12
0
1
2
7
8
9
```

## Reference 157 — Number to Persian words: `words_fa` and `ordinal_fa`

For a Persian letter, invoice and report a number is not printed as digits. `words_fa` writes the number up to a trillion in words and `ordinal_fa` gives the ordinal form.

- Empty parts do not come: 1005 becomes «هزار و پنج», not «یک هزار و صفر و پنج». «و» comes only between two filled parts.
- A lone thousand is «هزار», but one million and one billion come with «یک».
- Three ordinal forms are irregular: 3 «سوم», 23 «بیست و سوم»; the rest take «م» (13 «سیزدهم», 100 «صدم»).
- A negative number starts with «منفی».

```ghoghnoos
import gh.numeric

print(words_fa(0), "|", words_fa(1005), "|", words_fa(1234567))
print(words_fa(25000000000), "|", words_fa(-3))
print(ordinal_fa(3), ordinal_fa(13), ordinal_fa(23), ordinal_fa(100))
```
```text
صفر | هزار و پنج | یک میلیون و دویست و سی و چهار هزار و پانصد و شصت و هفت
بیست و پنج میلیارد | منفی سه
سوم سیزدهم بیست و سوم صدم
```

## Reference 158 — A file line by line: `read_lines` and `write_lines`

For a list, log and config, the line is the unit of work, not the whole text. These two functions in `gh.fs` give this and both are `unsafe`, so they are called in an `unsafe:` block.

- `write_lines` writes each line with one `\n`; an empty list makes a zero-byte file.
- `read_lines` takes off the line-ending character and **does not count the trailing line without text as a line**: "only\n" is one line, not two. That is why the `write_lines` and `read_lines` round trip does not change the line count.
- A missing file gives an empty list, not an error — in line with the rest of `gh.fs`.

```ghoghnoos
import gh.fs

unsafe:
    write_lines("/tmp/gh-lines.txt", ["one", "two", "three"])
    let ls = read_lines("/tmp/gh-lines.txt")
    print(ls.len(), ls[0], ls[2])
    write_lines("/tmp/gh-lines.txt", ["only"])
    print(read_lines("/tmp/gh-lines.txt").len())
    print(read_lines("/tmp/gh-missing.txt").len())
    remove("/tmp/gh-lines.txt")
```
```text
3 one three
1
0
```

## Reference 159 — Clamping and mapping a number: `clamp_i`, `map_range`, `percent_of`

Three small functions in `gh.math` that replace repeated code in reports and progress bars.

- `clamp_i` is the same `clamp_f` for integers; both bounds are **closed**, meaning `lo` and `hi` themselves are allowed too.
- `map_range(x, a1, a2, b1, b2)` maps linearly from the first range to the second. An empty range (`a1 == a2`) gives `b1`, not division by zero; outside the range it extrapolates.
- `percent_of(part, whole)` gives the percentage share and if the whole is zero returns `0.0`.

```ghoghnoos
import gh.math

print(clamp_i(5, 1, 3), clamp_i(1, 1, 3), clamp_i(0 - 7, 0 - 5, 10))
print(map_range(5.0, 0.0, 10.0, 0.0, 100.0), map_range(3.0, 7.0, 7.0, 1.5, 9.0))
print(map_range(15.0, 0.0, 10.0, 0.0, 1.0))
print(percent_of(25.0, 200.0), percent_of(1.0, 0.0))
```
```text
3 1 -5
50.0 1.5
1.5
12.5 0.0
```

## Reference 160 — Node type and path existence in `gh.json`: `json_type_name`, `json_has`

Reading JSON with `json_get` had one shortcoming: a missing key and a key with value `null` both gave `json_null()`, so the program could not say "this
field did not come at all" or "it came and is empty". Two functions fill this gap.

- `json_type_name(j)` gives the node type name: `null`, `bool`, `number`, `string`, `array`, `object`. It works on a node returned from `json_get` too.
- `json_has(j, path)` takes the same dotted path of `json_path` and gives only yes/no. A path whose value is `null` **is** there and gives `true`; a missing key `false`. The empty path is the document itself, so `true`.
- Going inside something that is not object or array gives `false`, and an index outside the array too — the same rule `json_path` showed with `none`.

```ghoghnoos
import gh.json

let doc = json_parse("{\"a\": null, \"b\": true, \"n\": 12.5, \"s\": \"x\", \"arr\": [1,2], \"obj\": {\"inner\": 1}}").unwrap()
print(json_type_name(doc), json_type_name(json_get(doc, "a")), json_type_name(json_get(doc, "arr")))
print(json_has(doc, "obj.inner"), json_has(doc, "obj.none"), json_has(doc, "a"), json_has(doc, "arr.9"))
print(json_has(doc, ""), json_has(json_get(doc, "n"), "x"))
```
```text
object null array
true false true false
true false
```

## Reference 161 — Name-case conversion in `gh.strings`: `snake_case`, `kebab_case`, `camel_case`

Names in code and in files have three common forms and a program that builds a name from user input must be able to give all three.
Three functions do this work and all three have one shared word splitter:

- Words break on every ASCII character that is not a letter or digit (`-`, `_`, space, dot…) and also on a lowercase-to-uppercase transition, so `my-varName` and `my_var_name` and `MyVarName` give the same words.
- Characters above 127 (Persian) are not separators and stay part of the word; because Persian has no case, upper/lower casing does not change them.
- `snake_case` with `_`, `kebab_case` with `-` and `camel_case` join the first word lowercase and the rest with a capital letter. Digits stay in the word (`user2Name` ← `user2name`) and the empty string stays empty, not an error.

```ghoghnoos
import gh.strings

print(snake_case("HelloWorld"), snake_case("my-varName"))
print(kebab_case("user_profile Name"), camel_case("hello world"))
print(snake_case("سلام دنیا"), camel_case("سلام دنیا"))
```
```text
hello_world my_var_name
user-profile-name helloWorld
سلام_دنیا سلامدنیا
```

## Reference 162 — Clean path and relative path in `gh.fs`: `norm_path`, `rel_path`

`join_path` just glues two pieces together and that is where its job ends; if the input is `./a//b/`, it returns the same. `norm_path` cleans the path as text
and **does not look at the filesystem**, so it works for a path not yet created too:

- Empty parts and `.` go, `//` becomes one and a trailing `/` is removed.
- `..` takes off the previous part. In an absolute path it does not go above the root (`/../a` ← `/a`); in a relative path it is kept (`a/../../b` ← `../b`).
- The empty string gives `"."` and the root stays `"/"`.

`rel_path(base, target)` first cleans both, then if `target` is under `base` takes off the common part and gives the rest; equal gives `"."` and not-under gives the target's cleaned path. This is textual too: `/a/bc/d` is not under `/a/b`.

```ghoghnoos
import gh.fs

print(norm_path("/a//b/./c/"), norm_path("a/../../b"), norm_path("/../a"))
print(norm_path(""), norm_path("/"), rel_path("/a/b", "/a/b/c/d.txt"))
print(rel_path("/a/b/", "/a/bc/d"), rel_path("/a/b", "/a/b"))
```
```text
/a/b/c ../b /a
. / c/d.txt
/a/bc/d .
```

## Reference 163 — Breaking text to a width in `gh.strings`: `wrap_text`

Writing text in a terminal or in a narrow column needs line breaking and `truncate` only cuts. `wrap_text(text, width)` breaks the text and does not cut:

- The width counts by **character**, not byte, so Persian text stays in the requested width too.
- Words break, not letters: a word that does not fit in the line goes to the next line.
- A word longer than the width is not cut; it simply comes alone on its own line.
- Existing lines of the text (newline) are kept and an empty line stays empty; consecutive spaces become one.
- Width zero or negative means "do not touch" and the text comes back unchanged.

```ghoghnoos
import gh.strings

print(wrap_text("aaa bb cc dddd", 6))
print("--")
print(wrap_text("سلام دنیا خوبی چطوری", 10))
print("--")
print(wrap_text("abcdefgh ij", 4))
```
```text
aaa bb
cc
dddd
--
سلام دنیا
خوبی چطوری
--
abcdefgh
ij
```

## Reference 164 — Persian normalization and English digits in `gh.strings`: `fa_normalize`, `en_digits`

Persian text from different sources comes in inconsistent forms: Arabic «ی» and «ک» instead of Persian, a tatweel in the middle of a word, and Arabic digits ٠..٩ instead of Persian ۰..۹. A plain comparison takes these as unequal.

- `fa_normalize(s)` fixes all four: ی (1610) and ى (1609) → Persian ی (1740); ک (1603) → Persian ک (1705); tatweel removed; Arabic digits → Persian digits. Sound text stays untouched.
- `en_digits(s)` is the reverse of `fa_digits`: both Persian and Arabic digits go to ASCII digits so `parse` and `dec_from_str` can read them. The rest of the characters stay exactly as they are.
- Both count by character and give empty for the empty string.

```ghoghnoos
import gh.strings

print(fa_normalize("كتاب و يار"), fa_normalize("سـلام"))
print(en_digits("۱۲۳"), en_digits("٤٥٦"), en_digits("abc7"))
print(en_digits(fa_digits("42")))
```
```text
کتاب و یار سلام
123 456 abc7
42
```

## Reference 165 — Integer statistics in `gh.math`: `sum_i`, `min_i`, `max_i`, `mode_i`

Float statistics (`sum_f`, `mean`, `median`…) existed from before, but for counters and indices there was no integer sum, minimum and maximum and every program had to write a loop itself:

- `sum_i(xs)` sum; `min_i(xs)` and `max_i(xs)` minimum and maximum.
- `mode_i(xs)` the most frequent number; on a count tie, the smaller number wins.
- An empty list always gives 0 — like `sum_f`, which always gives `Float`, not `Option`; for "mean of empty" the same `mean` with `Option` is in its place.

```ghoghnoos
import gh.math

print(sum_i([1, 2, 3, -4]), min_i([4, -2, 9]), max_i([4, -2, 9]))
print(mode_i([1, 3, 3, 2, 3]), mode_i([5, 1, 1, 5]))
print(sum_i([]), max_i([]), mode_i([]))
```
```text
2 -2 9
3 1
0 0 0
```

## Reference 166 — Prefix, suffix and splitting once in `gh.strings`: `strip_prefix`, `strip_suffix`, `split_once`

Three small jobs needed in every program and with `substr` and `find` by hand always going wrong in one place:

- `strip_prefix(s, p)` if the string starts with the prefix takes it off, otherwise gives the string untouched; a missing prefix is not an error. An empty prefix takes nothing off either.
- `strip_suffix(s, p)` does the same for the suffix; a suffix longer than the string does nothing.
- `split_once(s, sep)` splits only on the **first** separator and gives `[before, after]`. If there is no separator it gives `[s, ""]`, not a one-member list; an empty separator too. This is the difference from `split`, which breaks on all separators.

```ghoghnoos
import gh.strings

print(strip_prefix("gh-file.txt", "gh-"), strip_prefix("file", "gh-"))
print(strip_suffix("file.gh", ".gh"), strip_suffix("ab", "abc"))
let parts = split_once("key=value=more", "=")
print(parts[0], "|", parts[1], "|", parts.len())
let none = split_once("no-sep", "=")
print(none[0], "|", none[1])
```
```text
file.txt file
file ab
key | value=more | 2
no-sep | 
```

## Reference 167 — Pairing to the longest and taking from both ends in `gh.lists`: `zip_longest`, `both_ends`

`zip_all` pairs up to the shortest list and throws the rest away; when no member should be lost, `zip_longest` is in its place:

- `zip_longest(xs, ys)` goes to the longest list and puts `None` in place of a missing member, so the output length is `max(len(xs), len(ys))` and the order is kept. The member of each pair is an `(Option[A], Option[B])` and opens with `let (a, b) = …` (tuples are not indexable).
- `both_ends(xs, k)` gives k members from the front and k members from the back each time, in original order and without repeat; if k is more than half the list, no member comes twice. k less than 1 or an empty list gives an empty list.

```ghoghnoos
import gh.lists

print(zip_longest([1, 2, 3], ["a"]).len(), zip_longest([], []).len())
let z = zip_longest([1], ["a", "b"])
let (a, b) = z[1]
print(a.is_none(), b.unwrap())
print(both_ends([1, 2, 3, 4, 5, 6, 7], 2), both_ends([1, 2], 5), both_ends([1, 2, 3], 0))
```
```text
3 0
true b
[1, 2, 6, 7] [1, 2] []
```

## Reference 168 — Counting repeats in `gh.collections`: `freq_str`, `freq_int`

Counting word or number repeats is a frequent pattern and with a sorted map it becomes one call:

- `freq_str(xs)` gives a `SortedStrMap[Int]` and `freq_int(xs)` a `SortedIntMap[Int]`; the value of each key is the count of repeats.
- Keys stay sorted, so `keys()` and `vals()` have stable order and walking the result is the same from run to run.
- A key that was not in the input gives `None` from `get` on it, and an empty list gives an empty map.

```ghoghnoos
import gh.collections

let f = freq_str(["b", "a", "b", "c", "b"])
print(f.keys(), f.vals())
print(f.get("b").unwrap(), f.get("z").is_none())
let g = freq_int([3, 1, 3, 2])
print(g.keys(), g.vals())
```
```text
["a", "b", "c"] [1, 3, 1]
3 true
[1, 2, 3] [1, 1, 2]
```

## Reference 169 — URL-safe base64 in `gh.crypto`: `base64url_encode`, `base64url_decode`

`base64_encode` has the standard alphabet (`+` and `/`) and the `=` pad; putting it in a URL or token (JWT) needs escaping. `base64url_encode` gives the form of RFC 4648 §5:

- The same bytes, but `+` → `-` and `/` → `_` and **without** `=`.
- `base64url_decode` ignores pad, space and newline (so `Zg==` is read too) but rejects a character outside the url-safe alphabet and gives `None` — meaning it does not accept the standard `+` and `/`, and this is intentional.
- The empty string gives the empty string and the round trip returns the bytes exactly.

```ghoghnoos
import gh.crypto

print(base64url_encode(text_bytes("foobar")), base64_encode([251, 255]), base64url_encode([251, 255]))
print(base64url_decode("-_8").unwrap())
print(base64url_decode("+/8").is_none(), base64url_decode("Zg==").unwrap())
```
```text
Zm9vYmFy +/8= -_8
[251, 255]
true [102]
```

## Reference 170 — Header and column in `gh.csv`: `csv_col_index`, `csv_column`, `csv_width`

`csv_parse` gives the rows, but the everyday work of a CSV file is three other things: finding a column by its **name** from the header row, taking all values of one column, and knowing whether the rows have the same width or not.

- `csv_col_index(header, name)` gives the column's place and `None` if absent — not minus one, so it is not confused with column zero. The first match is returned, so a repeated name gives the first column.
- `csv_column(rows, i)` gives the values of column `i` in row order. A row shorter than that column is **thrown away**, not padded: a made-up empty cell would fabricate data. A negative index or one beyond the width gives an empty list.
- `csv_width(rows)` is the widest row. If it differs from the header width, the file is not uniform width and must be read with care. An empty list gives zero.

`csv_column` returns the header row itself too, because to it "header" has no separate meaning; if you do not want it, start from the second row.

```ghoghnoos
import gh.csv

let rows = csv_parse("id,name\n1,ali\n2,sara\n")
print(csv_col_index(rows[0], "name"), csv_col_index(rows[0], "age"))
print(csv_column(rows, 1).join("|"))
print(csv_column(rows, 9).len(), csv_width(rows))
print(csv_width([["a"], ["b", "c", "d"]]), csv_width([]))
```
```text
Some(1) None
name|ali|sara
0 2
3 0
```

## Reference 171 — Temperature units in `gh.units`: `Celsius`, `Fahrenheit`, `Kelvin`

`gh.units` takes each unit as a `newtype` on `Int` and catches their mismatch at compile time; temperature has this same rule. Three fresh types were added: `Celsius`, `Fahrenheit` and `Kelvin`, with constructors `celsius`, `fahrenheit` and `kelvin` and four explicit conversions `c_to_f`, `f_to_c`, `c_to_k` and `k_to_c`.

Two real notes:

- Adding two temperatures of different kinds is a compile error, so "37 Celsius + 98 Fahrenheit" never silently becomes a meaningless number; you must convert first and the conversion is explicit, not hidden.
- The conversion works on `Int` and **truncates toward zero, not rounding**: `c_to_f(celsius(37))` becomes 98 (98.6 truncated) and `f_to_c(fahrenheit(1))` becomes −17 (−17.2 truncated toward zero). If you want decimals, work at a larger scale (millidegrees) before conversion.

See the known point too: −40 is the same in both scales.

```ghoghnoos
import gh.units

print(c_to_f(celsius(0)).value, c_to_f(celsius(100)).value, c_to_f(celsius(37)).value)
print(c_to_f(celsius(0 - 40)).value)
print(f_to_c(fahrenheit(98)).value, c_to_k(celsius(0)).value)
print(k_to_c(kelvin(300)).value)
```
```text
32 212 98
-40
36 273
27
```

## Reference 172 — Slug, word count and initials in `gh.strings`: `slugify`, `count_words`, `initials`

Three simple jobs every program needs somewhere: making a slug for an address, counting the words of a text, and pulling out initials.

- `slugify(s)` keeps **alphanumeric** characters and lowercases Latin letters; any other run of non-alphanumeric characters becomes **one** hyphen. A leading and trailing hyphen does not stay, so `"  a  b "` becomes `a-b` and `"___"` becomes the empty string. Persian letters stay because they are alphabetic, so `"سلام دنیا"` becomes `سلام-دنیا` — a readable slug for a Persian address.
- `count_words(s)` counts any run of space, tab, newline and carriage return as one separator; empty text and all-space text give 0, not 1.
- `initials(s)` uppercases the first character of each word and glues them without separator: `"Ali Reza Karimi"` becomes `ARK`. For Persian text, upper and lower case has no meaning, so the first character itself stays.

A measured note: `"a & b!"` becomes `a-b`, not `a-b-`; and `"نسخه 2.1"` becomes `نسخه-2-1` because the dot is a separator too, not part of the number.

```ghoghnoos
import gh.strings

print(slugify("Hello, World!"), slugify("  a  b "), slugify(""))
print(slugify("سلام دنیا"), slugify("a & b!"), slugify("___"), slugify("نسخه 2.1"))
print(count_words("  یک  دو\tسه\n"), count_words(""))
print(initials("Ali Reza Karimi"), initials("سلام دنیا"))
```
```text
hello-world a-b 
سلام-دنیا a-b  نسخه-2-1
3 0
ARK سد
```

## Reference 173 — Walking a document in `gh.json`: `json_keys`, `json_items`, `json_map`

After reading a document, the next step is walking it: the keys of an object, the members of an array, and changing all members. Three fresh functions do this job and all three follow one rule: **a wrong node gives no error, it gives an empty list.**

- `json_keys(j)` gives the object's keys in document order. On an array or number or `null` it gives an empty list, not an exception; if you need to know "is it an object or not", ask `json_type_name(j) == "object"`.
- `json_items(j)` gives the array's members in document order and copies each member, so changing the result does not touch the original document.
- `json_map(j, f)` puts a function on every array member and gives a **fresh array**; the input document stays untouched. On a non-array node it gives `null`, because it is not an array to be mapped.

The result being a copy is seen in practice: we take `json_keys` in a `var` and add a key to it; the original document has the same three keys and our list four.

```ghoghnoos
import gh.json

let doc = json_parse("{\"a\":1,\"b\":[1,2],\"c\":{\"d\":true}}").unwrap()
print(json_keys(doc).join(","), json_len(doc))
print(json_items(json_get(doc, "b")).len(), json_items(doc).len())
let dbl = (x: Json) => json_number(json_num(x) * 2.0)
print(json_write(json_map(json_get(doc, "b"), dbl)))
print(json_type_name(json_map(doc, dbl)))
var ks = json_keys(doc)
ks.push("zzz")
print(json_keys(doc).len(), ks.len())
```
```text
a,b,c 3
2 0
[2.0,4.0]
null
3 4
```

## Reference 174 — Building a path in `gh.fs`: `is_abs`, `path_join`, `path_parent`

`norm_path` and `rel_path` cleaned and relativized a path; three fresh functions add building and going up. All three work only as text, so the file does not need to exist.

- `is_abs(p)` counts only a leading "/" as absolute. `"~"` is **not** absolute, because expanding it is the shell's job, not ours; if you want the home path, take it from the environment variable yourself and append it.
- `path_join(a, b)` joins two parts with **one** "/" and then puts `norm_path` on the result, so `a/` + `b` and `a` + `/b` both give one clean path. If `b` is absolute, `a` is thrown away — the familiar rule of building a path. `path_join("a", "../b")` becomes `b`, because cleaning happens after joining.
- `path_parent(p)` gives the parent folder after cleaning. Two edge cases that go wrong in simple code: the parent of `"/"` is `"/"` itself (not `"."`), and the parent of a single-part name is `"."`, because in relative paths the parent of a name is the current folder.

```ghoghnoos
import gh.fs

print(is_abs("/a"), is_abs("a"), is_abs("~"))
print(path_join("a", "b"), path_join("a/", "/b"), path_join("a", "../b"))
print(path_parent("/a/b"), path_parent("/"), path_parent("a"))
```
```text
true false false
a/b /b b
/a / .
```

## Reference 175 — A web document table in `gh.page`: `table(headers, rows, cls)`

Building a table by hand has three common mistakes: an unescaped cell, a row one cell short that unbalances the columns, and a header not as wide as the longer rows. `table` closes all three.

- `headers` can be an empty list; then no `<thead>` is made and the table has only `<tbody>`.
- Each cell goes through `esc`, so `"<a>"` becomes `&lt;a&gt;` and `"&"` to `&amp;`, not a real tag.
- The table width is the maximum of the header width and all rows. A short row is padded with an empty cell; a row longer than the header **keeps its data** and instead the header gets an empty `th` so it stays aligned.
- `cls` is the class name and if it is empty no attribute is added; a completely empty table gives `<table></table>`, not an error.

```ghoghnoos
import gh.page

print(table(["a", "b"], [["1", "2"], ["3"]], ""))
print(table([], [["x", "y"]], "t"))
print(table(["<a>"], [["&"]], ""))
```
```text
<table><thead><tr><th scope="col">a</th><th scope="col">b</th></tr></thead><tbody><tr><td>1</td><td>2</td></tr><tr><td>3</td><td></td></tr></tbody></table>
<table class="t"><tbody><tr><td>x</td><td>y</td></tr></tbody></table>
<table><thead><tr><th scope="col">&lt;a&gt;</th></tr></thead><tbody><tr><td>&amp;</td></tr></tbody></table>
```

## Reference 176 — Splitting with a pattern in `gh.regex`: `regex_split(pattern, text)`

`split` worked on a fixed separator; `regex_split` splits by **pattern**, so "any run of digits", "one or more spaces" and "any comma" are all one function.

A rule you should know: the count of pieces is always **count of matches + 1**. That is, a match at the start of the text gives an empty piece at the start and a match at the end an empty piece at the end — no piece is silently thrown away. If you do not want empty pieces, filter them yourself (`keep_if`).

Two cases that give no error: text with no match in it comes back in one piece; and an invalid pattern gives the same text in one piece, because `regex_spans` gives an empty list for a bad pattern. Empty text is one (empty) piece too.

```ghoghnoos
import gh.regex

print(regex_split("[0-9]+", "a1b22c").join("|"))
print(regex_split("[0-9]+", "1a2").join("|"))
print(regex_split(",", ",a,,b,").len())
print(regex_split(" +", "سلام   دنیا  x").join("|"))
```
```text
a|b|c
|a|
5
سلام|دنیا|x
```

## Reference 177 — Difference of two line lists in `gh.strings`: `diff_lines(a, b)`

`diff_lines` takes two lists of lines and gives a list of labeled lines: each line starts with two characters — `"  "` for a common line, `"- "` for a line only in the first, `"+ "` for a line only in the second. Its basis is **LCS** (longest common subsequence), so it understands the place of lines, not just the line number.

Three things to know beforehand:

- The order is stable: when both a deletion and an addition are possible, the deletion comes first. So `["b","a"]` versus `["a","b"]` becomes `- b`, then `  a`, then `+ b`.
- Empty sides give no error: an empty list versus text is all addition and the reverse; two empty lists give zero lines.
- The cost is O(n×m), because it builds the common table. For large files it is not suitable line by line; for a few thousand lines it is good and it is made for difference reports of tests and configs.

```ghoghnoos
import gh.strings

print(diff_lines(["a", "b", "c"], ["a", "c", "d"]).join("/"))
print(diff_lines([], ["x"]).join("/"))
print(diff_lines(["b", "a"], ["a", "b"]).join("/"))
print(diff_lines(["یک", "دو"], ["یک", "سه"]).join("/"))
```
```text
  a/- b/  c/+ d
+ x
- b/  a/+ b
  یک/- دو/+ سه
```

## Reference 178 — Safe cell access, equal width and finding a row in `gh.csv`

Three complementary functions of reading CSV, for when the file is not uniform width or you want its cell by a numeric place:

- `csv_cell(rows, r, c)` → `Option[Str]`: a cell at a safe place. A missing row, a missing column and a negative index all give `None`, not an error and not the empty string; so "empty cell" and "missing cell" stay apart.
- `csv_normalize(rows)` → `[[Str]]`: makes all rows the same width by padding the short row up to the widest row. A longer row is not cut. An empty list gives an empty list.
- `csv_find_row(rows, c, value)` → `Option[Int]`: the place of the first row whose cell in column `c` equals `value`. A missing column or an unmatched value gives `None`. The header row is counted too; if you do not want it, give rows from 1 on yourself.

```ghoghnoos
import gh.csv

let rows = csv_parse("id,name\n1,ali\n2,sara\n")
print(csv_cell(rows, 1, 1), csv_cell(rows, 9, 0))
print(csv_find_row(rows, 1, "sara"), csv_find_row(rows, 1, "reza"))
let ragged = csv_normalize([["a"], ["b", "c"]])
print(ragged[0].join("|"), ragged[1].join("|"))
print(csv_normalize([]).len())
```
```text
Some("ali") None
Some(2) None
a| b|c
0
```

## Reference 179 — Sorted string list and equal runs in `gh.lists`

Two functions that sit next to `sort_int` and `freq_str`:

- `sort_str(xs)` → `[Str]`: sorts strings by code point, not by local alphabet. So `"B"` comes before `"a"` and «دو» before «یک» (the code point of «د» is smaller than «ی»). The sort is stable.
- `runs(xs)` → `[[Str]]`: breaks the list into runs of consecutive equal members. The original order is not touched, so on a sorted list it is the full grouping and on a half-sorted list only equal neighbors form a run. An empty list gives zero runs.

`runs` works with any type (number, string, tuple); equality is the equality of the member type.

```ghoghnoos
import gh.lists

print(sort_str(["b", "a", "B", "a"]).join("/"))
let r = runs(["a", "a", "b", "a"])
print(r.len(), r[0].join(""), r[1].join(""), r[2].join(""))
print(runs([]).len())
```
```text
B/a/a/b
3 aa b a
0
```

## Reference 180 — Text blocks in `gh.strings`: `indent`, `dedent` and `strip_blank_edges`

Three functions for moving multi-line blocks, for example when you nest tutorial text or a table in output:

- `indent(text, n)`: pushes each line with n spaces. The empty line after a trailing newline is not pushed so the text's own trailing newline stays untouched. `n` zero or negative returns the text unchanged.
- `dedent(text)`: takes the smallest common indentation of the non-empty lines off all of them — the same thing editors do with "remove indentation". An empty line that was indented becomes empty and if no line was indented the text comes back unchanged.
- `strip_blank_edges(text)`: takes off empty lines at the start and end and keeps the rest with the same indentation. For cleaning blocks that got extra empty lines because of source code indentation.

All three work right with all three line-ending forms (LF, CRLF and lone CR), because `split_lines` is under them.

```ghoghnoos
import gh.strings

print("[" + indent("a\nb", 2).replace("\n", "|") + "]")
print("[" + dedent("  a\n    b").replace("\n", "|") + "]")
print("[" + dedent("    a\n\n  b").replace("\n", "|") + "]")
print("[" + strip_blank_edges("\n a \n\n").replace("\n", "|") + "]")
```
```text
[  a|  b]
[a|  b]
[  a||b]
[ a ]
```

## Reference 181 — Numeric text in `gh.strings`: `is_digits`, `to_int_or` and `replace_first`

- `is_digits(s)` → `Bool`: true only if the string is non-empty and all its characters are digits — Latin (`0`..`9`), Persian (`۰`..`۹`) or Arabic (`٠`..`٩`). Sign, space and decimal point are not digits, so `"-1"` and `"1٫5"` are false. It is for validation before conversion.
- `to_int_or(s, fallback)` → `Int`: makes the text an integer and anything invalid — a non-digit character, the empty string, only a sign, or a 64-bit overflow — gives `fallback`, not an error. Persian and Arabic digits are accepted and one leading `+` or `-` is allowed; spaces at both ends are taken off. The upper and lower bound is the positive bound, so `-9223372036854775808` also gives `fallback`.
- `replace_first(s, old, new)` → `Str`: replaces only the first match, unlike `replace` which takes all. An empty or unmatched pattern returns the text untouched.

```ghoghnoos
import gh.strings

print(is_digits("۱۲۳"), is_digits("12a"))
print(to_int_or("۱۲", 0), to_int_or("x", 9))
print("[" + replace_first("a b a", "a", "x") + "]")
```
```text
true false
12 9
[x b a]
```

## Reference 182 — Path analysis in `gh.fs`: `path_parts`, `is_root`, `path_common`

Three functions that sit next to `norm_path` and `path_join`, for walking and comparing paths without touching text:

- `path_parts(p)` → `[Str]`: the path's parts after cleaning, without empty parts. `"/a/b/"` becomes `["a", "b"]` and root and the empty path give an empty list. `".."` at the head of a relative path stays, because it is information.
- `is_root(p)` → `Bool`: true only for the root. Because `norm_path` comes first, `"//"` and `"/./"` are root too.
- `path_common(a, b)` → `Str`: the longest common prefix. Parts are compared whole, not character by character, so `"/ab"` and `"/abc"` have no common prefix and the result is `"/"`. If both are absolute the result is absolute and if one is relative the result is relative: `path_common("/a/b", "a/b")` becomes `"a/b"`.

```ghoghnoos
import gh.fs

print(path_parts("/a/b/").join(","))
print(is_root("/"), is_root("/a"))
print("[" + path_common("/a/b/c", "/a/b/d") + "]")
print("[" + path_common("/ab", "/abc") + "]", "[" + path_common("a/b", "a/c") + "]")
```
```text
a,b
true false
[/a/b]
[/] [a]
```

## Reference 183 — Ordered list, definition list and heading in `gh.page`

- `ol(items, cls)` → `Str`: an ordered list. **Unlike** `list`, which takes a ready markup fragment, here each item is text and is escaped before sitting in `<li>` — the same rule as `table`. If an item must itself be safe markup, build the `el` yourself and put it in `list`.
- `dl(pairs, cls)` → `Str`: a definition list. Each pair `(term, definition)` becomes a `<dt>` and a `<dd>` and both are text and get escaped. An empty list of pairs gives `<dl></dl>`.
- `heading(level, text)` → `Str`: a heading. Levels 1 to 6 are accepted and a level out of range is closed to the nearest bound (`0` becomes `h1` and `9` becomes `h6`), not an error. The text is escaped.

An empty `cls` means without attribute, so `<ol>` and `<dl>` without class become exactly what you expect.

```ghoghnoos
import gh.page

print(ol(["a", "<b>"], ""))
print(dl([("a", "1")], ""))
print(heading(0, "z"), heading(6, "<q>"))
```
```text
<ol><li>a</li><li>&lt;b&gt;</li></ol>
<dl><dt>a</dt><dd>1</dd></dl>
<h1>z</h1> <h6>&lt;q&gt;</h6>
```

## Reference 184 — Enumerating and the sliding window in `gh.iter`: `enumerate` and `slide`

Two fresh iterators, again without allocation in each step — the same contract of `gh.iter`: each iterator is a value struct whose `next` gives the pair `(next value, next state)`.

- `enumerate(r)`: attaches a zero-based index to each member of the range and gives the pair `(index, value)`. `for p in enumerate(range(1, 3))` gives `(0, 1)` and `(1, 2)`. An empty range gives nothing.
- `slide(r, k)`: a sliding window of size `k` over the range; each step gives the pair `(start, end)` of the window, both inclusive. `slide(range(0, 5), 3)` gives `(0, 2)` and `(1, 3)` and `(2, 4)`. A range shorter than `k`, or `k` zero and negative, gives nothing; `k` equal to the range's length gives one full window.

To see the window's own members, combine `slide` with an inner `range`: `for p in slide(range(0, 5), 3): for v in range(p.0, p.1 + 1):`

```ghoghnoos
import gh.iter

var acc = ""
for p in enumerate(range(1, 3)):
    acc = acc + str(p.0) + "=" + str(p.1) + " "
print("[" + acc + "]")
acc = ""
for p in slide(range(0, 5), 3):
    acc = acc + str(p.0) + ".." + str(p.1) + " "
print("[" + acc + "]")
acc = ""
for p in slide(range(0, 2), 3):
    acc = acc + "y"
print("[" + acc + "]")
```
```text
[0=1 1=2 ]
[0..2 1..3 2..4 ]
[]
```

## Reference 185 — Match text in `gh.regex`: `regex_find` and `regex_all`

Until today `gh.regex` gave the place of a match (`regex_span` and `regex_spans`) but not the substring itself; these two give it:

- `regex_find(pattern, text)` → `Option[Str]`: the substring of the first (leftmost) match. No match and an invalid pattern both give `None`, not the empty string — so "absent" stays apart from "an empty match".
- `regex_all(pattern, text)` → `[Str]`: the substring of all non-overlapping matches in text order. An empty match (like `x*` on `axb`) gives the empty string and is counted.

Spans are by character code, so Persian text is cut right too: `regex_find("[آ-ی]+", "۱۲۳ سلام دنیا")` gives `"سلام"`.

```ghoghnoos
import gh.regex

print(regex_find("\\d+", "ab42cd"), regex_find("\\d+", "abcd"))
print(regex_all("[a-z]+", "ab 12 cd"))
print(regex_all("x*", "axb").len())
```
```text
Some("42") None
["ab", "cd"]
4
```

## Reference 186 — Range query on sorted maps: `keys_prefix`, `vals_prefix` and `keys_between`

The real advantage of a sorted map is exactly this: you can ask for a range, not only the exact key.

- `keys_prefix(p)` on `SortedStrMap`: the keys starting with the prefix `p`, in ascending order. An empty prefix gives all keys and an unmatched prefix an empty list.
- `vals_prefix(p)`: the values of the same keys, in the same key order — so `keys_prefix(p)[i]` and `vals_prefix(p)[i]` go together.
- `keys_between(lo, hi)` on `SortedIntMap`: the keys in the closed range `[lo, hi]` in ascending order. An empty range gives an empty list and the direction of pairing does not matter.

These also sit on `freq_str` and `freq_int`, because their output is a sorted map.

```ghoghnoos
import gh.collections

let pm = sorted_str_map([("user.name", 1), ("user.age", 2), ("site", 3)])
print(pm.keys_prefix("user."), pm.vals_prefix("user."))
let ri = sorted_int_map([(3, "c"), (1, "a"), (2, "b"), (10, "j")])
print(ri.keys_between(2, 3), ri.keys_between(5, 9).len())
```
```text
["user.age", "user.name"] [2, 1]
[2, 3] 0
```
## Reference 187 — Day of week and day arithmetic in `gh.time`: `weekday_name_fa`, `days_between`, `date_add_days`

The week in Iran starts on Saturday, but `weekday_from_jdn` gives the ISO number (Monday 1, Sunday 7). These two functions take off that difference:

- `weekday_index_fa(d)`: Saturday 0, Sunday 1, …, Friday 6.
- `weekday_name_fa(d)`: the Persian name of the same day.
- `days_between(a, b)`: the count of days from `a` to `b` with sign; positive means `b` is after `a` and `days_between(d, d)` is zero.
- `date_add_days(d, n)`: the date n days later (`n` negative means before); crossing a month, year and February 29 border is automatic.

```ghoghnoos
import gh.time

let d = Date(year: 2026, month: 12, day: 12)
print(weekday_name_fa(d), weekday_index_fa(d), jalali_fa(jalali_from_civil(d.year, d.month, d.day)))
let e = date_add_days(d, 19)
print(e.year, e.month, e.day, days_between(d, e), days_between(e, d))
```
```text
شنبه 0 ۲۱ آذر ۱۴۰۵
2026 12 31 19 -19
```

## Reference 188 — Extension and path depth in `gh.fs`: `has_ext`, `replace_ext`, `path_depth`

`file_ext` gives the extension, but until today there was no way to ask "is it this extension?" and change it:

- `has_ext(p, e)`: comparing with the extension without dot; a hidden name has no extension, so `has_ext(".bashrc", "")` is true.
- `replace_ext(p, e)`: changes the extension. A path without an extension gets it appended (`notes` ⇒ `notes.txt`), the previous one is replaced (`report.fa.md` ⇒ `report.fa.html`) and `""` takes the extension off (`a.gz` ⇒ `a`). The folder is kept.
- `path_depth(p)`: the count of the path's parts after cleaning; root (`/`) and the empty path have zero parts.

```ghoghnoos
import gh.fs

print(has_ext("report.fa.md", "md"), has_ext("report.fa.md", "fa"))
print(replace_ext("report.fa.md", "html"), replace_ext("notes", "txt"))
print(path_depth("/var/log/app/"), path_depth("."))
```
```text
true false
report.fa.html notes.txt
3 0
```

## Reference 189 — Sign and floor of decimals in `gh.numeric`: `dec_neg`, `dec_abs`, `dec_trunc`, `dec_floor`

Four basic operations that until today had to be built by hand:

- `dec_neg(d)`: negation; zero always stays unsigned.
- `dec_abs(d)`: absolute value.
- `dec_trunc(d)`: truncation toward zero; `-2.7` becomes `-2` and `2.7` becomes `2`.
- `dec_floor(d)`: the floor toward minus infinity; `-2.7` becomes `-3` and `2.7` becomes `2`.

```ghoghnoos
import gh.numeric

let price = dec_sub(dec_from_str("1500"), dec_mul(dec_from_str("12.3"), dec_from_str("3")))
print(dec_to_str(price), dec_to_str(dec_floor(price)), dec_to_str(dec_abs(dec_floor(dec_neg(price)))))
```
```text
1463.1 1463 1464
```

## Reference 190 — Chunking and consecutive pairs in `gh.lists`: `chunks`, `pairwise`, `take_last`

Three cuts on a list that until today were built with a hand loop:

- `chunks(xs, n)`: consecutive chunks of `n` members; the last chunk stays shorter and an invalid `n` (zero or negative) gives an empty list.
- `pairwise(xs)`: consecutive pairs; `[a, b, c]` becomes `[[a, b], [b, c]]` and a list shorter than two members has no pair.
- `take_last(xs, n)`: the last n members; `n` bigger than the length gives all the list and an invalid `n` empty.

```ghoghnoos
import gh.lists

print(chunks([1,2,3,4,5], 2))
print(pairwise(["a","b","c"]))
print(take_last([10,20,30,40], 2), take_last([10,20], 9))
```
```text
[[1, 2], [3, 4], [5]]
[["a", "b"], ["b", "c"]]
[30, 40] [10, 20]
```

## Reference 191 — Truncating from the middle and squeezing spaces: `truncate_mid` and `squeeze_space`

`truncate` cuts from the end, but in a path and file name the most important part is usually its end. These two functions solve the same:

- `truncate_mid(s, n)`: n characters from the start and n/2 rounded characters from the end, with "…" between them; text shorter than `n` stays untouched and an invalid `n` gives the empty string.
- `squeeze_space(s)`: turns consecutive space and tab into one space, cuts both ends, but keeps the newline so the paragraph structure does not fall apart.

```ghoghnoos
import gh.strings

print(truncate_mid("کتابخانهٔ استاندارد ققنوس", 14))
print(squeeze_space("  نام    پرونده:   گزارش.md  "))
```
```text
کتابخان…د ققنوس
نام پرونده: گزارش.md
```

## Reference 192 — The thousands separator: `group_digits` and `fa_group` in `gh.unicode`

A large number cannot be read without a separator and until today it had to be grouped by hand three digits at a time:

- `group_digits(n)`: Latin digits with `,` every three digits from the right; the minus sign stays in its place.
- `fa_group(n)`: the same layout with Persian digits and the thousands mark «٬».

```ghoghnoos
import gh.unicode

print(fa_group(1450000), group_digits(9876543))
print(fa_group(-2500))
```
```text
۱٬۴۵۰٬۰۰۰ 9,876,543
-۲٬۵۰۰
```

## Reference 193 — Rule, quote and figure with caption: `hr`, `blockquote`, `figure` in `gh.page`

Three page pieces that until today had to be written raw. All three escape text input and the attributes are escaped too:

- `hr(cls)`: `<hr>` and with a class `<hr class="rule">`.
- `blockquote(text, cite)`: `<blockquote><p>…</p></blockquote>`; with a reference, `<blockquote cite="…">`. The attribute name `cite` was freshly added to the list of allowed attributes.
- `figure(src, alt, caption)`: an image with `alt`; an empty caption means without `figcaption`.

```ghoghnoos
import gh.page

print(hr("rule"))
print(blockquote("کم گفتن، بهتر از بد گفتن است", ""))
print(figure("qa.png", "نمودار آزمون", "شکل ۲ — پوشش آزمون"))
```
```text
<hr class="rule">
<blockquote><p>کم گفتن، بهتر از بد گفتن است</p></blockquote>
<figure><img src="qa.png" alt="نمودار آزمون"><figcaption>شکل ۲ — پوشش آزمون</figcaption></figure>
```

## Reference 194 — Header, body and transposing a table: `csv_header`, `csv_data`, `csv_transpose`

`csv_parse` gives the table, but separating the header and turning the columns around is the work of every day:

- `csv_header(rows)`: the first row; an empty file has no header and gives `[]`.
- `csv_data(rows)`: all rows except the header.
- `csv_transpose(rows)`: swaps row and column up to the widest row; a missing place is filled with the empty string.

```ghoghnoos
import gh.csv

let table = csv_parse("نام,شهر\nعلی,تهران\nسارا,شیراز\n")
print(csv_header(table))
for row in csv_transpose(csv_data(table)):
    print(row)
```
```text
["نام", "شهر"]
["علی", "سارا"]
["تهران", "شیراز"]
```

## Reference 195 — Selecting and searching in a JSON array: `json_select` and `json_find`

`json_map` puts a function on every member; these two select:

- `json_select(j, f)`: the members meeting the condition, as a fresh array; on a non-array node it gives `null` (like `json_map`).
- `json_find(j, f)`: the first member meeting the condition as `Option[Json]`; an empty array or a non-array gives `None`.

Both copy the members, so handling the result does not change the input document.

```ghoghnoos
import gh.json

let users = json_parse("[{\"name\":\"علی\",\"age\":30},{\"name\":\"سارا\",\"age\":17}]").unwrap()
let adults = (u: Json) => json_num(json_path(u, "age").unwrap()) >= 18.0
print(json_write(json_select(users, adults)))
print(json_write(json_find(users, adults).unwrap()))
```
```text
[{"name":"علی","age":30.0}]
{"name":"علی","age":30.0}
```

## Reference 196 — English date names and the day of the year: `weekday_name_en`, `month_name_en`, `day_of_year`

`weekday_name_fa` and `jalali_fa` were for Persian output; an English interface wants the day and month names too:

- `weekday_name_en(d)`: `Monday` to `Sunday`, from the same ISO number.
- `month_name_en(m)`: `January` to `December`; a number outside 1..12 gives the empty string.
- `day_of_year(d)`: the day's number in the Gregorian year, 1 to 365 and in a leap year up to 366.

```ghoghnoos
import gh.time

let d = Date(year: 2026, month: 3, day: 21)
print(month_name_en(d.month), day_of_year(d), weekday_name_en(d))
print(day_of_year(Date(year: 2024, month: 12, day: 31)))
```
```text
March 80 Saturday
366
```

## Reference 197 — Even/odd, sign and ceiling division: `is_even`, `is_odd`, `sign_of`, `div_ceil`

Four small operations needed in every program and until today written by hand:

- `is_even(n)` / `is_odd(n)`: for every integer, including negative; zero is even.
- `sign_of(n)`: negative `-1`, zero `0`, positive `1`.
- `div_ceil(a, b)`: the smallest `q` with `q * b >= a`; division by zero is a run error. Its main use is counting pages.

```ghoghnoos
import gh.math

let items = 47
let page_size = 10
print(div_ceil(items, page_size), is_odd(items), sign_of(-items))
```
```text
5 true -1
```

## Reference 198 — First-match index and dedup by key: `find_index` and `unique_by` in `gh.lists`

`positions` gives all matching indices and `dedup` compares the value itself. Two functions fill the gap between them:

- `find_index(xs, f)`: the index of the first meeting member as `Option[Int]`; absence `None`.
- `unique_by(xs, key)`: the first member of each key stays, in the original order; the key is a string built from the member itself.

A practical note: for an empty list, write its type explicitly (`let empty: [Int] = []`), otherwise the type `T` is not inferred from the empty array.

```ghoghnoos
import gh.lists

let nums = [4, 7, 10]
print(find_index(nums, (n) => n > 5).unwrap(), unique_by(nums, (n) => str(n % 2)))
```
```text
1 [4, 7]
```


## Reference 199 — Text between two marks and taking quotes off: `between` and `strip_quotes` in `gh.strings`

`find` gives only the mark's place and `split_once` returns before and after; to pull out the middle piece these two were added:

- `between(s, open, close)`: the text between the first `open` and the first `close` after it, as `Option[Str]`. An empty mark, an unmatched mark, or no `close` after `open` ⇒ `None`.
- `strip_quotes(s)`: taking one layer of balanced quotes off — `"…"`, `'…'` or `«…»`. Unbalanced quotes and a string shorter than two characters stay untouched and only one layer is taken.

```ghoghnoos
import gh.strings

let url = "https://x.dev/a?b=1"
print(between(url, "://", "/").unwrap(), strip_quotes("«سلام»"))
```
```text
x.dev سلام
```

## Reference 200 — Sorting, renaming a column and dropping empty rows: three fresh `gh.csv` functions

Before this, `gh.csv` read, wrote and took a column but did not change the table. Three functions were added:

- `csv_sort_rows(rows, col, desc)`: sorts the data by column `col` in text order and the header stays on top of all. It is stable (the order of equal rows is kept), a missing cell counts as the empty string and a column out of range or a single-row file comes back untouched.
- `csv_rename_col(rows, i, name)`: changes the name of column `i` only in the header; a place out of range stays unchanged.
- `csv_drop_empty(rows)`: throws away rows whose cells are all empty (the file's empty lines).

The text order is by character, so `سارا` comes before `علی`.

```ghoghnoos
import gh.csv

let rows = [["name", "city"], ["سارا", "یزد"], ["علی", "تهران"]]
print(csv_sort_rows(rows, 0, false), csv_rename_col(rows, 1, "شهر"))
```
```text
[["name", "city"], ["سارا", "یزد"], ["علی", "تهران"]] [["name", "شهر"], ["سارا", "یزد"], ["علی", "تهران"]]
```

## Reference 201 — Checkbox and collapsible section: `checkbox` and `details` in `gh.page`

`gh.page` built a table, list and figure but had no form controls and no collapsible section. Two functions were added:

- `checkbox(label, checked)`: `<label><input type="checkbox" …> label</label>`; the label is escaped and the boolean attribute `checked` comes only when `checked` is true.
- `details(summary, body)`: a collapsible `<details>` section; the summary is text and gets escaped, the body a pre-safe web markup fragment (for example the output of `code_block` or `table`).

For these two, the attribute names `checked`, `selected` and `disabled` were also added to `page`'s allowed list; before this `attr_on("checked")` gave the "invalid attribute name" error.

```ghoghnoos
import gh.page

print(checkbox("قبول قواعد", true))
print(details("بیشتر", code_block("let x = 1", "")))
```
```text
<label><input type="checkbox" checked> قبول قواعد</label>
<details><summary>بیشتر</summary><pre class=""><code>let x = 1</code></pre></details>
```

## Reference 202 — Cumulative sum and pairwise composition: `scan_left` and `zip_with` in `gh.lists`

`inject`/`sum` give only the final result and `zip` leaves the pairs untouched. Two functions fill the gap between them:

- `scan_left(xs, init, f)`: cumulative sum; each output member is the result of applying `f` to the previous value and the current member. The output length equals the input length and `init` is only the seed and does not come in the output.
- `zip_with(a, b, f)`: combines two lists pair by pair with `f` and goes up to the shorter; if one is empty the output is empty.

A practical note: when one of the two lists is empty and its type is not clear from the text, write it explicitly (`let empty: [Int] = []`).

```ghoghnoos
import gh.lists

print(scan_left([1, 2, 3], 0, (a, b) => a + b), zip_with([1, 2], [10, 20], (a, b) => a * b))
```
```text
[1, 3, 6] [10, 40]
```

## Reference 203 — Escaping special pattern characters: `regex_escape` in `gh.regex`

When user text (a name, a number, an address) is given as a pattern to `regex_matches` or `regex_replace`, the dot, star and parentheses in it gain meaning and the result goes wrong or even becomes an invalid pattern. `regex_escape(s)` turns every special character into plain text with `\`.

The list of specials is the same as what this engine understands: `. ^ $ * + ? ( ) [ ] { } | \`

```ghoghnoos
import gh.regex

print(regex_escape("3.14"), regex_replace(regex_escape("."), "a.b", "-"))
```
```text
3\.14 a-b
```

## Reference 204 — Quarter and ISO week: `quarter_of` and `iso_week` in `gh.time`

`day_of_year` gave the day's place in the year but the week and quarter count did not exist:

- `quarter_of(d)`: the quarter of the Gregorian year, 1 to 4 (January..March ⇒ 1).
- `iso_week(d)`: the ISO 8601 week number with Monday as the start of the week. The end of December can be week 1 of the next year and the start of January week 52 or 53 of the previous one — the same rule working calendars and weekly reports use.

```ghoghnoos
import gh.time

print(quarter_of(Date(2026, 4, 1)), iso_week(Date(2026, 12, 10)))
```
```text
2 50
```

## Reference 205 — The longest common start: `common_prefix` and `common_prefix_all` in `gh.strings`

Given two file names or two paths, the frequent question is "from where on do they differ?" The answer is the common starting part:

- `common_prefix(a, b)`: the common starting part of two strings, by character (not byte); if even the first character differs it gives the empty string.
- `common_prefix_all(xs)`: the common start of all the list's strings — the same job the folder tree does for shortening paths. An empty list gives the empty string and one member returns itself.

```ghoghnoos
import gh.strings

print(common_prefix("report-2025", "report-2026"), common_prefix_all(["/var/log/a", "/var/b"]))
print(common_prefix("سلام دنیا", "سلام ایران"), common_prefix_all([]).len())
```
```text
report-202 /var/
سلام  0
```

## Reference 206 — Path hiddenness: `is_hidden` and `visible_paths` in `gh.fs`

In Unix every name starting with "." is hidden, and this rule turns on **every part** of the path, not only the last: `.git/config` is hidden too because it is under a hidden folder. "." and ".." are not path parts, so they are not counted hidden; root and the empty path neither.

- `is_hidden(p)`: the path's hiddenness after cleaning (without looking at the filesystem).
- `visible_paths(xs)`: only visible paths, keeping the input order.

```ghoghnoos
import gh.fs

print(is_hidden(".env"), is_hidden(".git/config"), is_hidden("src/main.gh"))
print(visible_paths([".env", "src/a.gh", ".git/config"]).len())
```
```text
true true false
1
```

## Reference 207 — Paragraph and inline emphasis: `p`, `p_fragment`, `strong` and `em`

Every page is built from paragraphs, but `gh.page` until this cut had no builder for `<p>` and inline emphasis. Both families are needed, because this module's security rests on "raw text or a safe fragment":

- `p(text, cls)`: a paragraph from raw text; the text is escaped, so any input is safe. An empty class writes no attribute, like `table` and `hr`.
- `p_fragment(inner, cls)`: a paragraph from a safe fragment — for putting `strong`, `em` or `link` inside the paragraph.
- `strong(text)` and `em(text)`: inline emphasis; their text is escaped, so put their output in `p_fragment`, not in `p`.

```ghoghnoos
import gh.page

print(p("a & b", ""), p("x", "lead"))
print(p_fragment(strong("مهم") + " و " + em("کج"), ""))
```
```text
<p>a &amp; b</p> <p class="lead">x</p>
<p><strong>مهم</strong> و <em>کج</em></p>
```

## Reference 208 — Cutting columns and adding a row: `csv_select_cols` and `csv_append_row` in `gh.csv`

A big table usually has to be made small or have a fresh row added. Until this cut only one column was read with `csv_column` and adding a row was hand work.

- `csv_select_cols(rows, idxs)`: takes the columns in the same order they come in `idxs`, so the column order can be changed too. A place beyond the row's width gives an empty cell and repeating a place repeats the column.
- `csv_append_row(rows, row)`: adds the fresh row and makes the table width equal to the longest row; short rows are padded with an empty cell instead of staying uneven.

```ghoghnoos
import gh.csv

let t = [["name", "age", "city"], ["رضا", "30", "تهران"], ["سارا", "25"]]
print(csv_select_cols(t, [2, 0]))
print(csv_append_row([["a"]], ["x", "y"]))
```
```text
[["city", "name"], ["تهران", "رضا"], ["", "سارا"]]
[["a", ""], ["x", "y"]]
```

## Reference 209 — Cutting and placing in a list: `split_at` and `insert_at` in `gh.lists`

Cutting a list into two halves and placing a member at a chosen place were two everyday jobs that did not exist: `partition` cuts by condition and `chunks` by size, but cutting at one numeric place did not exist.

- `split_at(xs, i)` → `(before i, from i on)`. The place is accepted from 0 to the length and outside it is closed to both ends, so it never gives an error.
- `insert_at(xs, i, x)` puts the member at the place and closes the place by the same rule.

```ghoghnoos
import gh.lists

print(split_at([1, 2, 3], 1))
print(insert_at([1, 4], 1, 2))
```
```text
([1], [2, 3])
[1, 2, 4]
```

A note on types: the empty list `[]` does not build its type from itself, so if the only list argument is such, you must say its type with `let e: [Str] = []`.

## Reference 210 — Reading and writing a boolean value: `to_bool` and `bool_text` in `gh.strings`

In a config file and environment variable a boolean value comes as text: `true`, `1`, `yes`, `on` and their equals. Until this cut there was no way to read them and every program built the word list itself.

- `to_bool(s)`: ignores spaces at both ends and letter case; `true/1/yes/on` is true and `false/0/no/off` false. Anything else gives `None`, so "بله" or non-empty text is not wrongly counted as true.
- `bool_text(b)`: writes the same word that `json_write` and the config understand.

```ghoghnoos
import gh.strings

print(to_bool(" ON ").unwrap(), to_bool("خیر").is_none())
print(bool_text(false))
```
```text
true true
false
```

## Reference 211 — The month name in Persian: `jalali_month_name` and `month_name_fa` in `gh.time`

Until this cut the month names were only inside `jalali_fa` and `month_name_en`: Persian output of a day had the solar month name, but a program that wanted itself to write «مهر» or «آذر» had no way to that list and had to write the words again.

- `jalali_month_name(m)`: 1 = فروردین to 12 = اسفند, from the same list `jalali_fa` uses.
- `month_name_fa(m)`: the Gregorian month in Persian, 1 = ژانویه to 12 = دسامبر; the Persian counterpart of `month_name_en`.

Both give the empty string outside the range 1 to 12 — the same contract as `month_name_en`.

```ghoghnoos
import gh.time

print(jalali_month_name(7), month_name_fa(1))
print(jalali_month_name(13) == "", month_name_fa(99) == "")
```
```text
مهر ژانویه
true true
```

## Reference 212 — Integer mean and range: `avg_i` and `range_i` in `gh.math`

`sum_i` and `min_i` and `max_i` existed but the mean and the range did not; and `mean`/`median` go through `Float`, so for numbers larger than 2^53 they lose the last digits.

- `avg_i(xs)`: the sum stays in the same `Int` and the division is integer, so a large number comes exactly. The division goes toward zero: `avg_i([-7, 0])` is -3. An empty list gives 0.
- `range_i(xs)`: the largest minus the smallest; for an empty list 0.

```ghoghnoos
import gh.math

print(avg_i([1, 2, 3, 4]), range_i([3, -1, 7]))
print(avg_i([9007199254740993, 9007199254740993]))
```
```text
2 8
9007199254740993
```

## Reference 213 — Trimming lines and spaces: `trim_lines` and `collapse_ws` in `gh.strings`

Text that comes from the clipboard or a data file is full of spaces at both ends of lines and consecutive tabs. `trim_start` and `trim_end` only trim the two ends of the whole text.

- `trim_lines(text)`: trims each line separately and keeps the line structure; a trailing newline stays.
- `collapse_ws(s)`: turns consecutive runs of space and tab into one space and trims both ends; the newline stays untouched, so a multi-line text does not stick together.

```ghoghnoos
import gh.strings

print(trim_lines("  a  \n b\t\n") == "a\nb\n")
print(collapse_ws("  a \t\t b  "))
```
```text
true
a b
```

## Reference 214 — Decimal sum and mean: `dec_sum` and `dec_avg` in `gh.numeric`

`dec_add` added two numbers, but a list of prices or lengths had to be summed by the program itself with a loop; and a decimal mean was written by hand with `dec_div`, where precision and rounding got lost easily.

- `dec_sum(xs)`: sums all members with the same full precision of `dec_add`; an empty list gives 0.
- `dec_avg(xs, places)`: the mean with `places` decimals, rounded half away from zero — the same rule as `dec_div`. An empty list gives 0 (not division by zero).

None of them go through `Float`, so the digits stay sound at any size.

```ghoghnoos
import gh.numeric

print(dec_to_str(dec_sum([dec_from_str("1.5"), dec_from_str("2.25")])))
print(dec_to_str(dec_avg([dec_from_str("1"), dec_from_str("2")], 2)))
print(dec_to_str(dec_avg([], 2)))
```
```text
3.75
1.5
0
```

## Reference 215 — Moving months and age: `date_add_months` and `age_years` in `gh.time`

Moving days with `date_add_days` was simple, but months do not have a fixed length and "January 31 + one month" without a rule reaches March 3. Age too could not be read from subtracting two years, because the month and day of the anniversary matter as well.

- `date_add_months(d, n)`: keeps the day and if it is not in the destination month closes it to that month's last day (`January 31 + 1` = `February 29` in a leap year, `28` in an ordinary year). With negative `n` it goes back.
- `age_years(birth, on)`: full years passed; until the anniversary is reached on `on` it is one year less.

```ghoghnoos
import gh.time

let d = date_add_months(Date(2024, 1, 31), 1)
print(d.year, d.month, d.day)
print(age_years(Date(1990, 6, 15), Date(2020, 6, 14)))
```
```text
2024 2 29
29
```

## Reference 216 — A readable size: `size_human` in `gh.fs`

`size(path)` gave a byte count and for a report and user interface you had to divide and append the unit yourself; rounding was hand work too.

- `size_human(n)`: base 1024 and units `B KB MB GB TB`, one decimal, and the trailing zero is dropped (`1 KB`, not `1.0 KB`).
- Rounding up at a unit border is respected: `1048575` bytes gives `1 MB`, not `1024 KB`.
- Zero and a negative number give `0 B`, because a file size is not negative.

```ghoghnoos
import gh.fs

print(size_human(1536))
print(size_human(1048576))
print(size_human(900))
```
```text
1.5 KB
1 MB
900 B
```

## Reference 217 — Row as a record: `csv_row_map` and `csv_to_maps` in `gh.csv`

With `csv_cell` a cell could be read by column number, but the program code remembered the numbers and broke silently when the columns moved. These two functions turn each row into a "column name → value" map.

- `csv_row_map(header, row)`: the keys are the column names and come sorted. An empty name is ignored, a repeated name keeps the last value, and a shorter row gives the empty string for missing columns.
- `csv_to_maps(header, rows)`: the same for all rows, keeping the order.

```ghoghnoos
import gh.csv

let row = csv_row_map(["name", "age"], ["سارا", "31"])
print(str(row.get("name")))
print(row.len(), row.keys())
```
```text
Some("سارا")
2 ["age", "name"]
```

## Reference 218 — Decimal minimum and maximum: `dec_min` and `dec_max` in `gh.numeric`

`dec_sum` and `dec_avg` summed the list, but for "the most expensive invoice item" or "the cheapest offer" the program itself had to write a loop with `dec_cmp`; and if someone went through `Float`, comparing two close prices went silently wrong.

- `dec_min(xs)`: the smallest member, with the same exact comparison of `dec_cmp`.
- `dec_max(xs)`: the largest member, with the same comparison.
- An empty list gives 0 for both — the same behavior as `dec_sum` and `dec_avg`, so a program summing prices does not have to open `Option`.
- `2.50` and `2.5` are counted equal; scale has no effect in the comparison.

```ghoghnoos
import gh.numeric

let prices = [dec_from_str("12.75"), dec_from_str("9.5"), dec_from_str("10")]
print(dec_to_str(dec_min(prices)), dec_to_str(dec_max(prices)))
print(dec_to_str(dec_min([])), dec_to_str(dec_max([])))
```
```text
9.5 12.75
0 0
```

## Reference 219 — The values of a JSON object: `json_values` and `json_pairs` in `gh.json`

`json_keys` gave the object's keys and `json_items` the array's members; but an object's values had no way. That is, to build a table from a reply whose keys are not known beforehand, you had to take the keys and call `json_get` one by one.

- `json_values(j)`: the values of an object in document order, in step with `json_keys`; each value is copied.
- `json_pairs(j)`: the (key, value) pairs in the same order `json_write` writes — the same `[(Str, T)]` shape that `dl` and `gh.page` tables want.
- A wrong node gives an empty list for both, not an error: an array is empty for `json_values`/`json_pairs` and an object is empty for `json_items` too — each function does only its own job.

```ghoghnoos
import gh.json

let doc = json_parse("{\"a\":1,\"b\":[1,2]}").unwrap()
print(json_keys(doc).join(","), json_values(doc).len())
let prs = json_pairs(doc)
print(prs[0].0, json_write(prs[1].1))
print(json_values(json_null()).len(), json_pairs(doc).len())
```
```text
a,b 2
a [1.0,2.0]
0 2
```

## Reference 220 — All matching rows: `csv_where` and `csv_where_contains` in `gh.csv`

`csv_find_row` gave only the number of the first matching row; for "all residents of Shiraz" or "all rows that have an r in their name" there was no way and every program had to loop over the rows and keep the header apart too.

- `csv_where(rows, c, value)`: the header plus every row whose cell in column `c` is **exactly** `value`, in the same file order.
- `csv_where_contains(rows, c, value)`: the same, but partial matching; an empty `value` brings no row (not all rows).
- A negative column or an empty file gives an empty list; "all rows" without a column has no meaning.
- A row shorter than the requested column never matches and the program gives no error.

```ghoghnoos
import gh.csv

let rows = [["id", "city"], ["1", "شیراز"], ["2", "تهران"], ["3", "شیراز"]]
print(csv_where(rows, 1, "شیراز").len(), csv_where(rows, 1, "قم").len())
print(csv_where_contains(rows, 1, "هر").len(), csv_where(rows, -1, "x").len())
```
```text
3 1
2 0
```

## Reference 221 — Reading command output: `run_text`, `run_lines`, `run_ok` in `gh.process`

`run` gave the pair `[exit code, output]` and every program that wanted only the text or only success had to take `r[1]` itself or read the code string; and "output lines" meant two more steps: breaking the text and dropping the trailing empty line the command itself makes.

- `run_text(command)`: only the output text, without the exit code.
- `run_ok(command)`: was the exit code zero? It does not read the output; empty output is not a reason for success.
- `run_lines(command)`: the output lines, without the exit code and without the trailing empty line; a command with no output gives `[]`, not one empty line.
- All three are unsafe like `run` and must be called in an `unsafe:` block.

```ghoghnoos
import gh.process

unsafe:
    print(run_ok("true"), run_ok("false"))
    print(run_lines("echo a; echo b").len(), run_text("true").len())
```
```text
true false
2 0
```

## Reference 222 — Set algebra: `is_subset`, `is_disjoint`, `symmetric_difference` in `gh.collections`

`Set` had union, intersection and difference; but "are all these permissions issued?" and "do these two label lists overlap nowhere?" had to be written with a hand loop over `to_list()`, and "a member of exactly one" was a combination of union and difference.

- `a.is_subset(b)`: every member of `a` is in `b`; the empty set is a subset of anything.
- `a.is_disjoint(b)`: there is no common member.
- `a.symmetric_difference(b)`: the members that are in exactly one of the two sets.

```ghoghnoos
import gh.collections

let admin = set(["read", "write"])
let viewer = set(["read"])
print(viewer.is_subset(admin), admin.is_subset(viewer))
print(admin.is_disjoint(viewer), set([1, 2]).symmetric_difference(set([2, 3])).to_list().sorted())
```
```text
true false
false [1, 3]
```

## Reference 223 — Shuffling and picking any type: `shuffle` and `pick` in `gh.rand`

`shuffle_i` shuffled only `[Int]`; to shuffle student names, cards or questions the program itself had to write Fisher–Yates. And "one random member" had no way but building an index with `rand_below` and checking the length.

- `shuffle(xs)`: the same algorithm of `shuffle_i` for any type; the input list is not touched and a fresh list with the same members comes back.
- `pick(xs)`: one member with equal probability; an empty list gives `None`.
- For repeatable output, first call `srand_from(seed)`.

```ghoghnoos
import gh.rand

srand_from(7)
let names = ["سارا", "رضا", "مینا"]
print(shuffle(names).len(), names[0])
print(pick(names).is_some(), pick([]).is_none())
```
```text
3 سارا
true true
```

## Reference 224 — Persian comparison and search: `fa_equal` and `fa_contains` in `gh.strings`

`fa_normalize` existed before: it turned Arabic «ي/ك» into Persian «ی/ک», Arabic-Indic digits into Persian and removed the tatweel. But no function called it on both sides of a comparison, so every program comparing user input with stored text had to write `fa_normalize(a) == fa_normalize(b)` itself and search had no way either.

- `fa_equal(a, b)`: the two texts are equal after normalization. "علي كريم" equals "علی کریم" and "٠١" equals "۰۱".
- `fa_contains(haystack, needle)`: is `needle` somewhere in `haystack` after normalization; for text typed with an Arabic keyboard that must be found in stored Persian text.
- An empty `needle` is always true, like `contains`; letter case has no effect (that is the job of `fold_equal`, not normalization).

```ghoghnoos
import gh.strings

print(fa_equal("علي كريم", "علی کریم"), fa_equal("سارا", "سارای"))
print(fa_contains("علی کریمی", "علي"), fa_contains("abc", "AB"))
```
```text
true false
true false
```

## Reference 225 — Grouping by a chosen key: `group_by_str` and `count_by_str` in `gh.collections`

`freq_str`/`freq_int` only counted and their key was the member itself; for "which student is in which city" or "how many orders from each city" every program built the map by hand and kept the groups in a list.

- `group_by_str(xs, key)`: a sorted map from key to the list of members of that key, in arrival order; an empty input gives an empty map.
- `count_by_str(xs, key)`: the same but the value is a count, for any type and any key function — not only strings of one kind.
- The keys in the map are sorted, so walking the groups is stable (`keys()` is always the same order).

```ghoghnoos
import gh.collections

let people = [["سارا", "شیراز"], ["رضا", "تهران"], ["مینا", "شیراز"]]
let by_city = group_by_str(people, (p) => p[1])
print(by_city.keys().join(","), by_city.get("شیراز").unwrap().len())
print(count_by_str(people, (p) => p[1]).get("تهران").unwrap())
```
```text
تهران,شیراز 2
1
```

## Reference 226 — Common end, character count and palindrome: `common_suffix`, `count_char`, `is_palindrome` in `gh.strings`

`common_prefix` and `common_prefix_all` existed before, but a common end had no way: for "what is the common suffix of these files" or "which end do these paths share" every program had to write a loop. Counting one specific character had no way but `split` and `len` either, and for Persian text where characters are multi-byte that went wrong.

- `common_suffix(a, b)`: the longest end both strings finish with; `"report.txt"` and `"notes.txt"` give `".txt"` and strings sharing nothing give the empty string.
- `common_suffix_all(xs)`: the same for all the list's members; an empty list gives the empty string (not an error).
- `count_char(s, ch)`: how many times `ch` comes in `s`; each Persian character is counted as one unit, not one byte.
- `is_palindrome(s)`: is the text its own reverse; spaces are ignored and letter case has no effect, so `"Level"` and `"دود دود"` are both true.

```ghoghnoos
import gh.strings

print(common_suffix("report.txt", "notes.txt"), common_suffix("سارا", "مینا"))
print(count_char("سلام سارا", "ا"), is_palindrome("دود دود"), is_palindrome("سلام"))
```
```text
.txt ا
3 true false
```

## Reference 227 — Removing repeats, runs and the last match: `dedupe`, `group_adjacent`, `find_last` in `gh.lists`

`find_index` gave the first member meeting the condition and its counterpart did not exist; for "the last order of this customer" or "the last error of this log" every program had to reverse the list or write a hand loop. Removing repeats was possible only with `set`, which lost the order, and grouping "equal neighbors" had no way.

- `dedupe(xs)`: keeps the first place of each member and preserves arrival order; unlike `set` the result is a list, not a set.
- `group_adjacent(xs)`: puts equal and consecutive members in one sub-list; `[1, 1, 2, 1]` is three groups, not two, because the last `1` came after `2`.
- `find_last(xs, f)`: the last member meeting the condition, in `Option`; if none, `None`. It is the counterpart of `find_index`, which gives the first.

```ghoghnoos
import gh.lists

print(dedupe([3, 1, 3, 2, 1]))
print(group_adjacent([1, 1, 2, 1]))
print(find_last([4, 9, 6, 7], (x) => x % 2 == 0))
print(find_last([1, 3], (x) => x > 10))
```
```text
[3, 1, 2]
[[1, 1], [2], [1]]
Some(6)
None
```

## Reference 228 — Combinatorial counts: `factorial` and `binomial` in `gh.math`

Every probability report, every binomial test and every count of "how many ways to choose k of n" reaches these two numbers. Before this every program wrote its own factorial loop and accepted the risk of silent overflow too.

- `factorial(n)`: `n!` for `n >= 0`. A negative number is a run error (undefined, not zero). If the result overflows 64 bits it panics too, because `21!` overflows `Int` and a silently wrong number is worse than stopping. `0!` and `1!` are both 1.
- `binomial(n, k)`: `C(n, k)` = the number of ways to choose k members of n. `k` outside `0..n` gives zero (the mathematical convention). The calculation divides at each step, so the intermediates stay small and `C(40, 20)` comes without overflow too.

```ghoghnoos
import gh.math

print(factorial(5))
print(factorial(10))
print(binomial(6, 2))
print(binomial(40, 20))
print(binomial(3, 9))
```
```text
120
3628800
15
137846528820
0
```

## Reference 229 — Decimal power: `dec_pow` in `gh.numeric`

Compound interest, percentage growth, variance and every "how many times if multiplied n times" was writable with `dec_mul` in a loop, but every program wrote its own loop and small mistakes (zero times, large exponent) repeated.

- `dec_pow(base, e)`: `base` to the power `e` with a non-negative integer exponent, exact and without rounding error; the language's decimal multiplication is exact, so `1.05` to the power 12 gives the full number `1.795856326022129150390625`, not a floating-point approximation.
- The algorithm is binary exponentiation: each step halves the exponent and squares the base; for a large exponent a few dozen multiplications suffice.
- A negative exponent is a run error and its message says to use `dec_div`, because `1/x^n` without `places` has no clear definition.

```ghoghnoos
import gh.numeric

let r = dec_from_str("1.035")
print(dec_to_str(dec_pow(r, 10)))
print(dec_to_str(dec_round(dec_pow(r, 10), 2)))
print(dec_to_str(dec_pow(dec_from_str("0.5"), 3)))
```
```text
1.410598760621122182512197265625
1.41
0.125
```

## Reference 230 — Consecutive grouping by key: `chunk_by` in `gh.lists`

`group_adjacent` grouped *equal* and consecutive members. But in real data the grouping criterion is usually not the member itself: even/odd, first letter of a name, a numeric range. So you either walked the list by hand or attached the key to members and then grouped.

- `chunk_by(xs, f)`: consecutive members for which `f` gives one value come in one group; `f` is `Fn(T) -> Str` so any key (number, range, letter) works with one signature.
- The original order is kept and only neighbors group; if the same key returns after a gap it makes a fresh group — exactly the difference of `group_adjacent` from `group_by`.
- An empty list gives `[]` and a single-member list one group.

```ghoghnoos
import gh.lists

let xs = [2, 4, 5, 7, 8, 10, 11]
print(chunk_by(xs, (x) => str(x % 2)))
print(chunk_by(["تهران", "تبریز", "شیراز", "سنندج"], (s) => char_at(s, 0)))
```
```text
[[2, 4], [5, 7], [8, 10], [11]]
[["تهران", "تبریز"], ["شیراز"], ["سنندج"]]
```

## Reference 231 — Percentile with linear interpolation: `percentile` in `gh.math`

`median` gave only the middle point. For "90% of responses are under how many seconds?" or "where are the quartiles?" there was no function and walking a sorted list by hand always has an edge error: with n members the percentile does not fall exactly on a member.

- `percentile(xs, p)`: the percentile `p` from 0 to 100 with linear interpolation between two neighbor ranks, so its number is comparable with any statistics tool using the same method. Formula: with `k = (n-1)·p/100` the value is `s[floor(k)] + (s[ceil(k)] − s[floor(k)])·(k − floor(k))`.
- `p=0` gives the minimum and `p=100` the maximum, `p=25/50/75` the quartiles; `p` outside `[0, 100]` is clamped to the nearest end, not an error.
- It sorts the list itself and does not touch the input; an empty list gives `None` and a single-member list gives that member for every `p`.

```ghoghnoos
import gh.math

let scores = [12.0, 17.0, 21.0, 40.0, 33.0, 25.0, 18.0, 9.0, 29.0, 31.0]
print(percentile(scores, 25.0), percentile(scores, 50.0), percentile(scores, 75.0))
print(percentile(scores, 100.0), percentile(scores, 120.0))
```
```text
Some(17.25) Some(23.0) Some(30.5)
Some(40.0) Some(40.0)
```

## Reference 232 — Sanitizing text for a web document: `escape_markup` in `gh.strings`

`gh.page` had a private `esc` from the start, but anyone building a web document by hand (or filling a `title="..."` attribute with data) had to write escaping again — and that is where `<script>` jumps out of a user name. Now there is one shared public implementation and `gh.page` calls the same, so two versions do not drift apart.

- `escape_markup(s)`: turns all five dangerous characters into entities — `&` to `&amp;`, `<` to `&lt;`, `>` to `&gt;`, `"` to `&quot;`, `'` to `&#39;` — and the rest (Persian, emoji, space) stay untouched. Empty text stays `""`.
- This function builds text, not markup: if you want to build a page, use `gh.page` (`text`, `attr`) which applies this same escaping itself.

```ghoghnoos
import gh.strings

print(escape_markup("Tom & Jerry <3"))
print(escape_markup("<img src=x onerror=alert(1)>"))
```
```text
Tom &amp; Jerry &lt;3
&lt;img src=x onerror=alert(1)&gt;
```

## Reference 233 — The solar calendar: leap, month length and month start in `gh.time`

`gh.time` parsed the solar date, took it to Gregorian and gave the month name too, but someone wanting to build a month table had no way to ask the month length: `jalali_month_len` was private and every program had to write 31/30/29 from memory — and that is where Esfand of a leap year comes one day short.

- `jalali_leap_year(jy)`: does the solar year have 366 days. 1403 is leap, 1404 not.
- `jalali_month_days(jy, jm)`: month length — months 1..6 thirty-one days, 7..11 thirty days, Esfand 29 and in a leap year 30. A month outside 1..12 gives zero.
- `jalali_month_start(jy, jm)`: the month's first day as a Gregorian date, the same point a month table starts from. A month outside 1..12 is a run error.

The correctness was checked outside: 1 Farvardin 1405 equals 21 March 2026 and from 1 Farvardin to 1 Mehr is exactly 6 × 31 = 186 days.

```ghoghnoos
import gh.time

print(jalali_leap_year(1403), jalali_leap_year(1404))
print(jalali_month_days(1403, 12), jalali_month_days(1404, 12), jalali_month_days(1404, 1))
let first = jalali_month_start(1405, 1)
let mehr = jalali_month_start(1405, 7)
print(first.year, first.month, first.day)
print(mehr.year, mehr.month, mehr.day)
print(days_between(first, mehr))
```
```text
true false
30 29 31
2026 3 21
2026 9 23
186
```

## Reference 234 — The Iranian week: `week_start_fa` and `week_end_fa` in `gh.time`

`gh.time` knew the Iranian week (`weekday_index_fa` with Saturday = 0) but did not give its border. Every calendar laying its columns from Saturday had to compute itself what day "three days before Wednesday" is, and right there the start days of months sometimes fell outside the week.

- `week_start_fa(d)`: the Saturday of the same week — equal to `d` minus the day's place in the week.
- `week_end_fa(d)`: the Friday of the same week, always six days after the start.

Both give the same result on any day of the week: Wednesday, Saturday and Friday of one week all reach the same Saturday and Friday, and a weekend crossing a year border moves right too.

```ghoghnoos
import gh.time

let d = Date(year: 2026, month: 12, day: 9)
let a = week_start_fa(d)
let b = week_end_fa(d)
print(weekday_name_fa(a), a.year, a.month, a.day)
print(weekday_name_fa(b), b.year, b.month, b.day)
print(days_between(a, b))
let e = week_start_fa(Date(year: 2026, month: 1, day: 1))
print(e.year, e.month, e.day)
```
```text
شنبه 2026 12 5
جمعه 2026 12 11
6
2025 12 27
```

## Reference 235 — Duration: `duration_parts` and `duration_text_fa` in `gh.time`

`gh.time` gave an instant and a date but not "how long it took". Every report wanting to write "2 hours and 5 minutes" had to write the division and remainder and dropping zero units itself, and separate the Persian digits too.

- `duration_parts(secs)`: four parts `[day, hour, minute, second]`. A negative duration is a run error.
- `duration_text_fa(secs)`: the same parts as Persian text with Persian digits; zero units are dropped and absolute zero is "۰ ثانیه".

```ghoghnoos
import gh.time

print(duration_parts(90061))
print(duration_text_fa(0))
print(duration_text_fa(59))
print(duration_text_fa(3661))
print(duration_text_fa(90061))
```
```text
[1, 1, 1, 1]
۰ ثانیه
۵۹ ثانیه
۱ ساعت و ۱ دقیقه و ۱ ثانیه
۱ روز و ۱ ساعت و ۱ دقیقه و ۱ ثانیه
```

## Reference 236 — Month end and solar date text: `jalali_month_end` and `jalali_text` in `gh.time`

`jalali_month_start` gave the start of the solar month but not its end; every month table had to add the month length itself and subtract one day. The solar date too was built only with an internal function, without leading zeros of month and day.

- `jalali_month_end(jy, jm)`: the last day of the solar month; Esfand of a leap year has 30 days. A month outside 1..12 is a run error.
- `jalali_text(d)`: the solar date in the form «۱۴۰۵/۰۹/۱۸» with two-digit month and day and Persian digits.

```ghoghnoos
import gh.time

let e1 = jalali_month_end(1405, 9)
print(e1.year, e1.month, e1.day)
let e2 = jalali_month_end(1403, 12)
print(e2.year, e2.month, e2.day)
print(jalali_text(Date(year: 2026, month: 12, day: 9)))
print(jalali_text(Date(year: 2026, month: 1, day: 1)))
```
```text
2026 12 21
2025 3 20
۱۴۰۵/۰۹/۱۸
۱۴۰۴/۱۰/۱۱
```

## Reference 237 — Same week and next weekday: `same_week_fa` and `next_weekday_fa` in `gh.time`

`week_start_fa` gave the Saturday of the week, but for "are these two dates in the same week?" and "when is next Saturday?" every program had to count the weekday and take the remainder itself; one mistake in the Saturday/Friday position shifted the week.

- `same_week_fa(a, b)`: whether two dates fall in one Iranian week (Saturday to Friday); the Saturday of both is compared.
- `next_weekday_fa(d, index)`: the first day after `d` with weekday position `index` (0 = Saturday ... 6 = Friday); if `d` itself is that day, it returns seven days later. A position outside 0..6 is a run error.

```ghoghnoos
import gh.time

print(same_week_fa(Date(year: 2026, month: 12, day: 5), Date(year: 2026, month: 12, day: 11)))
print(same_week_fa(Date(year: 2026, month: 12, day: 11), Date(year: 2026, month: 12, day: 12)))
let n0 = next_weekday_fa(Date(year: 2026, month: 12, day: 9), 0)
print(n0.year, n0.month, n0.day)
let n6 = next_weekday_fa(Date(year: 2026, month: 12, day: 9), 6)
print(n6.year, n6.month, n6.day)
```
```text
true
false
2026 12 12
2026 12 11
```

## Reference 238 — Solar day of year and month title: `jalali_day_of_year` and `jalali_month_title` in `gh.time`

`day_of_year` gave the day of the Gregorian year; for a solar year every program had to count from Nowruz itself and be careful with leap years. The month title did not exist either and "مهر ۱۴۰۵" was built by hand.

- `jalali_day_of_year(d)`: the day number in the solar year; from 1 at Nowruz to 365, and 366 in a leap year.
- `jalali_month_title(jy, jm)`: the month title as "مهر ۱۴۰۵". A month outside 1..12 is a run error.

```ghoghnoos
import gh.time

print(jalali_day_of_year(Date(year: 2026, month: 3, day: 21)))
print(jalali_day_of_year(Date(year: 2026, month: 12, day: 9)))
print(jalali_month_title(1405, 7))
```
```text
1
264
مهر ۱۴۰۵
```

## Reference 239 — Textual solar date and reading it: `jalali_text_full` and `jalali_parse_fa` in `gh.time`

`jalali_text` gave the date numerically and reading it with `parse_jalali` accepted only ASCII digits; so "۱۴۰۵/۰۹/۱۸", which the library itself wrote, could not be read back. The textual date ("۱۸ آذر ۱۴۰۵") also had only an internal function.

- `jalali_text_full(d)`: the solar date with the month name and no leading zero, like "۱۸ آذر ۱۴۰۵".
- `jalali_parse_fa(s)`: reads the same numeric form with Persian or Arabic digits ("۱۴۰۵/۰۹/۱۸", "۱۴۰۵-۰۹-۱۸"); it has the validation rules of `parse_jalali`, so month 13 or 31 Azar gives `None`.

```ghoghnoos
import gh.time

print(jalali_text_full(Date(year: 2026, month: 12, day: 9)))
match jalali_parse_fa("۱۴۰۵/۰۹/۱۸"):
    Some(d):
        print(jalali_text(d))
    None:
        print("none")
```
```text
۱۸ آذر ۱۴۰۵
۱۴۰۵/۰۹/۱۸
```

## Reference 240 — Date range and the Iranian week: `dates_between` and `week_dates_fa` in `gh.time`

`days_between` told the distance but not the list of days; every weekly or monthly table had to loop and add day by day itself, with the risk of an endless loop.

- `dates_between(a, b)`: all dates from `a` to `b` including both ends; if `b` is before `a` the list is empty, and more than 3660 days is a run error.
- `week_dates_fa(d)`: the seven dates of the Iranian week that `d` is in, from Saturday to Friday.

```ghoghnoos
import gh.time

let ds = dates_between(Date(year: 2026, month: 12, day: 9), Date(year: 2026, month: 12, day: 12))
print(len(ds))
let wd = week_dates_fa(Date(year: 2026, month: 12, day: 9))
print(len(wd), wd[0].month, wd[0].day, wd[6].month, wd[6].day)
```
```text
4
7 12 5 12 11
```

## Reference 241 — Days of the solar month and its first weekday: `jalali_month_dates` and `jalali_month_first_weekday` in `gh.time`

To build a month table both the month's length and the weekday of its first day are needed, and every program had to work them out itself from `jalali_month_start` and the month's length.

- `jalali_month_dates(jy, jm)`: all days of the solar month, from the first to the end; Esfand of a leap year has 30 days.
- `jalali_month_first_weekday(jy, jm)`: the weekday position of the first day of the month (0 = Saturday ... 6 = Friday), that is, the column the month table starts from.

```ghoghnoos
import gh.time

let md = jalali_month_dates(1405, 9)
print(len(md))
print(md[0].year, md[0].month, md[0].day, weekday_name_fa(md[0]))
print(jalali_month_first_weekday(1405, 9))
```
```text
30
2026 11 22 یکشنبه
1
```

## Reference 242 — Moving solar months and the season: `jalali_month_add` and `jalali_season` in `gh.time`

`date_add_months` worked on Gregorian dates; for "three months after آبان ۱۴۰۵" every program had to count months and carry the year itself. The season name did not exist anywhere either.

- `jalali_month_add(jy, jm, n)`: `n` months forward or back, wrapping the year; the day is always the first, because the target month may have 30 days.
- `jalali_season(jm)`: "بهار" (1..3), "تابستان" (4..6), "پاییز" (7..9), "زمستان" (10..12); a month outside 1..12 is a run error.

```ghoghnoos
import gh.time

let a = jalali_month_add(1405, 12, 1)
print(a.year, a.month, a.day)
let b = jalali_month_add(1405, 1, -1)
print(b.year, b.month, b.day)
print(jalali_season(7))
```
```text
1406 1 1
1404 12 1
پاییز
```

## Reference 243 — Solar age: `age_parts_fa` and `age_text_fa` in `gh.time`

`age_years` gave only whole years; "36 years and 7 months and 17 days" was not in the library and every program had to count solar months itself.

- `age_parts_fa(birth, on)`: three numbers `[year, month, day]` from birth to the reference date, based on the solar calendar; a reference before birth is a run error.
- `age_text_fa(birth, on)`: the same in Persian with Persian digits; a zero part is dropped and the day of birth is "۰ روز".

```ghoghnoos
import gh.time

let ag = age_parts_fa(Date(year: 1990, month: 4, day: 21), Date(year: 2026, month: 12, day: 9))
print(ag[0], ag[1], ag[2])
print(age_text_fa(Date(year: 1990, month: 4, day: 21), Date(year: 2026, month: 12, day: 9)))
```
```text
36 7 17
۳۶ سال و ۷ ماه و ۱۷ روز
```

## Reference 244 — Grouped CSV counting: `csv_group_count` and `csv_distinct` in `gh.csv`

Counting the rows of each city or pulling out unique values is everyday reporting work and was not in the library; every program had to count with `csv_column` and a hand-made list.

- `csv_group_count(rows, col)`: rows of `[value, count]` in order of first appearance; the header is not counted.
- `csv_distinct(rows, col)`: the same unique values, without counts.

```ghoghnoos
import gh.csv

let rows = csv_parse("شهر,تعداد\nتهران,3\nشیراز,1\nتهران,2\nقم,1\n")
print(csv_group_count(rows, 0))
print(csv_distinct(rows, 1))
```
```text
[["تهران", "2"], ["شیراز", "1"], ["قم", "1"]]
["3", "1", "2"]
```

## Reference 245 — The minute unit: `minutes_to_seconds` and `seconds_to_minutes` in `gh.units`

The time unit was not larger than seconds, so every report had to break seconds apart by hand and repeat the same untyped division. Now `Minutes` is a unit too: adding and subtracting it only makes sense with minutes and converting to seconds is explicit.

```ghoghnoos
import gh.units

print(minutes_to_seconds(minutes(2)).value)
print(seconds_to_minutes(seconds(90)).value)
print(seconds_to_minutes(seconds(59)).value)
```
```text
120
1
0
```

Conversion is on `Int` like the other conversions of this module, so seconds to minutes is truncated toward zero (90 seconds is one minute, 59 seconds is zero minutes), not rounded.

## Reference 246 — The hour unit: `hours_to_minutes` and `minutes_to_hours` in `gh.units`

One step above the minute: a periodic report wants hours, and hours back to minutes is truncated like minutes to seconds, not rounded.

```ghoghnoos
import gh.units

print(hours_to_minutes(hours(2)).value)
print(minutes_to_hours(minutes(150)).value)
print(minutes_to_seconds(hours_to_minutes(hours(1))).value)
```
```text
120
2
3600
```

Because all three units belong to one family, their combination stays typed too: one hour to minutes and then to seconds is 3600, with no magic number in the program's code.

## Reference 247 — Fahrenheit and Kelvin: `f_to_k` and `k_to_f` in `gh.units`

These two had no direct path and every program had to take Fahrenheit to Celsius and then to Kelvin itself. Since all these units are on `Int`, a wrong order of the two steps gave no type error and only left a meaningless number; now it is one explicit function.

```ghoghnoos
import gh.units

print(f_to_k(fahrenheit(32)).value)
print(f_to_k(fahrenheit(212)).value)
print(k_to_f(kelvin(373)).value)
print(f_to_k(fahrenheit(-40)).value)
```
```text
273
373
212
233
```

Water at 32 and 212 Fahrenheit reaches 273 and 373 Kelvin, and −40 Fahrenheit is 233 Kelvin. The way back through two steps is truncated: 100 Fahrenheit to Kelvin and then to Fahrenheit is 98, because each step is truncated toward zero.

## Reference 248 — Unique rows and a combined column: `csv_unique_rows` and `csv_join_cols` in `gh.csv`

Two everyday reporting tasks the library did not have: exactly duplicated rows, and a column built from two columns ("name" + "surname").

```ghoghnoos
import gh.csv

let rows = csv_parse("نام,نام خانوادگی,شهر\nعلی,رضایی,قم\nسارا,احمدی,شیراز\nعلی,رضایی,قم\nمریم,کریمی,قم\n")
let u = csv_unique_rows(rows)
print(u.len())
print(csv_join_cols(u, 0, 1, " ", "نام کامل")[3][3])
```
```text
4
مریم کریمی
```

- `csv_unique_rows(rows)`: the header stays and each row keeps its first appearance in the original order; the comparison is cell by cell, not joining with commas (otherwise text that itself has a comma would mix up rows).
- `csv_join_cols(rows, a, b, sep, name)`: the new column goes at the end of the header and every row, and a column outside the range gives an empty cell.

## Reference 249 — Primality and factoring: `is_prime` and `prime_factors` in `gh.math`

The library had no trial division and every program wrote its own version. This version goes up to the square root and is exact, so it never lies for any input.

```ghoghnoos
import gh.math

print(is_prime(97), is_prime(91))
print(prime_factors(360))
print(prime_factors(97))
```
```text
true false
[2, 2, 2, 3, 3, 5]
[97]
```

- `is_prime(n)`: false for `n < 2`; an even number greater than 2 is false; the rest by trial division up to the square root.
- `prime_factors(n)`: factors with repetition from small to large and their product is `n`; for `n < 2` an empty list.

## Reference 250 — Modular power and inverse: `pow_mod` and `mod_inverse` in `gh.math`

Modular exponentiation was not in the library and the straightforward version (`a ** b % m`) overflowed on `Int` with a large exponent. Both functions here use binary exponentiation, so an intermediate number is never larger than `m²`.

```ghoghnoos
import gh.math

print(pow_mod(2, 10, 1000))
print(pow_mod(3, 200, 1000000007))
print(str(mod_inverse(3, 11)), str(mod_inverse(6, 9)))
```
```text
24
136318165
Some(4) None
```

- `pow_mod(base, exp, m)`: a negative base is turned into a positive remainder so the result stays in `[0, m)`; `m ≤ 0` gives zero.
- `mod_inverse(a, m)`: the smallest `x ≥ 0` with `a·x ≡ 1 (mod m)`; if `gcd(a, m) ≠ 1` or `m ≤ 1` there is no inverse and it returns `None`.

## Reference 251 — Divisors: `divisors` and `divisor_count` in `gh.math`

Prime factorization was in the library but the list of divisors was not, and every program wrote its own division loop.

```ghoghnoos
import gh.math

print(divisors(12))
print(divisors(16))
print(divisor_count(12), divisor_count(360))
```
```text
[1, 2, 3, 4, 6, 12]
[1, 2, 4, 8, 16]
6 24
```

- `divisors(n)`: ascending, each divisor once (a perfect square is not repeated); for `n ≤ 0` an empty list.
- `divisor_count(n)`: from prime factorization, for `n = p^a · q^b` it is `(a+1)(b+1)`; for `n ≤ 0` zero and `divisor_count(1) = 1`.

## Reference 252 — Digits of a number: `digits_of` and `digit_sum` in `gh.math`

For checksums, numbering and validation, every program wrote its own division loop.

```ghoghnoos
import gh.math

print(digits_of(1234))
print(digits_of(-507))
print(digit_sum(1234), digit_sum(9999))
```
```text
[1, 2, 3, 4]
[5, 0, 7]
10 36
```

- `digits_of(n)`: digits from left to right of the absolute value (a minus sign does not go into the list); `digits_of(0)` is `[0]`.
- `digit_sum(n)`: the sum of the same digits; `digit_sum(0) = 0`.

## Reference 253 — Masking text in a report: `mask_middle` and `mask_email` in `gh.strings`

A report that prints a phone number and an email in full has leaked data; these two functions do that same masking together and consistently.

```ghoghnoos
import gh.strings

print(mask_middle("09121234567", 4, 2))
print(mask_middle("سلام", 1, 1))
print(mask_email("ali@gmail.com"))
print(mask_email("a@x.com"))
```
```text
0912*****67
س**م
a***@gmail.com
a*@x.com
```

- `mask_middle(s, head, tail)`: the first `head` characters and the last `tail` characters stay and every character between them becomes one `*`; if the text is shorter than `head+tail` it comes back untouched.
- `mask_email(s)`: one character of the part before `@` stays and the rest is `***`; a one-character name is that one character and one `*`. If there is no `@` it behaves like `mask_middle(s, 1, 0)`.

Counting is by character everywhere, not by byte, so Persian text is masked as much as it should be.

## Reference 254 — Binary search and insertion point: `bisect_left_i` and `binary_search_i` in `gh.lists`

There was a sorted list but no binary search; every question scanned the whole list or the program wrote a hand-made loop.

```ghoghnoos
import gh.lists

let xs = [1, 3, 3, 7]
print(bisect_left_i(xs, 3), bisect_left_i(xs, 4))
print(str(binary_search_i(xs, 3)), str(binary_search_i(xs, 4)))
```
```text
1 3
Some(1) None
```

- `bisect_left_i(xs, x)`: the first index where `xs[i] ≥ x`, that is, the insertion point without breaking the order; on an empty list zero.
- `binary_search_i(xs, x)`: the first equal index, or `None`. Both work on a sorted `[Int]` and in `O(log n)`.

## Reference 255 — Decimal ceiling: `dec_ceil` in `gh.numeric`

`dec_trunc` and `dec_floor` existed but the ceiling did not; every financial report had to write its own `ceil` on a string.

```ghoghnoos
import gh.numeric

print(dec_to_str(dec_ceil(dec_from_str("2.7"))))
print(dec_to_str(dec_ceil(dec_from_str("-2.7"))))
print(dec_to_str(dec_ceil(dec_from_str("-0.1"))))
```
```text
3
-2
0
```

The ceiling is built with the same rule as `dec_trunc`: only when the number is positive and the decimal part is nonzero it goes up one unit, so `ceil(x) = −floor(−x)` holds and no decimal digit is rounded.

## Reference 256 — Sum and mean of a numeric column: `csv_sum_col` and `csv_avg_col` in `gh.csv`

Reports always sum or average a numeric column and the library had neither; every program wrote its own loop and string-to-number conversion.

```ghoghnoos
import gh.csv

let rows = csv_parse("شهر,مبلغ\nقم,1200\nتهران,800\nشیراز,x\n")
print(csv_sum_col(rows, 1), csv_avg_col(rows, 1))
let neg = csv_parse("v\n-50\n-101\n")
print(csv_sum_col(neg, 0), csv_avg_col(neg, 0))
```
```text
2000 666
-151 -75
```

- A cell that is not an integer (or is empty) counts as zero, so an `x` in the amount column does not spoil the sum.
- The mean is divided by the number of data rows and the division is truncated toward zero: `−151 ÷ 2 = −75`.

## Reference 257 — Reading an optional value from JSON: `json_get_or` and `json_has_value` in `gh.json`

A configuration always has optional keys and reading each one answered three questions: is it there? is it `null`? and if not, what then? `json_path` left these to the programmer.

```ghoghnoos
import gh.json

let cfg = json_parse("{\"port\":8080,\"host\":\"localhost\",\"db\":null,\"deep\":{\"x\":[7,8]}}").unwrap()
print(json_num(json_get_or(cfg, "port", json_number(1.0))))
print(json_text(json_get_or(cfg, "host", json_string("?"))))
print(json_write(json_get_or(cfg, "missing", json_null())))
print(json_write(json_get_or(cfg, "db", json_string("default"))))
print(json_num(json_get_or(cfg, "deep.x.1", json_number(0.0))))
print(json_has_value(cfg, "port"), json_has_value(cfg, "db"), json_has_value(cfg, "nope"))
print(json_has_value(cfg, "deep.x.1"), json_has_value(cfg, "deep.x.5"), json_has_value(cfg, ""))
```
```text
8080.0
localhost
null
"default"
8.0
true false false
true false true
```

- `json_get_or(j, path, fallback)` treats a missing path and a path reaching `null` the same and gives the fallback — exactly what reading a configuration wants.
- `json_has_value(j, path)` complements `json_has`: `json_has` counts a `null` path as "there", this one does not; an empty path is the document itself, so if the document is not `null` it gives `true`.

## Reference 258 — Picking and dropping the keys of an object: `json_pick` and `json_omit` in `gh.json`

An API response should return only a few fields and never carry `password` and `token`. Building a fresh object by hand means repeating the loop over keys in every project.

```ghoghnoos
import gh.json

let u = json_parse("{\"id\":7,\"name\":\"Sara\",\"role\":\"admin\"}").unwrap()
print(json_write(json_pick(u, ["id", "name"])))
print(json_write(json_pick(u, ["name", "ghost"])))
print(json_write(json_pick(u, ["role", "id"])))
print(json_write(json_omit(u, ["role"])))
print(json_write(json_omit(u, ["nope"])))
print(json_write(json_omit(u, ["id", "name", "role"])))
print(json_write(json_pick(json_parse("[1,2]").unwrap(), ["a"])))
```
```text
{"id":7.0,"name":"Sara"}
{"name":"Sara"}
{"id":7.0,"role":"admin"}
{"id":7.0,"name":"Sara"}
{"id":7.0,"name":"Sara","role":"admin"}
{}
{}
```

- The order of the output keys is the document's own order, not the order of the list you give; in the third line we gave `["role", "id"]` and `id` came first.
- A missing key is ignored in `json_pick` and does nothing in `json_omit`; neither gives an error.
- Both see only the first level and give an empty object on something that is not an object.

## Reference 259 — Sorting with a key: `sort_by_str_key` and `sort_by_int_key` in `gh.lists`

`sort_by` wants a comparator and every time you had to write a `less` lambda. If the order is based on one field, that key is enough — the same thing `unique_by` takes.

```ghoghnoos
import gh.lists
import gh.strings

let people = [["sara", "35"], ["ali", "30"], ["sara", "28"], ["reza", "35"]]
print(sort_by_str_key(people, (r) => r[0]))
print(sort_by_int_key(people, (r) => to_int_or(r[1], 0)))
let empty: [Str] = []
print(sort_by_str_key(empty, (s) => s))
print(sort_by_int_key(["b", "a", "c"], (s) => 0 - ord(s)))
print(sort_by_str_key(["B", "a", "b"], (s) => s))
```
```text
[["ali", "30"], ["reza", "35"], ["sara", "35"], ["sara", "28"]]
[["sara", "28"], ["ali", "30"], ["sara", "35"], ["reza", "35"]]
[]
["c", "b", "a"]
["B", "a", "b"]
```

- Sorting is stable: two "sara" and two 35 keep their original order.
- A string key is in code-point order, so `B` comes before `a`; for Persian alphabetical order normalize the key with `fa_normalize`.
- To go descending give a negative numeric key; `sort_by_str_key` has no descending form because a string key cannot be made negative.
- The key must not itself be a list; it is `Fn(T) -> Str` or `Fn(T) -> Int`.

## Reference 260 — Paging a table: `csv_head` and `csv_tail` in `gh.csv`

Showing a table on screen wants the first few rows and a "last rows" preview wants the last few; in both cases the header must stay, otherwise the columns go nameless.

```ghoghnoos
import gh.csv

let t = [["name", "age"], ["a", "1"], ["b", "2"], ["c", "3"]]
print(csv_head(t, 2))
print(csv_tail(t, 2))
print(csv_head(t, 0))
print(csv_tail(t, 0))
print(csv_tail(t, 10))
print(csv_head(t, 10))
print(csv_head([], 2), csv_tail([], 2))
```
```text
[["name", "age"], ["a", "1"], ["b", "2"]]
[["name", "age"], ["b", "2"], ["c", "3"]]
[["name", "age"]]
[["name", "age"]]
[["name", "age"], ["a", "1"], ["b", "2"], ["c", "3"]]
[["name", "age"], ["a", "1"], ["b", "2"], ["c", "3"]]
[] []
```

- `n` is the number of data rows, not the total number of rows; the header is always there.
- `n` zero or negative gives only the header and `n` larger than the data gives all rows, in the original order.
- An empty table stays empty; not even a header is made.

## Reference 261 — Dropping and transforming a column: `csv_drop_col` and `csv_map_col` in `gh.csv`

A report must not carry the internal column (`id`) and a phone number must be made uniform. Both tasks are on one column, but one drops the column and the other changes its values.

```ghoghnoos
import gh.csv

let t = [["name", "age", "city"], ["a", "31", "tehran"], ["b", "2", "qom"]]
print(csv_drop_col(t, 2))
print(csv_drop_col(t, 0))
print(csv_drop_col([["h1", "h2", "h3"], ["only"]], 2))
print(csv_drop_col(t, 9) == t)
print(csv_map_col(t, 1, (v) => v + "!"))
print(csv_map_col(t, 9, (v) => v) == t)
print(csv_map_col([["h", "s"], ["x"]], 1, (v) => v + "?"))
```
```text
[["name", "age"], ["a", "31"], ["b", "2"]]
[["age", "city"], ["31", "tehran"], ["2", "qom"]]
[["h1", "h2"], ["only"]]
true
[["name", "age", "city"], ["a", "31!", "tehran"], ["b", "2!", "qom"]]
true
[["h", "s"], ["x"]]
```

- `csv_drop_col` drops the column from the header too, otherwise the column names fell one cell behind.
- `csv_map_col` leaves the header alone; it changes only the data rows.
- A column number outside the range or a row shorter than that column stays untouched and neither gives an error.

## Reference 262 — Lines of a text, sorted and reversed: `sort_lines` and `reverse_lines` in `gh.strings`

Comparing two outputs or tidying a report needs the text lines sorted or reversed; working on the whole text with `split_lines` was repeated in every program.

```ghoghnoos
import gh.strings

print(sort_lines("b\na\nc\n") == "a\nb\nc\n")
print(sort_lines("b\na\nc") == "a\nb\nc")
print(reverse_lines("a\nb\nc") == "c\nb\na")
print(reverse_lines("a\nb\n") == "b\na\n")
print(reverse_lines("a\tb") == "a\tb")
print(sort_lines("") == "", reverse_lines("") == "")
print(sort_lines("z\ny\nx\n") == sort_lines("x\nz\ny\n"))
print(sort_lines("b\na") == "a\nb", reverse_lines("1\n2\n3") == "3\n2\n1")
print(sort_lines("b\n\na\n") == "\na\nb\n")
```
```text
true
true
true
true
true
true true
true
true true
true
```

- The trailing newline stays in its place: `sort_lines("b\na\nc\n")` becomes `"a\nb\nc\n"` and the empty line does not jump to the front.
- An empty line in the middle of the text is sorted like any other line, so in `sort_lines("b\n\na\n")` it comes first.
- The comparison order is the same as `sort_str` (code-point); for Persian alphabetical order normalize the key with `fa_normalize`.

## Reference 263 — Cutting a list into roughly equal pieces: `chunk_even` in `gh.lists`

Showing a long list in several columns, or spreading work over several workers, wants the number of pieces, not the piece size. Breaking by a fixed size is already `chunks` and `chunk_all`.

```ghoghnoos
import gh.lists

print(chunk_even([1, 2, 3, 4, 5], 2))
print(chunk_even([1, 2, 3, 4, 5, 6], 3))
print(chunk_even([1, 2, 3], 5))
print(chunk_even([1, 2, 3], 0))
let empty: [Int] = []
print(chunk_even(empty, 2))
print(chunks([1, 2, 3, 4, 5], 2), chunk_all([1, 2, 3, 4], 3))
```
```text
[[1, 2, 3], [4, 5]]
[[1, 2], [3, 4], [5, 6]]
[[1], [2], [3]]
[]
[]
[[1, 2], [3, 4], [5]] [[1, 2, 3], [4]]
```

- `chunk_even` takes the number of pieces; the size difference is at most one and the first pieces have more members.
- `n` zero or negative and an empty list give a list of empty pieces; neither gives an error.
- No empty piece is made: if the number of pieces is more than the number of members, as many pieces as members are made.
- `chunks` takes a fixed size and `chunk_all` also spills the last incomplete piece if it is not full; choosing between them depends on the same question: size or count.

## Reference 264 — Value with a default from an ordered map: `get_or` in `gh.collections`

`get` gives the value in `Option` and for a configuration with an optional key you had to check `is_none` every time. The same pattern as `json_get_or` was needed here on the ordered map too.

```ghoghnoos
import gh.collections

let gm = sorted_str_map([("a", 1), ("b", 2)])
print(gm.get_or("a", 0), gm.get_or("zz", 0), gm.get_or("zz", 9))
let im = sorted_int_map([(10, "x"), (20, "y")])
print(im.get_or(20, "?"), im.get_or(99, "?"), im.get_or(99, ""))
let none: [(Str, Int)] = []
print(sorted_str_map(none).get_or("k", 7))
```
```text
1 0 9
y ? 
7
```

- `get_or(k, fallback)` gives the existing key's value and the default for a missing key; `get` is still for when "absent" must stay separate from "value".
- The default is of the same value type, so it does not change the map's type.
- An empty map gives the default too and does not error.

## Reference 265 — Adding a line to the end of a file: `append_line` in `gh.fs`

Appending to a report file was usually written with `append(path, line + "\n")` and if the edited file had no trailing newline, the new line stuck to the previous line.

```ghoghnoos
import gh.fs

unsafe:
    let fp = "/tmp/gh-fs-342.txt"
    remove(fp)
    print(append_line(fp, "a"), read(fp))
    print(append_line(fp, "b"), read(fp))
    write(fp, "x")
    print(append_line(fp, "y"), read(fp))
    remove(fp)
```
```text
true a

true a
b

true x
y
```

- `append_line` puts the trailing newline itself; if the existing text does not end with a newline it first puts one, so `"x"` and then `"y"` becomes `"x\ny\n"`.
- A missing file is created and a return value of `true` means it was written.
- It is called in an `unsafe` block, like the rest of the file work in `gh.fs`.

## Reference 266 — Leap year and days of the year: `is_leap_year` and `days_in_year` in `gh.time`

On the Jalali side `jalali_leap_year` existed already, but the Gregorian leap-year question every program had to answer itself with the rule "divisible by 4, except centuries, unless by 400" — the same rule that fools 1900.

```ghoghnoos
import gh.time

print(is_leap_year(2000), is_leap_year(1900), is_leap_year(2024), is_leap_year(2023))
print(days_in_year(2024), days_in_year(2023), days_in_year(1900), days_in_year(2000))
print(days_in_year(0), is_leap_year(0))
```
```text
true false true false
366 365 365 366
366 true
```

- 2000 is a leap year (divisible by 400) and 1900 is not (it is a century but not divisible by 400) — the result matches the real calendar.
- Year zero is also counted as a leap year, in line with `civil_from_days`, which is also right for negative years.
- `days_in_year` gives only 365 or 366; to count the days of a month, `date_add_months` and `age_years` are available.

## Reference 267 — Inline image and text: `img` and `span` in `gh.page`

The page builder had `link`, `table` and `p` but no image and no inline piece; building `<img>` by hand means putting user text in an attribute, right where escaping is forgotten.

```ghoghnoos
import gh.page

print(img("/assets/a.png", "نمودار رشد"))
print(img("https://example.com/x.png", "a \"b\" & c"))
print(span("۱۲٪", "delta"), span("<b>", ""))
```
```text
<img src="/assets/a.png" alt="نمودار رشد">
<img src="https://example.com/x.png" alt="a &quot;b&quot; &amp; c">
<span class="delta">۱۲٪</span> <span>&lt;b&gt;</span>
```

- `alt` and the text of `span` are always escaped, so `"a \"b\" & c"` cannot build a fresh attribute.
- An image address like `link` accepts only `http(s)`, `/` or `#`, and any other scheme (like `data:`) gives the error `page: نشانی ناامن`.
- `span` is for a piece of a line; `p` builds a paragraph. An empty class puts no class attribute.

## Reference 268 — Swapping two columns and renaming several columns: `csv_swap_cols` and `csv_rename_cols` in `gh.csv`

The column order of a table is not always what we want: sometimes two columns must trade places and sometimes the header must be read under a new name. `csv_drop_col` dropped a column and `csv_rename_col` changed one name; swapping and renaming several columns together did not exist.

```ghoghnoos
import gh.csv

let t = [["name", "age", "city"], ["a", "31", "tehran"], ["b", "2", "qom"]]
print(csv_swap_cols(t, 0, 2))
print(csv_swap_cols(t, 1, 1) == t, csv_swap_cols(t, 0, 9) == t)
print(csv_swap_cols([["h1", "h2", "h3"], ["only"]], 0, 1))
print(csv_rename_cols(t, [(1, "سن"), (2, "شهر")]))
```
```text
[["city", "age", "name"], ["tehran", "31", "a"], ["qom", "2", "b"]]
true true
[["h2", "h1", "h3"], ["only"]]
[["name", "سن", "شهر"], ["a", "31", "tehran"], ["b", "2", "qom"]]
```

- `csv_swap_cols` swaps two columns in every row, the header too; equal `i` and `j` or an index outside the row returns that row untouched.
- A shorter row that lacks one of the two columns stays completely untouched, not half-swapped.
- `csv_rename_cols` applies the (index, name) pairs one by one to the header; an invalid index is ignored and an empty list of pairs returns the table unchanged.
- The new name goes only to the header and the data rows are not touched, the same rule as `csv_rename_col`.

## Reference 269 — Removing and replacing a member by index: `remove_at` and `replace_at` in `gh.lists`

`insert_at` put a member in a chosen position, but there was no single job for removing a member or changing it in place: you had to split in two with `split_at` and glue back.

```ghoghnoos
import gh.lists

let xs = [1, 2, 3]
print(remove_at(xs, 1), remove_at(xs, 0), remove_at(xs, 2))
print(remove_at(xs, 9) == xs, remove_at(xs, -1) == xs)
print(replace_at(xs, 1, 9))
print(replace_at(xs, 0, 7), replace_at(xs, 9, 7) == xs)
```
```text
[1, 3] [2, 3] [1, 2]
true true
[1, 9, 3]
[7, 2, 3] true
```

- The original list is not touched; both functions return a fresh list, the same rule as `insert_at`.
- A negative or out-of-range index is not an error: `remove_at` returns the list unchanged and `replace_at` changes nothing either.
- Removing the only member gives an empty list and replacing in a one-member list puts the new value in that same member.

## Reference 270 — Repeating a sequence: `cycle` in `gh.iter`

`chain` put two ranges one after another and `rev` reversed the order, but repeating a range a fixed number of times was not there. `cycle` gives the same range `k` times in a row, like going round a short list.

```ghoghnoos
import gh.iter

var acc = ""
for x in cycle(range(0, 3), 2):
    acc = acc + str(x) + " "
print(acc.trim())
print(cycle(range(0, 3), -1).next().0)
var empty = ""
for x in cycle(range(2, 2), 3):
    empty = empty + "s"
print("[" + empty + "]")
```
```text
0 1 2 0 1 2
None
[]
```

- `k` zero or negative gives no member; `next()` is `None`, not an endless loop.
- An empty range stays empty: going round `range(2, 2)` three times builds nothing either.
- Each time the range ends it starts over from its beginning, so `cycle(range(0, 1), 4)` gives four zeros.

## Reference 271 — Spread: `variance_f` and `stdev_f` in `gh.math`

`mean` gave the centre of the data but said nothing about "how spread out they are". The two numbers that say this are variance and its root, standard deviation, and until now they had to be computed with a hand-made loop. `variance_f` is the same as `variance` with a definite result: `variance` gives `None` for an empty list and `variance_f` zero; the implementation of `variance_f` now calls `variance` so the two formulas do not drift apart.

```ghoghnoos
import gh.math

let xs = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]
print(mean(xs))
print(variance_f(xs), stdev_f(xs))
print(variance_f([1.0, 2.0, 3.0]))
print(variance_f([2.0, 2.0, 2.0]), stdev_f([]))
```
```text
Some(5.0)
4.0 2.0
0.6666666666666666
0.0 0.0
```

- The division is by `n`, not `n-1`, that is, population variance; that is why this data gives variance exactly `4.0` and standard deviation `2.0`.
- An empty list gives `0.0`, the same convention as `sum_f`, not `None`.
- Uniform data (`[2.0, 2.0, 2.0]`) has zero spread and a one-member list is always zero.

## Reference 272 — Hypotenuse and exponential: `hypot` and `exp_f` in `gh.math`

`sqrt(x*x + y*y)` overflows in the middle for large numbers, and `exp` was only internal until today; any program that wanted softmax or probability had to write the same calculation again.

```ghoghnoos
import gh.math

print(hypot(3.0, 4.0), hypot(-5.0, 12.0))
print(hypot(0.0, 0.0), hypot(1e200, 1e200) > 1.0e200)
print(exp_f(0.0), exp_f(1.0))
print(round_f(exp_f(-1.0) * 10000.0))
```
```text
5.0 13.0
0.0 true
1.0 2.7182818284590446
3679
```

- `hypot` first divides by the larger one, so it does not overflow even with numbers near the cap; the second line shows this.
- `(0, 0)` has no hypotenuse and gives `0.0`, not an error.
- `exp_f(-1)` is about `0.3679` and multiplied by 10000 and rounded gives `3679`; the same mathematical value `e^-1`.

## Reference 273 — Repeating a list: `repeat_list` and `repeat_each` in `gh.lists`

"Put this pattern three times in a row" and "each colour twice" are two separate jobs and every program wrote its loop again; now both are in lists.

```ghoghnoos
import gh.lists

print(repeat_list([1, 2], 3))
print(repeat_each(["a", "b"], 2))
print(repeat_list([1, 2], 0), repeat_each([1, 2], -1))
print(repeat_list(repeat_each([7, 8], 2), 2))
```
```text
[1, 2, 1, 2, 1, 2]
["a", "a", "b", "b"]
[] []
[7, 7, 8, 8, 7, 7, 8, 8]
```

- `repeat_list` repeats the whole list and `repeat_each` each member; the input order is kept in both.
- A count of zero or negative gives `[]`, not an error.
- Both are generic (`[T]`), so they work on text, numbers and any other type, and chaining them is right too: the last line first repeats each number twice and then repeats that list twice.

## Reference 274 — Logarithm in any base: `ln`, `log2`, `log10` and `log_base` in `gh.math`

The natural logarithm and bases two and ten were in the library but not visible outside it; now all four functions are public and any base comes with `log_base`.

```ghoghnoos
import gh.math

print(ln(1.0), ln(2.718281828459045), ln(10.0))
print(log2(1024.0), log10(1000.0))
print(log_base(8.0, 2.0), log_base(81.0, 3.0), log_base(0.125, 2.0))
print(log_base(5.0, 1.0) != log_base(5.0, 1.0))
```
```text
0.0 1.0 2.302585092994046
10.0 2.9999999999999996
3.0 4.0 -3.0
true
```

- `ln(e)` is exactly `1.0` and `ln(1)` is exactly `0.0`; `log2` gives exact powers of two (`log2(1024) = 10.0`).
- `log10(1000)` is one last-digit unit less than `3.0` (`2.9999999999999996`); floating-point division has such a one-digit error and for comparison you must measure the difference with `abs_f`.
- `log_base(x, b)` is the same as `ln(x) / ln(b)`; base `1` or `0` and a non-positive input have no mathematical answer and give `NaN` — the last line shows this with its own `!=`, because no `NaN` equals itself.

## Reference 275 — Short Persian number: `short_fa` in `gh.numeric`

For showing a view count, size or amount in a small card, the full number takes too much room; `short_fa` gives the same number with a Persian unit and one decimal place.

```ghoghnoos
import gh.numeric

print(short_fa(0), short_fa(999), short_fa(1000))
print(short_fa(12000), short_fa(12500), short_fa(999499))
print(short_fa(1250000000))
print(short_fa(-45000), short_fa(999999))
```
```text
۰ ۹۹۹ ۱ هزار
۱۲ هزار ۱۲٫۵ هزار ۹۹۹٫۵ هزار
۱٫۳ میلیارد
−۴۵ هزار ۱ میلیون
```

- Below a thousand it is the same as `num_fa` (with thousands separator and Persian digits); from a thousand up a unit comes: thousand, million, billion, trillion.
- The decimal digit is rounded with integer arithmetic, so `۱۲۵۰۰` is exactly "۱۲٫۵ هزار" and no floating-point error comes in; if the decimal digit becomes zero it is not written.
- Rounding can carry the unit up: `۹۹۹۹۹۹` becomes "۱ میلیون", not "۱۰۰۰ هزار". A negative takes the same "−" sign and large amounts up to a trillion are covered.

## Reference 276 — Real sign, linear middle and smooth step: `sign_f`, `lerp_f`, `smoothstep` in `gh.math`

Three small functions that are constantly needed in animation, normalization and comparing real numbers and were not in the library: `sign_i` existed but its real counterpart did not.

```ghoghnoos
import gh.math

print(sign_f(-7.5), sign_f(0.0), sign_f(0.25))
print(lerp_f(10.0, 20.0, 0.0), lerp_f(10.0, 20.0, 1.0), lerp_f(10.0, 20.0, 0.25))
print(lerp_f(10.0, 10.0, 0.7), lerp_f(0.0, 100.0, -0.5))
print(smoothstep(0.0, 2.0, 1.0), smoothstep(0.0, 2.0, 5.0), smoothstep(0.0, 2.0, -3.0))
```
```text
-1.0 0.0 1.0
10.0 20.0 12.5
10.0 -50.0
0.5 1.0 0.0
```

- `sign_f` has the same convention as `sign_i`: negative `−۱`, zero `۰`, positive `۱`; and because `NaN` has no sign, it itself gives `NaN` (not zero).
- `lerp_f(a, b, t)` is exactly `a` at `t=0` and exactly `b` at `t=1`, and extrapolates outside `[0,1]`: `lerp_f(0, 100, −0.5) = −۵۰`. Its formula is `b + (a − b)·(1 − t)` so that it gives no rounding error even when `a == b`.
- `smoothstep(e0, e1, x)` takes the input into `[0,1]` and smooths it with the curve `3t² − 2t³`: the middle of the range is `۰٫۵`, above `e1` one and below `e0` zero. If `e0 == e1` it has no answer and gives `NaN`.

## Reference 277 — Prefix/suffix in a list and prefix covering: `starts_with_any`, `ends_with_any`, `cover_prefix` in `gh.strings`

Choosing a file format, detecting an allowed path and shortening a list of names all have one question: "does this string start/end with one of these?" `starts_with` and `ends_with` were single-value, but there was no help for a list and every program wrote its own loop.

```ghoghnoos
import gh.strings

let exts: [Str] = [".doc", ".pdf"]
print(starts_with_any("report.pdf", ["img_", "report"]))
print(starts_with_any("report.pdf", exts))
print(ends_with_any("report.pdf", exts))
print(cover_prefix(["readme.md", "readme.txt"], 9) == "")
print(cover_prefix(["readme.md", "readme.txt", "readme"], 6))
print(cover_prefix(["readme.md", "readme.txt"], 7))
```
```text
true
false
true
true
readme
readme.
```

- An empty list gives `false` in both functions; an empty prefix in the list is `true` because every string starts with empty (the same convention as the existing `starts_with`).
- Checking starts from the first member and the first match returns, so if you want the "shortest" or "longest" prefix, sort the list yourself.
- `cover_prefix(xs, min_len)` gives the longest common start of all members and returns an empty string if it is shorter than `min_len`: it is the strict version of `common_prefix_all`. With `min_len = 0` it always gives the same common start and for an empty list it is `""`.

## Reference 278 — Splitting fully and joining with a separator: `split_all` and `join_with` in `gh.strings`

`split_once` gave only two pieces and was not enough for CSV or multi-part paths; every program wrote its own splitting loop and made mistakes on a multi-character or empty separator. `join_with` is the pair of splitting: `split_all` breaks and `join_with` glues back with any separator.

```ghoghnoos
import gh.strings

print(split_all("red,green,,blue", ","))
print(split_all("a::b::c", "::"))
print(join_with(["1402", "03", "15"], "-"))
print(join_with(split_all("x::y::z", "::"), "+"))
```
```text
["red", "green", "", "blue"]
["a", "b", "c"]
1402-03-15
x+y+z
```

- An empty piece between two separators is kept (`"red,green,,blue"` has four members), because dropping it shifts the CSV column count.
- An empty string gives one empty member (`[""]`), and an empty separator does not split the string: `split_all("abc", "")` is the same `["abc"]`.
- A multi-character separator like `"::"` works right and goes left to right; `join_with` gives `""` on an empty list and puts the separator only between members.
- `join_with` takes the place of `text_join` for any separator; `text_join` is private and glues with a space.

## Reference 279 — Directed graph and its traversals: `gh.graph`

Until today any program with a graph wrote the queue, the seen set and the degree count itself and made mistakes in two places: an out-of-range neighbour and a duplicate edge. `gh.graph` takes the graph as an adjacency list: a list of length n whose member i is the ids of the neighbours of node i. Duplicate edges and loops are allowed and are counted as written; each function builds a fresh list and does not touch the input graph.

```ghoghnoos
import gh.graph

var e0: [Int] = []
# 0→1، 0→2، 1→3، 2→3 و گرهٔ ۴ تنها
let g = [[1, 2], [3], [3], e0, e0]
print(edge_count(g), edges_of(g))
print(bfs_dist(g, 0))
print(dfs_order(g, 0))
print(components_of(g))
print(is_connected(g))
match topsort(g):
    Some(order):
        print("topo", order)
    None:
        print("topo: cycle")

let cyc = [[1], [2], [0]]
match topsort(cyc):
    Some(order):
        print("topo", order)
    None:
        print("cycle: no order")
```
```text
4 [[0, 1], [0, 2], [1, 3], [2, 3]]
[0, 1, 1, 2, -1]
[0, 1, 3, 2]
[[0, 1, 2, 3], [4]]
false
topo [0, 4, 1, 2, 3]
cycle: no order
```

- `bfs_dist(adj, start)` is the shortest edge distance from `start` and an unreachable node gets -1; node 4 is alone, so it got -1. The traversal is level by level with a queue and "each node once in the queue", so its cost is O(n + edges).
- `bfs_order(adj, start)` gives the same level-by-level traversal as a list of nodes; an invalid `start` gives an empty list.
- `dfs_order` works with a stack and sees the smaller neighbour earlier (`[0, 1, 3, 2]`), because it puts the nodes on the stack from last to first.
- `components_of` takes the edges as undirected and returns each component sorted; each node appears exactly once. `is_connected` means "one component" and is `true` for an empty graph.
- `topsort` gives `None` if there is a cycle (the `cyc` graph), otherwise an order in which every edge u→v puts u before v; a node with no edges like 4 takes an early place and the order is not unique.
- A node outside the graph is not an error: `deg_out` zero, `neighbors_of` an empty list and `bfs_dist` all -1; `bad_edges` is the count of invalid neighbours so a broken input is found before traversing.
- `has_edge(adj, u, v)` says whether the direct edge u→v is there; `u` outside the graph gives `false` and a duplicate neighbour is "there" too.

The invariants of the graph can be checked on random graphs: a topological order must put every edge in the right direction, and every output neighbour of a reachable node must itself be reachable. Twenty 8-node graphs with a fixed seed, each pair with probability one quarter:

```ghoghnoos
import gh.graph
import gh.rand

srand_from(20261212)
var cycles = 0
var bad = 0
var i = 0
while i < 20:
    var adj: [[Int]] = []
    var u = 0
    while u < 8:
        var row: [Int] = []
        var v = 0
        while v < 8:
            if u != v and rand_below(100) < 25:
                row.push(v)
            v = v + 1
        adj.push(row)
        u = u + 1
    match topsort(adj):
        Some(order):
            var pos: [Int] = []
            var k = 0
            while k < 8:
                pos.push(-1)
                k = k + 1
            var t = 0
            while t < 8:
                pos[order[t]] = t
                t = t + 1
            for e in edges_of(adj):
                if not (pos[e[0]] < pos[e[1]]):
                    bad = bad + 1
        None:
            cycles = cycles + 1
    i = i + 1
print("cycles", cycles, "bad", bad)
```
```text
cycles 13 bad 0
```

## Reference 280 — From cycles to paths: `has_cycle`, `path_between`, `reverse_adj` and `in_deg`

The only graph questions in programs do not end with "does it have a cycle?" and "what path goes from this node to that one?". Four new functions work on the same adjacency list and keep the same rule of Reference 279: an invalid neighbour (negative or larger than the node count) is not an error in any of them.

```ghoghnoos
import gh.graph

var e0: [Int] = []
# 0→1، 0→2، 1→3، 2→3
let g = [[1, 2], [3], [3], e0]
print(in_deg(g, 3), in_deg(g, 0), in_deg(g, 6))
print(reverse_adj(g))
print(has_cycle(g))
print(path_between(g, 0, 3))
print(path_between(g, 3, 0))
print(path_between(g, 2, 2))
let cyc = [[1], [2], [0]]
print(has_cycle(cyc))
let bad = [[1, 7], e0]
print(has_cycle(bad))
```
```text
2 0 0
[[], [0], [0], [1, 2]]
false
[0, 1, 3]
[]
[2]
true
false
```

- `in_deg(adj, v)` is the count of edges reaching `v`: node 3 has two incoming edges and node 0 has none. Loops and duplicate edges are counted as written, and `v` outside the graph gives zero.
- `reverse_adj(adj)` is the same graph with the edges turned around: every edge u→v becomes v→u in the output and the neighbour order is by the source node number, so the output is predictable from the input. That is why `in_deg(adj, v)` is the same as `deg_out(reverse_adj(adj), v)`.
- `has_cycle(adj)` counts the in-degree and removes zero-in-degree nodes one after another; if the number removed stays less than the number of nodes, there is a cycle. An invalid neighbour is not counted, so the `bad` graph is not counted as having a cycle while `topsort` gives `None` for it — `None` in `topsort` means both "cycle" and "bad edge", but `has_cycle` says only cycle.
- `path_between(adj, src, dst)` gives the shortest edge path, from source to target. It is level-by-level traversal and keeps the previous node of each node, then goes back from the target to the source and fixes the order. Between two equal-length paths, the one whose smaller neighbour was seen earlier comes; that is why `0→3` chose the first of `[0, 1, 3]` and `[0, 2, 3]`.
- No path, source or target outside the graph, all three give an empty list; telling them apart with `path_between` is not possible and if needed, call `bad_edges` before calling it. `src` equal to `dst` gives one node (`[2]`), because a path of length zero is a path.

## Reference 281 — Weight on an edge: `wdist`, `wpath`, `path_weight` and `weight_at`

So far every edge was one step. In most real graphs an edge has a cost and the shortest path is not the one with the fewest edges. A weighted graph is the same adjacency list plus a parallel list: `ws[u][i]` is the weight of the i-th edge of node u.

```ghoghnoos
import gh.graph

var e: [Int] = []
var ew: [Int] = []
# 0→1 وزن ۷، 0→2 وزن ۲، 1→3 وزن ۱، 2→3 وزن ۵
let g = [[1, 2], [3], [3], e]
let ws = [[7, 2], [1], [5], ew]
print(wdist(g, ws, 0))
print(wpath(g, ws, 0, 3))
print(path_weight(g, ws, [0, 1, 3]), path_weight(g, ws, [0, 2, 3]))
print(path_weight(g, ws, [3, 0]))
print(wdist(g, [[7, -2], [1], [5], ew], 0))
print(wpath(g, ws, 0, 0), wdist(g, ws, 9))
print(has_negative_weight(ws), weight_at(ws, 9, 0))
```
```text
[0, 7, 2, 7]
[0, 2, 3]
8 7
-1
[]
[0] []
false 0
```

- `wdist(adj, ws, src)` gives the cost of the least path from `src` to each node and `-1` means unreachable. Node 3 has two ways: `0→1→3` with cost 8 and `0→2→3` with cost 7, so the value 7 is right — right where `path_between` returns the two-edge path ignoring weight.
- `wpath(adj, ws, src, dst)` gives the same path with its nodes: `[0, 2, 3]`. `src` equal to `dst` gives one node, outside the graph or no path gives an empty list.
- `path_weight(adj, ws, path)` sums the cost of a given path and gives `-1` if an edge of the path is not in the graph (`[3, 0]` because there is no edge from 3 to 0). A single node has cost zero. This function says nothing about being shortest.
- `weight_at(ws, u, i)` is the weight of the i-th edge of node u; a node or index outside the range gives zero. If `ws` for a node is shorter than its neighbours, the weightless edges count as zero not an error, so a weightless graph is the same graph with zero weight.
- `has_negative_weight(ws)` is a guard: this algorithm is right only with non-negative weight. If a weight is negative `wdist` and `wpath` give an empty list, because the answer in that case is a lie; the sample input with `-2` shows this.
- Compared with the previous cut: `has_cycle` and `path_between` ignore an invalid neighbour, and these four functions do too; none of them errors on a broken graph.

## Reference 282 — Ready-made counters: `down`, `repeat_value` and `fib` in `gh.iter`

The `gh.iter` protocol wants one thing only: any type that has a `next(self) -> (Option[T], Self)` method is iterable. So far ranges and cycles were built; three common counters were added the same way and all three are lazy: no list is built in memory and each step gives only the next state.

```ghoghnoos
import gh.iter

var ds: [Int] = []
for x in down(3, 0):
    ds.push(x)
print(ds)

var de: [Int] = []
for x in down(0, 3):
    de.push(x)
print(de)

var rs: [Int] = []
for x in repeat_value(7, 3):
    rs.push(x)
print(rs)

var fs: [Int] = []
for x in fib(8):
    fs.push(x)
print(fs)

let it = down(2, 0)
let s1 = it.next()
let s2 = s1.1.next()
let s3 = s2.1.next()
let s4 = s3.1.next()
print(s1.0, s2.0, s3.0, s4.0)
```
```text
[3, 2, 1, 0]
[]
[7, 7, 7]
[0, 1, 1, 2, 3, 5, 8, 13]
Some(2) Some(1) Some(0) None
```

- `down(a, b)` counts from `a` to `b` and both ends are in the sequence, so `down(3, 0)` has four members. If `a` is smaller than `b` the sequence is empty — unlike `range`, which works out the direction itself, here you say the direction.
- `repeat_value(v, n)` gives the value `v` `n` times. `n` zero or negative is an empty sequence, not a negative value repeated forever.
- `fib(n)` is the first n terms of the Fibonacci sequence starting with 0 and 1: `fib(8)` gives `[0, 1, 1, 2, 3, 5, 8, 13]`. Only two terms are kept in the state, so memory does not grow with n — that is what "lazy" means.
- The `next` method can be called without a loop too: each call gives the pair `(Option[Int], iterable)`, the current value and the next state. The last line of the sample shows this: three `Some` and then `None`, which is the end of the sequence.
- Why these three: counting down and generating Fibonacci terms were written with a hand-made loop until now and had no ready iterable; `repeat_value` is not the same as `cycle` either, because `cycle` loops a range and this one repeats one value a fixed number of times.


## Reference 283 — Int boundaries: `checked_*`, `wrapping_*` and `saturating_*` in `gh.int`

`Int` in GhOghNOOS is 64-bit binary and its ordinary arithmetic has a boundary. The point that became clear by measuring: ordinary addition and multiplication give a run-time error when crossing the boundary — "سرریز عدد صحیح" — and close the program; it is not a silent wrap. So if you want the result to wrap or saturate, you must ask for it: `gh.int` has three families for this.

```ghoghnoos
import gh.int

print(checked_add(INT_MAX_64, 1))
print(checked_mul(4611686018427387904, 2))
print(wrapping_add(INT_MAX_64, 1))
print(wrapping_mul(INT_MAX_64, 2))
print(saturating_add(INT_MAX_64, 5))
print(saturating_sub(INT_MIN_64, 5))
print(wrapping_neg(INT_MIN_64))
```
```text
None
None
-9223372036854775808
-2
9223372036854775807
-9223372036854775808
-9223372036854775808
```

- `checked_add`, `checked_sub`, `checked_mul` and `checked_neg` give the result in `Option[Int]`: `Some` if it stays in range, otherwise `None`. The check is always before the operation and by comparison so the check itself does not overflow.
- `wrapping_add`, `wrapping_sub`, `wrapping_mul` and `wrapping_neg` wrap modulo 2^64 like hardware: `INT_MAX_64 + 1` becomes `INT_MIN_64` and `INT_MAX_64 × 2` becomes `-2`. The modular product is done bit by bit by doubling, so no addition in it overflows.
- `saturating_add`, `saturating_sub` and `saturating_mul` stick to the nearest boundary: larger than `INT_MAX_64` becomes `INT_MAX_64` and smaller than `INT_MIN_64` becomes `INT_MIN_64`.
- The two constants `INT_MAX_64` and `INT_MIN_64` are in this module too. The number `-9223372036854775808` cannot be written directly (the error "عدد صحیح خیلی بزرگ است"), because the number is parsed before the sign is applied; the constant `INT_MIN_64` solves this once and for all.
- `checked_mul` writes no multiplication at all: the absolute values are multiplied with a capped sum and the exact negative boundary 2^63 is checked with division and remainder. The only negative product that fits in range is `INT_MIN_64` itself: `-4611686018427387904 × 2` becomes `Some(INT_MIN_64)` but the same value with a positive sign is `None`.
- `is_pow2` and `next_pow2` were already in `gh.math` and are not repeated in this module.


## Reference 284 — Aligned text table: `gh.table` and Persian text alignment

Laying out rows with `\t` falls apart on Persian text, because each character is one cell but its display width is not the same. `gh.table` measures width by character count, right-aligns a numeric column and separates the header with a dash line.

```ghoghnoos
import gh.table

fn main():
    let head: [Str] = ["شهر", "بازدید", "نرخ"]
    let rows: [[Str]] = [
        ["تهران", "1200", "0.5"],
        ["شیراز", "80", "1.25"],
        ["قم", "—", "0.9"],
    ]
    print(render_table(head, rows))
    print(numeric_cols(rows))
    print(looks_number("۱۲"))
    print(looks_number("12a"))

main()
```
```text
شهر   | بازدید |  نرخ
---------------------
تهران |   1200 |  0.5
شیراز |     80 | 1.25
قم    |      — |  0.9
[false, true, true]
true
false
```

- `render_table(head, rows)` lays out the header left-aligned and a numeric column right-aligned; the dash line has the same width as those columns. `render_table_sep(head, rows, ",")` does the same with any separator and each separator character becomes one dash in the dash line.
- `numeric_cols(rows)` says which column is numeric: every non-empty cell must be a number. An empty cell and a dash ("-" or "—") are not counted; in the sample, the second column is still numeric with one "—".
- `looks_number` accepts a number with both Latin and Persian digits: decimal point "." or "٫", thousands separator "," or "٬", and one sign at the start. Two decimal points, a letter inside the number, and a separator at the end are rejected.
- A row shorter than the header is filled with empty cells and the table cuts off no cell; to shorten a cell cut the text yourself before giving the table.

## Reference 285 — Table in a limited width: `render_table_capped`, `truncate_cell` and `shrink_widths`

A full table breaks in a narrow terminal. `render_table_capped` keeps the width in the given budget: the longest column is shortened one by one until the sum of the columns with separators fits the budget, and a longer cell is cut with "…".

```ghoghnoos
import gh.table

fn main():
    let head: [Str] = ["محصول", "قیمت", "توضیح کوتاه"]
    let rows: [[Str]] = [
        ["لپ‌تاپ حرفه‌ای", "12500000", "برای کار سنگین و رندر"],
        ["ماوس", "450000", "بی‌سیم و بی‌صدا"],
    ]
    print(render_table_capped(head, rows, 34, 4))
    print(truncate_cell("لپ‌تاپ حرفه‌ای", 9))
    print(shrink_widths([5, 4, 4], 10, 3, " | "))

main()
```
```text
محصول      |     قیمت | توضیح کوت…
----------------------------------
لپ‌تاپ حر… | 12500000 | برای کار …
ماوس       |   450000 | بی‌سیم و …
لپ‌تاپ ح…
[3, 3, 3]
```

- `render_table_capped(head, rows, max_width, floor_w)` takes `floor_w` as the width floor of every column. If the budget is less than the sum of the floors the floor breaks and the table is wider than the budget; shortening a cell is better than dropping a column.
- `truncate_cell(s, w)` brings the cell to `w` characters and puts "…" in place of the last character; for `w` equal to 1 only "…" remains and for `w` zero empty text. The result's width is never more than `w`.
- `shrink_widths(ws, budget, floor_w, sep)` and `total_width(ws, sep)` are tools for the same job without building a table; `total_width` counts the separators too (`[5,4,4]` with `" | "` ← 19).
- `render_kv(pairs)` is a two-column "key | value" table for settings and summaries.

## Reference 286 — Set operations: `gh.sets`

A set in GhOghNOOS is a list without repeats in a stable order, not a hash structure. Union keeps the order of `a` and brings the new members of `b` in the same order after it; intersection and difference have the order of `a`.

```ghoghnoos
import gh.sets

fn main():
    let a: [Int] = [1, 2, 2, 3, 5]
    let b: [Int] = [2, 4, 5, 5]
    print(union(a, b))
    print(intersect(a, b))
    print(difference(a, b))
    print(sym_diff(a, b))
    print(subset_of([2, 3], a))
    print(same_set([3, 2, 2, 1, 5], a))

main()
```
```text
[1, 2, 3, 5, 4]
[2, 5]
[1, 3]
[1, 3, 4]
true
true
```

- `union`, `intersect`, `difference` and `sym_diff` return without repeats: a repeat in the input has no effect on the output.
- `subset_of`, `disjoint` and `same_set` are boolean questions; `same_set` ignores order and repeats and checks only unique members.
- `has_member` and `count_in` are the base tools; equality is by `==`, so for Persian text first apply `fa_normalize` to both sides so "علي" and "علی" become one.
- An empty list must be typed (`let empty: [Int] = []`): an untyped empty list does not fit `union` and gives an analysis error.

## Reference 287 — Working with bits: `gh.bits`

An integer in GhOghNOOS is 64-bit two's complement. `gh.bits` puts readable names on the same jobs and keeps things short where building a number by hand is needed: instead of `(1 << 5) | (1 << 2)` you write `bit_set(bit_set(0, 5), 2)`.

```ghoghnoos
import gh.bits

fn main():
    let mask = bit_set(bit_set(0, 5), 2)
    print(bin_text(mask))
    print(bits_on(mask))
    print(gray_code(5))
    print(gray_decode(gray_code(5)))
    print(hex_text(48879))
    print(trailing_zeros(40))
    print(leading_zeros(1))
    print(bit_at(mask, 5))
    print(bit_toggle(mask, 2))
    print(bit_clear(mask, 2))
    print(parse_hex("0xbeef") == Some(48879))

main()
```
```text
100100
2
7
5
beef
3
63
true
32
32
true
```

- A bit index outside 0..63 reads `false` and has no effect on write: the number comes back untouched; `shl` and `shr` with a negative count do not touch the number either.
- `trailing_zeros(0)` and `leading_zeros(0)` both give 64 and `low_power(0)` is zero, so there is no special case left for your code.
- `bin_text` for a negative number gives the 64-bit two's complement form (`bin_text(-1)` ← 64 `1`s), not sign and value; `hex_text` likewise gives 16 digits.
- `parse_bin` and `parse_hex` take the `0b`/`0x` prefix as optional, reject the `_` separator, read both lower and upper letters and give `None` for unreadable input (`0b102`, `0b`, `FF` in base two).
- `bits_on` rides on the built-in `popcount`, so it gives a 64-bit count for a negative number too: `bits_on(-1)` ← 64.

## Reference 288 — Queue and sliding window: `gh.queue`

A queue in GhOghNOOS has no separate structure; it is a list and each operation gives a fresh list. `gh.queue` puts queue names on that same list so the consuming code says "head" and "tail", not "index zero" and "last index".

```ghoghnoos
import gh.queue

fn main():
    var q: [Str] = []
    q = enqueue(q, "آ")
    q = enqueue(q, "ب")
    q = push_capped(q, "پ", 2)
    print(q.join("-"))
    print(dequeue(q).join("-"))
    print(keep_last(["آ", "ب", "پ", "ت", "ث"], 2).join("-"))
    let e: [Str] = []
    print(front_of(e) == None)
    print(sliding_windows(["آ", "ب", "پ", "ت"], 3)[0].join(""))
    print(sliding_windows(["آ", "ب", "پ"], 5).is_empty())
    print(push_front(q, "ه").join("-"))
    print(enqueue_all(q, ["ی", "ن"]).join("-"))
    print(rotate(["آ", "ب", "پ", "ت"], 2).join("-"))
    print(rotate(["آ", "ب", "پ", "ت"], -1).join("-"))
    print(rotate(["آ", "ب", "پ"], 3).join("-"))

main()
```
```text
ب-پ
پ
ت-ث
true
آبپ
true
ه-ب-پ
ب-پ-ی-ن
پ-ت-آ-ب
ت-آ-ب-پ
آ-ب-پ
```

- `push_capped` is a queue with capacity: a new member comes and the oldest goes, so `[آ, ب]` with capacity 2 after adding `پ` becomes `[ب, پ]`.
- `dequeue` does not throw on an empty queue and gives empty so the consumer's loop needs no separate condition; to see the head without removing it, there is `front_of`, which gives `Option`.
- `keep_last(q, n)` for `n` larger than the length gives the whole queue and for `n` zero or negative an empty list.
- `push_front` adds to the head of the queue and `enqueue_all` puts all members of a list in order at the tail; neither changes the input queue in place.
- `rotate(q, k)` rotates to the left and a negative `k` to the right; the rotation amount is reduced modulo the length, so `rotate(q, 3)` on a three-member queue gives the same order and on an empty queue empty.
- `sliding_windows` brings only full windows; `k` larger than the length or zero or negative gives an empty list and no incomplete edge window is made.
- The `join` method of a numeric list does not exist (it needs `[Str]`), so to show numeric windows turn each member into text with `str`.

## Reference 289 — Hash map: `gh.hashmap`

The library's maps (`SortedStrMap`, `SortedIntMap`) keep keys sorted and search by binary search; they are good for everyday work, but every addition of a new key shifts the whole structure and the key order is always sorted, not arrival order. `gh.hashmap` is a bucket map: the bucket number comes from a hash of the key and collisions chain in the same bucket, so it has neither sorting nor shifting.

```ghoghnoos
import gh.hashmap

fn main():
    var m: HashMap[Str] = hash_map_seed("آ", "یک", 4)
    m = hash_map_put(m, "ب", "دو")
    m = hash_map_put(m, "آ", "سه")
    print(hash_map_len(m))
    print(hash_map_get(m, "آ"))
    print(hash_map_get(m, "zz"))
    print(hash_map_get_or(m, "zz", "هیچ"))
    print(hash_map_has(m, "ب"), hash_map_has(m, "zz"))
    print(hash_map_keys(m))
    print(hash_map_vals(m))
    print(hash_map_load_percent(m))
    var r: HashMap[Str] = hash_map_remove(m, "آ")
    print(hash_map_len(r), hash_map_has(r, "آ"))
    let empty: [(Str, Int)] = []
    var e: HashMap[Int] = hash_map_from(empty, 0)
    print(hash_map_len(e), hash_map_is_empty(e))
    var f: HashMap[Int] = hash_map_from([("آ", 1), ("ب", 2), ("آ", 9)], 8)
    print(hash_map_len(f), hash_map_get_or(f, "آ", 0))
    print(hash_str("ققنوس"))

main()
```
```text
2
Some("سه")
None
هیچ
true false
["ب", "آ"]
["دو", "سه"]
50
1 false
0 true
2 9
528800618
```

- No function changes the input map in place; `hash_map_put` and `hash_map_remove` give a fresh map and untouched buckets are the same previous list, so you can keep the earlier version.
- `hash_map_get` gives `None` for a missing key and `hash_map_get_or` your default value; `hash_map_remove` on a missing key returns the map unchanged and does not lower the count.
- The order of `hash_map_keys` and `hash_map_vals` is bucket order, then arrival order in the same bucket; so it is not numeric, but two calls on one map are in the same order and key and value are in the same place in the two lists.
- `hash_map_seed(k, v, cap)` builds the map with one pair; the `v` parameter is only to carry the value type and an empty map is built from `hash_map_from` with a typed list of pairs (`let empty: [(Str, Int)] = []`), because a generic-argument call (like `hash_map[Int](4)`) has no syntax in this language.
- `cap` less than 1 goes up to 1 and does not change after building; with keys more than `cap` the chains get long and searching slower, so take `cap` near twice the number of expected keys (`hash_map_load_percent` measures this fill).
- `hash_str` is computed over the characters of the key with `h = (h * 31 + ord(c)) % 1000000007` and is always non-negative; before the remainder the product by 31 does not pass 3.1e10, so integer overflow does not happen and the number is the same on every run.

## Reference 290 — Closed interval and cover: `gh.interval`

An interval is a two-member list `[lo, hi]` and an empty interval is an empty list; with this simple representation every everyday interval job is done: clamping a value to an interval, seeing the intersection of two intervals, merging overlapping intervals and finding a gap in a cover.

```ghoghnoos
import gh.interval

fn main():
    let a = iv_make(3, 7)
    print(a, iv_len(a), iv_has(a, 5), iv_has(a, 8), iv_empty(a))
    print(iv_make(9, 4), iv_empty(iv_make(9, 4)), iv_len(iv_make(9, 4)))
    print(iv_clamp(2, a), iv_clamp(5, a), iv_clamp(99, a))
    print(iv_overlap(a, iv_make(7, 10)), iv_overlap(a, iv_make(8, 9)))
    print(iv_merge(a, iv_make(7, 10)), iv_merge(a, iv_make(9, 12)))
    print(iv_within(iv_make(4, 6), a), iv_within(a, iv_make(4, 6)))
    var merged: [[Int]] = iv_merge_all([iv_make(10, 12), iv_make(1, 3), iv_make(2, 5), iv_make(20, 21)])
    print(merged)
    print(iv_covered_len([iv_make(1, 5), iv_make(3, 8), iv_make(20, 21)]))
    print(iv_span([iv_make(10, 12), iv_make(1, 3)]))
    print(iv_gaps([iv_make(1, 3), iv_make(7, 8)], iv_make(1, 10)))
    print(iv_gaps([iv_make(1, 10)], iv_make(1, 10)), iv_gaps([], iv_make(2, 4)))
    print(iv_merge_all([]), iv_span([]), iv_covered_len([]))

main()
```
```text
[3, 7] 4 true false false
[] true 0
3 5 7
true false
[3, 10] []
true false
[[1, 5], [10, 12], [20, 21]]
8
[1, 12]
[[4, 6], [9, 10]]
[] [[2, 4]]
[] [] 0
```

- A reversed interval (`lo > hi`) is an empty interval, not an error: `iv_make(9, 4)` ← `[]`, its `iv_len` is 0 and `iv_clamp` on it returns the input untouched.
- `iv_merge` makes sense only for intersecting intervals; two separate intervals give `[]`. To merge any number of intervals in any order take `iv_merge_all`; the output is ascending by `lo` and non-overlapping.
- `iv_covered_len` is the count of covered numbers after removing overlap: `[1..5]` and `[3..8]` together give 8, not 11.
- `iv_gaps` sorts the gaps inside the parent interval; a full cover gives `[]` and an empty parent interval means no gaps either. The numbers are integers throughout and the interval `[1, 3]` counts three numbers, so `iv_covered_len` of the two touching intervals `[1, 3]` and `[4, 6]` gives 6 and sees no gap; if you want a gap call `iv_gaps` yourself.
- No function changes the input list in place; `iv_merge_all` builds a fresh list of fresh intervals.



## Reference 291 — Integer matrix: `gh.matrix`

A matrix is a list of rows and each row a list of numbers; all base jobs are done on this simple representation: build, identity, read a row and column, transpose, sum, scalar multiplication, matrix multiplication, trace and the 2×2 and 3×3 determinant.

```ghoghnoos
import gh.matrix

fn main():
    print(mat_make(2, 3, 7), mat_make(0, 3, 1), mat_make(2, 0, 1))
    print(mat_identity(3), mat_identity(0))
    let m = [[1, 2, 3], [4, 5, 6]]
    print(mat_rows(m), mat_cols(m), mat_row(m, 1), mat_col(m, 2), mat_row(m, 9), mat_col(m, 9))
    print(mat_transpose(m), mat_transpose([[7]]), mat_transpose([]))
    let a = [[1, 2], [3, 4]]
    let b = [[5, 6], [7, 8]]
    print(mat_add(a, b), mat_add(a, [[1, 2, 3], [4, 5, 6]]), mat_add(a, [[1]]))
    print(mat_scale(a, -3), mat_scale([], 5))
    print(mat_mul(a, b), mat_mul(m, mat_transpose(m)), mat_mul(a, [[1, 2]]))
    print(mat_trace(a), mat_trace(mat_identity(3)), mat_trace([[1, 2]]))
    print(mat_det2(a), mat_det2([[2, 1], [4, 3]]), mat_det2([[1, 2]]))
    print(mat_det3([[1, 2, 3], [4, 5, 6], [7, 8, 10]]), mat_det3(a), mat_det3([[1]]))
    print(mat_sum(m), mat_sum([]), mat_sum([[], []]))

main()
```
```text
[[7, 7, 7], [7, 7, 7]] [] []
[[1, 0, 0], [0, 1, 0], [0, 0, 1]] []
2 3 [4, 5, 6] [3, 6] [] []
[[1, 4], [2, 5], [3, 6]] [[7]] []
[[6, 8], [10, 12]] [] []
[[-3, -6], [-9, -12]] []
[[19, 22], [43, 50]] [[14, 32], [32, 77]] []
5 3 0
-2 2 0
-3 0 0
21 0 0
```

- Invalid dimensions in building give an empty matrix not an error: `mat_make(0, 3, 1)` and `mat_identity(0)` are both `[]`.
- Reading outside the range is safe: `mat_row(m, 9)` and `mat_col(m, 9)` give an empty list; in matrix multiplication, an entry of a row of unequal length is taken as zero so reading does not go out of range.
- A size mismatch in `mat_add` and a dimension mismatch in `mat_mul` give an empty matrix: `mat_mul(a, [[1, 2]])` wants one column and the row of `a` has three columns, so `[]`.
- `mat_trace` is the trace of a square matrix and gives zero on a non-square matrix; `mat_det2` and `mat_det3` also give zero on other dimensions.
- No function changes the input in place and every output is a fresh list.


## Reference 292 — Integer plane geometry: `gh.geo`

A point is the pair `(x, y)` and a polygon a list of points. All jobs are done with integers: distance, orientation, collinearity, being on a segment, area by the shoelace rule, perimeter, bounding box, centroid and inside test.

```ghoghnoos
import gh.geo

fn main():
    print(geo_dist2(0, 0, 3, 4), geo_dist(0, 0, 3, 4), geo_dist(0, 0, 1, 1), geo_manhattan(0, 0, -3, 4))
    print(geo_cross(0, 0, 1, 0, 0, 1), geo_orient(0, 0, 1, 0, 0, 1), geo_orient(0, 0, 1, 0, 0, -1), geo_orient(0, 0, 2, 0, 5, 0))
    print(geo_collinear(0, 0, 1, 1, 2, 2), geo_collinear(0, 0, 1, 1, 2, 3))
    print(geo_on_segment(0, 0, 4, 0, 2, 0), geo_on_segment(0, 0, 4, 0, 5, 0), geo_on_segment(0, 0, 0, 4, 0, 2))
    let sq = [[0, 0], [4, 0], [4, 4], [0, 4]]
    print(geo_area2(sq), geo_abs_area2(sq), geo_area2([[0, 0], [4, 4], [4, 0], [0, 4]]), geo_area2([[0, 0], [1, 1]]))
    print(geo_perimeter(sq), geo_bbox(sq), geo_bbox([]))
    print(geo_centroid2(sq), geo_centroid2([[0, 0], [1, 1]]))
    print(geo_inside(sq, 1, 1), geo_inside(sq, 0, 2), geo_inside(sq, 4, 4), geo_inside(sq, 5, 1), geo_inside(sq, 2, 0))
    let tri = [[0, 0], [6, 0], [0, 6]]
    print(geo_area2(tri), geo_perimeter(tri), geo_inside(tri, 1, 1), geo_inside(tri, 4, 4), geo_inside(tri, 0, 0))

main()
```
```text
25 5 1 7
1 1 -1 0
true false
true false true
32 32 0 0
16 [[0, 0], [4, 4]] []
[192, 192] [0, 0]
true true true false true
36 20 true false true
```

- `geo_dist2` is the squared distance and `geo_dist` the floor of its root: `geo_dist(0, 0, 1, 1)` gives the number 1 not 1.4, so an integer distance is never more than the real distance.
- `geo_orient` is the sign of the cross product: 1 for left turn, −1 for right turn and 0 for collinear; the same number needed to detect segment intersection.
- `geo_on_segment` combines collinearity with the point staying in the box of the two segment ends: the point `(5, 0)` is not on the segment `(0, 0)–(4, 0)`.
- `geo_area2` is twice the signed area so no decimal division is needed; a self-crossing polygon (bow-tie) gives zero and fewer than three vertices is zero too.
- `geo_inside` works by winding count and counts the boundary as inside: the vertex `(4, 4)` and the point on the edge `(2, 0)` are both `true`, the outside point `(5, 1)` is not.
- `geo_bbox([])` gives an empty list and `geo_centroid2` answers fewer than three points with `[0, 0]`.


## Reference 293 — Convex hull and segment intersection: `gh.geo` continued

The convex hull is built with the monotone chain: the points are made unique and sorted by `(x, y)`, then the lower and upper chain are each built by dropping points that fall in a right turn and sewn together.

```ghoghnoos
import gh.geo

fn main():
    let pts = [[0, 0], [4, 0], [4, 4], [0, 4], [2, 2], [2, 0], [4, 0]]
    print(geo_hull(pts), geo_hull_area2(pts))
    print(geo_hull([[0, 0], [5, 5]]), geo_hull_area2([[0, 0], [5, 5]]), geo_hull([]))
    print(geo_hull([[0, 0], [1, 0], [2, 0], [3, 0]]))
    print(geo_segments_touch(0, 0, 4, 4, 0, 4, 4, 0), geo_segments_touch(0, 0, 1, 1, 2, 2, 3, 3), geo_segments_touch(0, 0, 2, 0, 3, 0, 5, 0))
    print(geo_segments_touch(0, 0, 2, 2, 2, 2, 4, 0), geo_segments_touch(0, 0, 4, 0, 2, 0, 6, 0), geo_segments_touch(0, 0, 1, 0, 0, 1, 1, 1))

main()
```
```text
[[0, 0], [4, 0], [4, 4], [0, 4]] 32
[[0, 0], [5, 5]] 0 []
[[0, 0], [3, 0]]
true false false
true true false
```

- The inner point `(2, 2)`, the point on the edge `(2, 0)` and the duplicate point `(4, 0)` do not come into the hull; the result is a counter-clockwise quadrilateral and `geo_hull_area2` gives the same 32 (twice the area 16).
- With fewer than three unique points the hull is the same sorted unique points and area zero; with collinear points the two ends of the line remain: `[[0, 0], [3, 0]]`.
- `geo_segments_touch` checks contact by the sign of the cross product of the four ends and, for the touching case, with `geo_on_segment`: two crossing diagonals are `true`, two separate collinear segments `false` and two overlapping collinear segments `true`.
- Touching at one end (`(2, 2)`) is `true` and separate parallel segments `false`; this rule is enough for collision detection in a game and a map.


## Reference 294 — Money in a minor unit: `gh.money`

Every money amount is an integer in the minor unit (cent, rial, gram) and the decimal digit comes only in showing and reading text. No calculation is decimal, so the sum of a thousand rows stays exact without rounding error.

```ghoghnoos
import gh.money

fn main():
    print(money_parse("1,234.50", 2), money_parse("-1,234.5", 2), money_parse("0.05", 2), money_parse("7", 2))
    print(money_parse("", 2), money_parse("abc", 2), money_parse("1.234", 2), money_parse("1..2", 2), money_parse("1.2", 0))
    print(money_format(123450, 2), money_format(-5, 2), money_format(5, 0), money_format(0, 2), money_format(123456789, 3))
    print(money_add(100, 250), money_sub(100, 250), money_neg(7), money_mul_qty(250, 3), money_cmp(5, 5), money_cmp(5, 1))
    print(money_split(1000, 3), money_split(-1000, 3), money_split(1000, 0), money_split(0, 4))
    print(money_round_half_up(7, 5), money_round_half_up(12, 5), money_round_half_up(-7, 5), money_round_half_up(3, 1))
    print(money_pct(1000, 7), money_pct(333, 50), money_pct(-333, 50), money_pow10(3), money_pow10(-2))

main()
```
```text
123450 -123450 5 700
0 0 0 0 0
1,234.50 -0.05 5 0.00 123,456.789
350 -150 -7 750 0 1
[334, 333, 333] [-334, -333, -333] [] [0, 0, 0, 0]
5 10 -5 3
70 167 -167 1000 1
```

- `money_parse` ignores the thousands separator and spaces and pads a short decimal part with zeros: `"1,234.5"` with two decimal places is the same 123450.
- Every invalid text gives zero not an error: empty, `abc`, more decimals than `dec` (`1.234` with two places), double point, and a decimal when `dec` is zero.
- `money_format` separates the sign and splits thousands with `,`; `-5` with two decimal places is `-0.05`.
- `money_split(1000, 3)` makes the shares `334، 333، 333` so their sum stays exactly 1000; with a negative amount it is the same division with a negative sign and `n = 0` gives an empty list.
- Rounding is half up and away from zero: 7 to a multiple of 5 becomes 5 and 12 becomes 10 and −7 becomes −5; so debt and credit stay symmetric.
- `money_pct(333, 50)` gives the number 167 (not 170): the percent is rounded on the minor unit, not on a multiple of 100.


## Reference 295 — Tiered tax, currency conversion and proportional split: `gh.money` continued

Three common financial jobs all done with integers and no decimals: tiered tax, currency conversion with a fractional rate and breaking an amount in proportion to weights.

```ghoghnoos
import gh.money

fn main():
    let caps = [100000, 500000]
    let rates = [10, 20, 30]
    print(money_tax_brackets(50000, caps, rates), money_tax_brackets(200000, caps, rates), money_tax_brackets(1000000, caps, rates))
    print(money_tax_brackets(-200000, caps, rates), money_tax_brackets(200000, [500000, 100000], rates), money_tax_brackets(200000, [100000], rates), money_tax_brackets(0, caps, rates))
    print(money_convert(1000, 37, 10), money_convert(-1000, 37, 10), money_convert(1000, 1, 0))
    print(money_allocate(1000, [1, 1, 1]), money_allocate(1000, [3, 7]), money_allocate(-1000, [3, 7]))
    print(money_allocate(0, [1, 2]), money_allocate(100, []), money_allocate(100, [1, -1]), money_allocate(100, [0, 0]))

main()
```
```text
5000 30000 240000
-30000 0 0 0
3700 -3700 0
[334, 333, 333] [300, 700] [-300, -700]
[0, 0] [] [] []
```

- The count of bounds is one less than the count of rates: `caps = [100000, 500000]` and `rates = [10, 20, 30]` means ten percent up to 100,000, twenty percent up to 500,000 and thirty percent for the rest.
- Each tier is rounded separately and the tiers are summed: 200,000 becomes 10,000 + 20,000 = 30,000 and 1,000,000 becomes 240,000.
- Non-ascending bounds (`[500000, 100000]`) or a wrong bound count (`[100000]` with three rates) give zero not an error; a negative amount is the same tax with a negative sign.
- `money_convert(1000, 37, 10)` means the rate 3.7 and the result 3,700; `den = 0` gives zero.
- `money_allocate(1000, [1, 1, 1])` gives three equal shares whose sum is exactly 1000: `334, 333, 333` — the remainder goes to the largest remainders and on a tie to the smaller index.
- A negative weight or a zero weight sum or an empty weight list gives an empty list; `money_allocate(0, [1, 2])` gives zero for each weight.


## Reference 296 — Shopping cart on the minor unit: `gh.money`

Cart sum, discount, tax and shipping cost all with integers and in one function, in the order they appear on the invoice: subtotal, discount, tax on the amount after discount, and total.

```ghoghnoos
import gh.money

fn main():
    let lines = [[100000, 2], [50000, 1]]
    print(money_sum([100, -30, 5]), money_discount(10000, 15), money_discount(10000, 100))
    print(money_cart(lines, 10, 5000, [100000, 500000], [10, 20, 30]))
    print(money_cart(lines, 0, 0, [], [10]))
    print(money_cart(lines, 50, 0, [], [10]))
    print(money_cart([[1000], [2000, 3]], 0, 0, [], [10]))
    print(money_cart(lines, 150, 5000, [100000], [10]))
    print(money_cart([], 0, 0, [], [10]))

main()
```
```text
75 8500 0
[250000, 25000, 35000, 5000, 265000]
[250000, 0, 25000, 0, 275000]
[250000, 125000, 12500, 0, 137500]
[6000, 0, 600, 0, 6600]
[250000, 0, 0, 0, 250000]
[0, 0, 0, 0, 0]
```

- `money_cart` returns five numbers: subtotal, discount, tax, shipping and total. The sample cart is 250,000; with 10% discount it reaches 225,000 and tiered tax 35,000 (10% up to 100,000 and 20% up to 500,000) and with shipping 5,000 the total becomes 265,000.
- With one fixed percent the bounds list must be empty: `caps = []` and `rates = [10]` means 10% on the whole amount; that is why `money_cart(lines, 0, 0, [100000], [10])` — which gives the wrong bound count — gets zero tax.
- A cart line is `[[price, count], ...]`; a line with fewer than two cells is ignored (`[[1000], [2000, 3]]` becomes 6,000 and with 10% tax 6,600) and a negative count subtracts from the sum.
- A discount more than 100% does not make a negative amount: the answer is only the subtotal and four zeros. An empty cart gives zero everywhere.


## Reference 297 — Multi-currency invoice: `gh.money`

The rows of an invoice can each have their own currency. The rate table says the value of each currency in the base currency, each row is converted to the base currency before summing, and then the same invoice order runs: subtotal, discount, tax on the amount after discount, shipping and total.

```ghoghnoos
import gh.money

fn main():
    let rates = [1, 25, 4]
    let lines = [[100, 2, 1], [5000, 1, 0], [300, 3, 2], [999]]
    print(money_rate(2000, rates, 1, 0), money_rate(2000, rates, 0, 2), money_rate(1000, [1, 25], 3, 0), money_rate(1000, [1, 0], 1, 0))
    print(money_invoice(lines, rates, 10, 500, [5000, 20000], [10, 20, 30]))
    print(money_invoice(lines, rates, 0, 0, [], [10]))
    print(money_invoice([[100, 2, 9]], rates, 0, 0, [], [10]))
    print(money_invoice(lines, rates, 120, 500, [5000], [10]))
    print(money_invoice([], rates, 0, 0, [], [10]))

main()
```
```text
50000 500 0 0
[13600, 1360, 1948, 500, 14688]
[13600, 0, 1360, 0, 14960]
[0, 0, 0, 0, 0]
[13600, 0, 0, 0, 13600]
[0, 0, 0, 0, 0]
```

- `rates[i]` is the value of one minor unit of currency `i` in the minor unit of the base currency and the base currency is index 0; `money_rate(2000, [1, 25, 4], 1, 0)` means 2,000 from the 25-currency becomes 50,000 and `money_rate(2000, [1, 25, 4], 0, 2)` means 2,000 base becomes 500 in the 4-currency.
- An index outside the table or a zero or negative rate gives zero: `money_rate(1000, [1, 25], 3, 0)` and `money_rate(1000, [1, 0], 1, 0)` are both 0.
- An invoice line is `[amount, count, currency]`: 100×2 from the 25-currency = 5,000, the line of 5,000 base = 5,000, 300×3 from the 4-currency = 3,600, sum 13,600. A line with one cell (`[[999]]`) is ignored.
- A 10% discount on 13,600 becomes 1,360 and the amount after discount 12,240; the tiered tax with bounds `[5000, 20000]` and rates `[10, 20, 30]` becomes 500 + 1,448 = 1,948 and with shipping 500 the total is 14,688.
- The count of tax rates is always one more than the bounds; if it is not (for example `caps = [5000]` with `rates = [10]`) the tax becomes zero and for a fixed rate `caps` must be empty: `money_invoice(lines, rates, 0, 0, [], [10])` gives tax 1,360 and total 14,960.
- An invalid currency makes that row's share zero, not a made-up amount: `[[100, 2, 9]]` with a three-currency table gives zero everywhere.
- A discount outside the range 0 to 100 does not make a negative amount and returns only the subtotal with four zeros; an empty list also gives zero everywhere.


## Reference 298 — A chosen base currency and per-currency split: `gh.money`

`money_invoice` always summed in the currency of index 0. A real invoice can be closed in any currency and a report wants to know what share of the subtotal each currency built.

```ghoghnoos
import gh.money

fn main():
    let rates = [1, 25, 4]
    let lines = [[100, 2, 1], [5000, 1, 0], [300, 3, 2], [999]]
    print(money_invoice(lines, rates, 10, 500, [5000, 20000], [10, 20, 30]))
    print(money_invoice_base(lines, rates, 1, 10, 500, [100, 400], [10, 20, 30]))
    print(money_currency_split(lines, rates, 1))
    print(money_currency_split(lines, rates, 0))
    print(money_currency_split([[100, 2, 9], [5, 2]], rates, 1))
    print(money_invoice_base(lines, rates, 5, 10, 500, [100], [10]))
    print(money_currency_split(lines, rates, 3))
    print(money_invoice_base([], rates, 1, 0, 0, [], [10]))

main()
```
```text
[13600, 1360, 1948, 500, 14688]
[544, 54, 97, 500, 1087]
[[1, 200], [0, 200], [2, 144]]
[[1, 5000], [0, 5000], [2, 3600]]
[[0, 0]]
[0, 0, 0, 0, 0]
[]
[0, 0, 0, 0, 0]
```

- `money_invoice` gives the same earlier result because it itself calls `money_invoice_base(..., 0, ...)`: `[13600, 1360, 1948, 500, 14688]`.
- With base currency 1 the subtotal becomes 544 (200 from the 25-currency + 200 from the base currency + 144 from the 4-currency), a 10% discount becomes 54 and the amount after discount 490; tax with bounds `[100, 400]` and rates `[10, 20, 30]` becomes 10 + 60 + 27 = 97 and total 1,087.
- `money_currency_split(lines, rates, 1)` gives each currency's share in the base currency: `[[1, 200], [0, 200], [2, 144]]`; the order is the order of first appearance of that currency.
- The same split with base currency 0: `[[1, 5000], [0, 5000], [2, 3600]]`.
- A base currency outside the table makes the invoice `[0, 0, 0, 0, 0]` and the split empty: `money_invoice_base(..., 5, ...)` and `money_currency_split(..., 3)`.
- A row with an invalid currency is dropped in the split, not counted as zero: `[[100, 2, 9], [5, 2]]` brings only the second row with currency 0 and 10 × 1 ÷ 25 with integer cut becomes 0 ⇒ `[[0, 0]]`.
- An invoice with no row on a valid base currency gives zero everywhere.


## Reference 299 — Percentage share of currencies in the invoice: `gh.money`

An invoice report must say what percent of the subtotal each currency built, and the shares must sum to exactly 100% not 99.99%. `money_split_bp` gives the share in hundredths of a percent (10000 = 100%) so everything stays integer.

```ghoghnoos
import gh.money

fn main():
    let rates = [1, 25, 4]
    let lines = [[100, 2, 1], [5000, 1, 0], [300, 3, 2], [999]]
    print(money_split_bp(lines, rates, 1))
    print(money_split_bp(lines, rates, 0))
    print(money_split_bp([[100, 2, 1]], rates, 1))
    print(money_split_bp([[0, 5, 1], [0, 1, 0]], rates, 1))
    print(money_split_bp([[100, 2, 9]], rates, 1))
    print(money_split_bp(lines, rates, 3))

main()
```
```text
[[1, 3677], [0, 3676], [2, 2647]]
[[1, 3677], [0, 3676], [2, 2647]]
[[1, 10000]]
[[1, 0], [0, 0]]
[]
[]
```

- The currency sums with base currency 1 are the same 200 and 200 and 144 from Reference 298 and their sum is 544; the share floors become 3676 and 3676 and 2647 which is 9999, so one unit goes to the currency with the largest remainder (both 200s have remainder 256 and the earliest appearance wins) ⇒ `[[1, 3677], [0, 3676], [2, 2647]]` and the sum is 10000.
- With base currency 0 the sums become 5000 and 5000 and 3600 but the ratios are the same, so the same shares come.
- One currency alone always gets 10000.
- Zero amounts give a zero sum and all shares become 0, without dividing by zero.
- A single row with an invalid currency makes the split empty and the share empty too; an invalid base currency `3` also gives empty.


## Reference 300 — Parsing a web address: the `gh.uri` module

A web address has several pieces and each piece has its own boundary. `gh.uri` reads all of them without error: any part that is missing gives the empty string (or 0 for a port) and no exception is thrown anywhere.

```ghoghnoos
import gh.uri

fn main():
    let u = "https://user:pw@example.com:8443/a/b?x=1&y=&x=3#frag"
    print([uri_scheme(u), uri_authority(u), uri_host(u), str(uri_port(u)), uri_path(u), uri_query(u), uri_fragment(u)].join("|"))
    print([uri_query_get(uri_query(u), "x"), uri_query_get(uri_query(u), "y"), uri_query_get(uri_query(u), "z")].join("|"))
    let v = "example.com/path"
    print([uri_scheme(v), uri_authority(v), uri_host(v), str(uri_port(v)), uri_path(v), uri_fragment(v)].join("|"))
    let w = "http://[::1]:8080/x"
    print([uri_host(w), str(uri_port(w)), uri_path(w)].join("|"))
    print([uri_query_get("?a=1&a=2", "a"), uri_query_get("b=2", "a"), uri_query_get("", "a")].join("|"))

main()
```
```text
https|user:pw@example.com:8443|example.com|8443|/a/b|x=1&y=&x=3|frag
1||
|example.com|example.com|0|/path|
[::1]|8080|/x
1||
```

- `https` comes before "://" and `user:pw@example.com:8443` is the whole host part; `uri_host` drops the user and port (the user up to the last "@") and `uri_port` gives the numeric port.
- The path `/a/b` stops before "?", the query goes up to "#" and the fragment is after "#".
- `uri_query_get` gives the first value of the key: `x` came twice and `1` is returned; `y` has an empty value and a missing key and an empty query string also give empty.
- An address without a scheme, `example.com/path`, has an empty scheme and port 0 and its path is `/path`.
- An IPv6 host that starts with "[" stays one piece up to "]" and the port is read after it: `[::1]` and `8080`.

## Reference 301 — Percent encoding and decoding: `uri_pct_encode` and `uri_pct_decode`

In a web address, characters without an allowed place are written as `%XX`. `uri_pct_encode` checks each byte: upper and lower letters, digits and `-` and `_` and `.` and `~` stay untouched and every other byte becomes two upper hex digits. Because it works byte by byte, multi-byte text is encoded right too. `uri_pct_decode` is the reverse: it returns `%XX` to a byte, takes `+` as a space and keeps an invalid `%` (one without two proper hex digits right after it) as is.

```ghoghnoos
import gh.uri

fn main():
    print(uri_pct_encode("a b/c?d=1&e=2"))
    print(uri_pct_encode("سلام"))
    print(uri_pct_decode("a+b%2Fc%3Fd%3D1%26e%3D2"))
    print(uri_pct_decode("%D8%B3%D9%84%D8%A7%D9%85"))
    print(uri_pct_decode("100%25 %zz %4"))
    print([uri_pct_encode("~-._"), uri_pct_decode(""), str(len(uri_pct_encode("سلام")))].join("|"))

main()
```
```text
a%20b%2Fc%3Fd%3D1%26e%3D2
%D8%B3%D9%84%D8%A7%D9%85
a b/c?d=1&e=2
سلام
100% %zz %4
~-._||24
```

- Space, `/`, `?`, `=`, `&` all have no allowed place and are encoded: `a b/c?d=1&e=2` becomes `a%20b%2Fc%3Fd%3D1%26e%3D2`.
- "سلام" is four characters and eight bytes; each byte becomes three characters, so the output is 24 characters and comes back exactly with `uri_pct_decode`.
- `+` in decoding is a space (the query form), but in encoding a space becomes `%20`; both forms give one result.
- `%25` reaches `%`, but `%zz` and `%4` (without two proper hex digits after `%`) are counted invalid and stay untouched.
- `~` and `-` and `.` and `_` have an allowed place and are not encoded; an empty string stays empty.

## Reference 302 — Path normalization and building the query: `uri_path_normalize` and `uri_query_build`

Paths often must be smoothed before use: `.` and `//` and empty have no meaning and `..` takes back one segment. `uri_path_normalize` does this in one pass and does not return a trailing `/`. `uri_query_build` builds the query string from a list of key and value pairs and encodes both sides with the same `uri_pct_encode`.

```ghoghnoos
import gh.uri

fn main():
    print(uri_path_normalize("/a/./b//../c/"))
    print(uri_path_normalize("a/b/../c"))
    print(uri_path_normalize("../a"))
    print(uri_path_normalize("/../a"))
    print("[" + uri_path_normalize(".") + "]")
    print("[" + uri_path_normalize("") + "]")
    print(uri_path_normalize("/"))
    print(uri_path_normalize("a/../../b"))
    let pairs: [[Str]] = [["q", "سلام"], ["page", "2"], ["flag"], [""]]
    print(uri_query_build(pairs))

main()
```
```text
/a/c/
a/c
../a
/a
[]
[]
/
../b
q=%D8%B3%D9%84%D8%A7%D9%85&page=2&flag=
```

- `/a/./b//../c/` ⇒ `/a/c/`: `.` and the empty segment fall, `..` takes back the segment `b` and the final slash stays.
- `..` in an absolute path does not go above the root (`/../a` ⇒ `/a`), but in a relative path it stays (`../a` and `a/../../b` ⇒ `../b`).
- The path `.` and the empty path both become empty and the path `/` stays the same `/`; empty does not become `/`.
- `uri_query_build` writes a valueless pair as `flag=` (without `=` is not right), drops a pair with an empty key, puts `&` only between pairs and encodes the value: "سلام" ⇒ `%D8%B3%D9%84%D8%A7%D9%85`.

## Reference 303 — Breaking the query into pairs: `uri_query_pairs`

`uri_query_pairs` is the reverse of `uri_query_build`: it breaks the query string with `&`, divides each piece at the first `=` into key and value and reads both with `uri_pct_decode`. A piece without `=` takes an empty value and an empty piece (like `&&` or a trailing `&`) is dropped, so every pair always has two cells.

```ghoghnoos
import gh.uri

fn main():
    let p = uri_query_pairs("q=%D8%B3%D9%84%D8%A7%D9%85&page=2&flag=&a+b=c+d&&")
    print(str(len(p)))
    print(p[0].join("|"))
    print(p[3].join("|"))
    print(str(len(uri_query_pairs(""))))
    print(uri_query_build(uri_query_pairs("q=a%20b&page=2")))

main()
```
```text
4
q|سلام
a b|c d
0
q=a%20b&page=2
```

- Five pieces were in the string but the trailing `&&` builds an empty piece which is dropped: four pairs remain.
- The encoded value opens back: `%D8%B3%D9%84%D8%A7%D9%85` ⇒ "سلام" and `+` ⇒ space (`a+b=c+d` ⇒ `a b|c d`).
- `flag=` gives an empty value, not an error; every pair has two cells so the reader can read `p[i][1]` without checking.
- A full round with `uri_query_build` returns the original form exactly: `q=a%20b&page=2`.

## Reference 304 — Origin and port: `uri_origin`, `uri_default_port` and `uri_effective_port`

`uri_origin` shortens the address to the triple of scheme and host and port (if written) and drops the user and password and path and query and fragment; this same triple is the browser's security boundary. `uri_default_port` gives the default port of each scheme and `uri_effective_port` the written or default port — both strings, so "no port" is not mistaken for "port 0".

```ghoghnoos
import gh.uri

fn main():
    print(uri_origin("https://user:pw@Example.COM:8443/a?b#c"))
    print(uri_origin("http://example.com/a"))
    print("[" + uri_origin("/only/path") + "]")
    print(uri_default_port("HTTPS://x"))
    print(uri_default_port("ws://x"))
    print("[" + uri_default_port("gemini://x") + "]")
    print(uri_effective_port("http://x:8080"))
    print(uri_effective_port("HTTPS://x"))
    print("[" + uri_effective_port("mailto:a@b") + "]")

main()
```
```text
https://Example.COM:8443
http://example.com
[]
443
80
[]
8080
443
[]
```

- User and password drop from the origin: `https://user:pw@Example.COM:8443/a?b#c` ⇒ `https://Example.COM:8443`; the host letters stay untouched.
- A relative address has no origin and gives empty; empty is not the same as `/` or a host name.
- The scheme name is compared case-insensitively: `HTTPS://x` gets port 443 and `ws` port 80.
- A port written in the address wins over the default (`:8080` ⇒ `8080`); an unknown scheme has no default and gives empty.
- `uri_effective_port` gives a string so that "no port" is not mistaken for port 0, exactly unlike `uri_port`, which gives the number 0.

## Reference 305 — Resolving a relative address: `uri_resolve` and `uri_is_absolute`

Every link in a page can be relative and for a request it must be made absolute. `uri_resolve(base, ref)` does this: an absolute reference is given as is, a `//host/...` reference is completed with the base scheme, an absolute path is placed on the base origin and a relative path is smoothed after being cut to the base folder. `uri_is_absolute` says whether the address has both a scheme and a host.

```ghoghnoos
import gh.uri

fn main():
    let b = "https://example.com/a/b/page?q=1#top"
    print(uri_resolve(b, "c/d"))
    print(uri_resolve(b, "/x/./y"))
    print(uri_resolve(b, "../up"))
    print(uri_resolve(b, "//cdn.example.org/lib.js"))
    print(uri_resolve(b, "c/d?x=1#f"))
    print(uri_resolve(b, ""))
    print(str(uri_is_absolute(b)), "|", str(uri_is_absolute("//h/p")))
    print(uri_resolve("/rel/base", "x"))

main()
```
```text
https://example.com/a/b/c/d
https://example.com/x/y
https://example.com/a/up
https://cdn.example.org/lib.js
https://example.com/a/b/c/d?x=1#f
https://example.com/a/b/page
true | false
x
```

- A relative path sits on the base folder: the base `/a/b/page` has folder `/a/b/`, so `c/d` ⇒ `/a/b/c/d` and `../up` ⇒ `/a/up`.
- An absolute path keeps the base root and is smoothed: `/x/./y` ⇒ `/x/y`.
- The reference `//cdn.example.org/lib.js` has its own host but no scheme, so the base scheme comes: `https://cdn.example.org/lib.js`.
- The query and fragment of the reference stay: `c/d?x=1#f` ⇒ `.../c/d?x=1#f`; the base query does not come into the resolution and an empty reference gives the base path without query or fragment.
- A relative base has no origin, so resolution is not possible and the reference returns itself (`x`); `uri_is_absolute` also does not count `//h/p` as absolute because it has no scheme.

## Reference 306 — Matching a path with a pattern: `uri_match` and `uri_path_matches`

The paths of a router have patterns (`/users/:id/posts/:post`) and must be checked against the arrived path and their parameters pulled out. `uri_match` gives a list of name and value pairs and an empty list if there is no match; `uri_path_matches` gives only yes or no, so the answer is clear even when the pattern has no parameters. Both first smooth the path with `uri_path_normalize` and do not count an empty segment.

```ghoghnoos
import gh.uri

fn main():
    let m = uri_match("/users/:id/posts/:post", "/users/42/posts/hello")
    print(str(len(m)))
    print(m[0].join("|"))
    print(m[1].join("|"))
    print(str(len(uri_match("/users/:id/posts/:post", "/users/42/posts/hello/extra"))))
    print(str(uri_path_matches("/a/b", "a/b/")))
    print(str(uri_path_matches("/a/./b", "/a/b")))
    print(str(uri_path_matches("/a", "/a/b")))
    print(str(uri_path_matches("", "/")))

main()
```
```text
2
id|42
post|hello
0
true
true
false
true
```

- The segment count must be the same: a path with an extra segment does not match and gives an empty list.
- A `:name` segment takes any non-empty value and the `name|value` pairs come in the pattern's order; it does not take an empty segment, so `/users//posts/x` does not match.
- Smoothing comes before checking: `/a/./b` and `/a/b` are one and a trailing or leading slash does not enter the count.
- An empty pattern matches the path `/` (neither has segments) and gives `true`; that is why the yes/no check is separate from extracting parameters.

## Reference 307 — A multi-value key and dropping a key: `uri_query_all` and `uri_query_without`

One key can come several times in the query (`?tag=a&tag=b`) and reading only the first value throws away half the data. `uri_query_all` gives all values of one key in order and `uri_query_without` returns the same query without one key, with the other pieces untouched.

```ghoghnoos
import gh.uri

fn main():
    let q = "tag=a&tag=b%20c&page=2&tag=&flag"
    let v = uri_query_all(q, "tag")
    print(str(len(v)))
    print(v[1])
    print("[" + v[2] + "]")
    print(str(len(uri_query_all(q, "none"))))
    print(uri_query_without(q, "page"))
    print(uri_query_without(q, "tag"))
    print("[" + uri_query_without("tag=a", "tag") + "]")

main()
```
```text
3
b c
[]
0
tag=a&tag=b%20c&tag=&flag
page=2&flag
[]
```

- The key came three times (`a`, `b%20c`, empty) and all three are taken; an empty value is in the list too and is not the same as "the key is absent".
- `uri_query_all` decodes the values (`b%20c` ⇒ `b c`), but `uri_query_without` keeps the remaining pieces as they are (untouched encoding).
- A key that is not there gives an empty list; and if nothing remains after dropping, it returns the empty string — two separate cases counted separately.
- A key without `=` (`flag`) is read too and takes an empty value.

## Reference 308 — Rebuilding the address: `uri_without_fragment` and `uri_with_query`

Sometimes part of the address must change without the rest being touched. `uri_without_fragment` drops the `#...` fragment (the fragment never goes to the server) and `uri_with_query` replaces the query and keeps the fragment in its place; an empty query removes the query completely and leaves it hanging without `?`.

```ghoghnoos
import gh.uri

fn main():
    let u = "https://example.com/a?x=1#top"
    print(uri_without_fragment(u))
    print(uri_with_query(u, "y=2"))
    print(uri_with_query(u, ""))
    print(uri_with_query("https://e.com/p#f", "a=b"))
    print(uri_with_query("https://e.com/p", ""))
    print("[" + uri_without_fragment("#only") + "]")

main()
```
```text
https://example.com/a?x=1
https://example.com/a?y=2#top
https://example.com/a#top
https://e.com/p?a=b#f
https://e.com/p
[]
```

- `uri_without_fragment` only drops the fragment and keeps the query: `...?x=1#top` ⇒ `...?x=1`.
- `uri_with_query` replaces the old query completely, it does not add to it: `?x=1` ⇒ `?y=2`.
- The fragment stays in its place: `?y=2#top` and `https://e.com/p?a=b#f`.
- An empty query drops the old query too and does not leave the `?`: `.../a#top` and `https://e.com/p`.
- An address that only had a fragment becomes empty after the fragment is removed, not `#`.

## Reference 309 — A file name from the address and a multi-value query: `uri_filename` and `uri_query_build_multi`

When saving something that comes from the network, we take the file name from the last path segment not the whole address: `uri_filename` smooths the path, takes the last non-empty segment and decodes it so `%20` does not stay in the file name. `uri_query_build_multi` does the same job as `uri_query_build` for a multi-value key: each row has one key and one or more values and the key is repeated for each value.

```ghoghnoos
import gh.uri

fn main():
    print(uri_filename("https://example.com/a/b/report%20final.pdf?x=1#top"))
    print("[" + uri_filename("https://example.com/") + "]")
    print(uri_filename("/dir/notes.txt"))
    let ps: [[Str]] = [["tag", "a b", "c&d"], ["page", "2"], ["flag"]]
    print(uri_query_build_multi(ps))
    print("[" + uri_query_build_multi([]) + "]")

main()
```
```text
report final.pdf
[]
notes.txt
tag=a%20b&tag=c%26d&page=2
[]
```

- Query and fragment have no effect on the file name and an encoded segment is decoded: `report%20final.pdf` ⇒ `report final.pdf`.
- An address that has no segment after smoothing gives an empty name: `https://example.com/` ⇒ empty.
- A trailing slash is not counted as a segment, so `/dir/notes.txt` ⇒ `notes.txt`.
- In `uri_query_build_multi` the key is repeated for each value: `tag=a%20b&tag=c%26d&page=2`.
- A row that has a key but no value is dropped (`flag`) and an empty list gives the empty string.

## Reference 310 — Extension and stem of a file name: `uri_extension` and `uri_filename_stem`

For saving or showing a name that comes from the network, separating the extension from the stem is needed: `uri_extension` gives what is after the last point of the name and `uri_filename_stem` what is before the last point. Both first take the name with `uri_filename`, so query, fragment and percent-encoding are already gone. A name that starts with a point (hidden) has no extension and its stem is itself.

```ghoghnoos
import gh.uri

fn main():
    print("[" + uri_extension("https://e.com/a/report.final.tar.gz?x=1") + "]")
    print("[" + uri_extension("https://e.com/a/README") + "]")
    print("[" + uri_extension("https://e.com/a/.hidden") + "]")
    print("[" + uri_filename_stem("https://e.com/a/report.final.tar.gz?x=1") + "]")
    print("[" + uri_filename_stem("https://e.com/a/README") + "]")
    print("[" + uri_filename_stem("https://e.com/a/.hidden") + "]")
    print("[" + uri_filename_stem("https://e.com/a/b%20c%2Etxt") + "]")

main()
```
```text
[gz]
[]
[]
[report.final.tar]
[README]
[.hidden]
[b c]
```

- Only the last point is the boundary: `report.final.tar.gz` ⇒ extension `gz` and stem `report.final.tar`.
- A name without a point has an empty extension and a stem equal to itself: `README`.
- The first point of the name is not the extension point: `.hidden` ⇒ empty extension and stem `.hidden`.
- `%2E` is decoded before this, so `b%20c%2Etxt` ⇒ stem `b c`.

## Reference 311 — The time of any zone: `zone_iso`, `system_zone` and `now_iso_system`

Time is not tied to any land and the output should not be either. The offset of any named zone is read from this system's own files (so the right date and time of any place in the world, with daylight saving and its past, with no external library). The zone name of the machine itself comes with `system_zone` and every unanswered question gives `None`; if nothing is readable the answer is UTC, not a fixed offset of one zone.

```ghoghnoos
import gh.time

fn main():
    let t = 1764787629000
    print(zone_iso("Asia/Tehran", t).unwrap_or("x"))
    print(zone_iso("Asia/Tokyo", t).unwrap_or("x"))
    print(zone_iso("Europe/Berlin", t).unwrap_or("x"))
    print(str(zone_offset_min("Asia/Tehran", t).unwrap_or(-9999)))
    print(str(zone_offset_min("Europe/Berlin", t).unwrap_or(-9999)))
    print(str(zone_exists("Asia/Tehran")) + " " + str(zone_exists("Nope/Nowhere")))
    print("utc=" + str(zone_offset_min("UTC", t).unwrap_or(-9999)))
    print("zone-found=" + str(len(system_zone()) > 0))
    let o = zone_offset_min(system_zone(), t).unwrap_or(-9999)
    print("same=" + str(system_offset_min(t) == o))

main()
```
```text
2025-12-03T22:17:09+03:30
2025-12-04T03:47:09+09:00
2025-12-03T19:47:09+01:00
210
60
true false
utc=0
zone-found=true
same=true
```

- `zone_offset_min(zone, at_ms)` gives the offset of that moment in minutes; `zone_iso` that moment on the wall clock of that zone; `zone_exists` the readability of the zone file.
- `system_zone` first reads the `TZ` of the environment, then `/etc/timezone`; `system_offset_min` with the same, otherwise reads `/etc/localtime` directly as the zone file, otherwise zero (UTC).
- `now_iso_system` and `now_date_system` give the same moment and date from the machine's view and the environment `TZ` changes their answer; in the sample above, for a definite output, the moment is taken fixed and the machine side only has its "being found" and "offset match" checked.
- An unknown zone gives `None` (`Nope/Nowhere` ⇐ false) and `UTC` always has offset zero.

## Reference 312 — The writing systems of the world: `locale_parse` and `locale_digits_text`

A programming language is not tied to one country and its output should not be either. `locale_parse` takes the language-territory tag (`fa`, `fa-IR`, `en-US`, `de-DE`, `ja-JP`, even `zh-Hant-TW`) and returns six writing decisions: decimal and thousands separators, native digits, the order of the three date fields, the default calendar, the first day of the week and holidays. An unknown tag falls to the neutral setting (Latin digits, decimal point, year-month-day order, Gregorian calendar) — never the habit of one region.

```ghoghnoos
import gh.locale

fn show(t: Str):
    let l = locale_parse(t)
    print(l.tag + " | " + l.calendar + " | " + l.date_order + " | " + l.decimal + l.group + " | " + l.digits + " | " + str(l.first_weekday))

fn main():
    show("fa-IR")
    show("en-US")
    show("de-DE")
    show("ja-JP")
    show("xx")
    print(locale_digits_text("2026-12-13", locale_parse("fa")))
    print(locale_digits_text("1234.5", locale_parse("ar-EG")))
    print(locale_decimal_point("3.14", locale_parse("de")))

main()
```
```text
fa-IR | jalali | ymd | ٫٬ | persian | 5
en-US | gregory | mdy | ., | latin | 6
de-DE | gregory | dmy | ,. | latin | 0
ja-JP | gregory | ymd | ., | latin | 6
xx | gregory | dmy | ., | latin | 0
۲۰۲۶-۱۲-۱۳
١٢٣٤.٥
3,14
```

- `fa-IR` the solar Hijri calendar, year-month-day order, decimal `٫` and thousands `٬`, Persian digits and Saturday as the start of the week.
- `en-US` month-day-year order and Sunday as the start of the week; `de-DE` decimal `,` and Monday as the start of the week; `ja-JP` year-month-day.
- `locale_digits_text` only writes ASCII digits as that language's digits and does not touch the other characters; `locale_decimal_point` replaces the decimal point with that language's mark.
- An unknown tag (`xx`) falls without error to neutral, not to one country's default.

## Reference 313 — Writing a number and date for each language: `locale_number_text` and `locale_date_text`

A number and date must not be written with one country's habit. `locale_number_text` writes a simple decimal text the way that language does: separated thousands, that language's decimal mark and its own native digits. `locale_date_text` arranges the three date fields in the order the locale says — year-month-day with `-`, day-month-year with `.`, month-day-year with `/` — and `locale_time_text` writes the hour in 24-hour form.

```ghoghnoos
import gh.locale

fn main():
    let us = locale_parse("en-US")
    let de = locale_parse("de-DE")
    let fa = locale_parse("fa-IR")
    let fr = locale_parse("fr-FR")
    print(locale_number_text("1234567.891", us))
    print(locale_number_text("1234567.891", de))
    print(locale_number_text("-1234.5", de))
    print(locale_number_text("1234567.891", fa))
    print(locale_number_text("1234567.891", fr))
    print(locale_number_text("42", us))
    print(locale_number_text("-7.5", us))
    print(locale_date_text(2026, 12, 3, us))
    print(locale_date_text(2026, 12, 3, de))
    print(locale_date_text(2026, 12, 3, fa))
    print(locale_date_text(2026, 12, 3, locale_parse("ja-JP")))
    print(locale_time_text(9, 5, 7, true, de))
    print(locale_time_text(9, 5, 7, false, fa))

main()
```
```text
1,234,567.891
1.234.567,891
-1.234,5
۱٬۲۳۴٬۵۶۷٫۸۹۱
1 234 567,891
42
-7.5
12/03/2026
03.12.2026
۲۰۲۶-۱۲-۰۳
2026-12-03
09:05:07
۰۹:۰۵
```

- Thousands are split from the right in threes and the minus sign stays outside the group: `-1234.5` in German ⇒ `-1.234,5`.
- Native digits come after arranging, so the Persian thousands mark also sits right: `۱٬۲۳۴٬۵۶۷٫۸۹۱`.
- The date order comes from the locale: American `12/03/2026`, German `03.12.2026`, Persian `۲۰۲۶-۱۲-۰۳`, Japanese `2026-12-03`.
- The hour is 24-hour and the second optional: `09:05:07` and `۰۹:۰۵`.

## Reference 314 — Native month names: `locale_months` and `locale_month_name`

A month name is a writing decision too, not one fixed world string. `locale_months` gives the twelve month names of that locale's calendar: Gregorian with language names (Persian, Arabic, German, French, Spanish, Italian, Portuguese, Dutch, Turkish, Russian, Hindi, Japanese, Chinese, Korean and English), the astronomical calendar with Persian names and the Islamic calendar with Hijri names. `locale_month_name` gives the name of one month 1..12; a month outside this range is `none`, not an error. A tag without a region falls to the neutral set (English) — the same rule as digits.

```ghoghnoos
import gh.locale
fn main():
    let fa = locale_parse("fa-IR")
    let de = locale_parse("de-DE")
    let ja = locale_parse("ja-JP")
    let ar_sa = locale_parse("ar-SA")
    print(locale_month_name(1, fa).unwrap_or("x"))
    print(locale_month_name(12, fa).unwrap_or("x"))
    print(locale_month_name(1, de).unwrap_or("x"))
    print(locale_month_name(3, de).unwrap_or("x"))
    print(locale_month_name(1, ja).unwrap_or("x"))
    print(locale_month_name(1, locale_parse("en")).unwrap_or("x"))
    print(locale_month_name(1, ar_sa).unwrap_or("x"))
    print(locale_month_name(0, fa).unwrap_or("x"))
    print(locale_month_name(13, fa).unwrap_or("x"))
main()
```
```text
فروردین
اسفند
Januar
März
1月
January
محرم
x
x
```

- The month name comes from the locale's calendar: `fa-IR` (astronomical) فروردین, `ar-SA` (Islamic) محرم, the rest Gregorian in their own language.
- `ar-SA` gives محرم not يناير: the Islamic calendar has its own Hijri names.
- Month 0 and 13 give `none` and `.unwrap_or` puts a replacement; no input causes a run error.

## Reference 315 — Weekdays and the long date: `locale_weekdays` and `locale_date_long`

A full date is three pieces: weekday, day of month and month name. `locale_weekdays` gives the seven weekday names from the first day of the week of that locale (`fa-IR` from Saturday, `en-US` from Sunday) and `locale_weekday_name` the name of one day by the number that the locale itself uses for "first day of the week" and "weekend": 0 = Monday ... 6 = Sunday. `locale_date_long` writes the date with the month name — "December 3, 2026" for month-first, "3 Dezember 2026" for day-first, "2026年12月3日" for Japanese and Chinese, "2026년 12월 3일" for Korean — and writes digits with that language's digits. `locale_weekday_of` computes the weekday of a Gregorian date from the date itself, with no table.

```ghoghnoos
import gh.locale
fn main():
    let fa = locale_parse("fa-IR")
    let en = locale_parse("en-US")
    let ar = locale_parse("ar-SA")
    let ja = locale_parse("ja-JP")
    print(locale_weekdays(fa)[0] + "/" + locale_weekdays(fa)[6])
    print(locale_weekdays(en)[0] + "/" + locale_weekdays(en)[6])
    print(locale_weekday_name(6, ar).unwrap_or("x"))
    print(locale_weekday_name(7, fa).unwrap_or("x"))
    print(locale_date_long(2026, 12, 3, en).unwrap_or("x"))
    print(locale_date_long(2026, 12, 3, ja).unwrap_or("x"))
    print(locale_date_long(2026, 12, 3, fa).unwrap_or("x"))
    let w = locale_weekday_of(2026, 12, 3).unwrap_or(0)
    print(locale_weekday_name(w, en).unwrap_or("x"))
    print(locale_date_long(2026, 13, 3, en).unwrap_or("x"))
    print(locale_weekday_of(2026, 2, 30).unwrap_or(-1) + 0)
main()
```
```text
شنبه/جمعه
Sunday/Saturday
الأحد
x
December 3, 2026
2026年12月3日
۱۲ آذر ۱۴۰۵
Thursday
x
-1
```

- Days 0..6 are the same index as the locale itself, so `locale_weekend` and `locale_first_weekday` and the weekday name of one language count the same; 7 is `none`.
- `locale_date_long` takes a Gregorian date (the same calendar the wall clock writes) and if the locale's calendar is different, first converts: `fa-IR` with `2026-12-03` ⇒ "۱۲ آذر ۱۴۰۵", `ar-SA` gives its own Hijri date.
- `locale_weekday_of` computes the weekday from the Gregorian date itself and an impossible date (30 February, month 13) is `none`; no run error happens.

## Reference 316 — Calendar conversion and the full date: `date_to_jalali` and `locale_date_full`

The calendars work on one shared day number, so conversion is round-trip. `date_to_jalali` and `date_to_hijri` take a Gregorian date to the astronomical and Hijri calendars and `jalali_to_date` and `hijri_to_date` bring them back. `locale_date_full` writes the full date with the weekday: the weekday is read from the Gregorian date and the day and month from the locale's own calendar; Persian and Arabic put their own comma ("،").

```ghoghnoos
import gh.locale
import gh.time
fn main():
    let fa = locale_parse("fa-IR")
    let en = locale_parse("en-US")
    print(locale_date_full(2026, 12, 3, en).unwrap_or("x"))
    print(locale_date_full(2026, 12, 3, fa).unwrap_or("x"))
    print(locale_date_full(2026, 2, 30, en).unwrap_or("x"))
    let back = jalali_to_date(date_to_jalali(Date(year: 2026, month: 12, day: 3)))
    print("\{back.year}-\{back.month}-\{back.day}")
    let h = date_to_hijri(Date(year: 2026, month: 12, day: 3))
    print("\{h.year}-\{h.month}-\{h.day}")
    let d = hijri_to_date(Hijri(year: 1448, month: 6, day: 22))
    print("\{d.year}-\{d.month}-\{d.day}")
main()
```
```text
Thursday, December 3, 2026
پنجشنبه، ۱۲ آذر ۱۴۰۵
x
2026-12-3
1448-6-22
2026-12-3
```

- The conversions work on one day number, so `jalali_to_date(date_to_jalali(d))` returns the same `d` and so does Hijri.
- `locale_date_full` reads the weekday from the Gregorian date (2026-12-03 is a Thursday) but the month from the locale's calendar, so `fa-IR` writes "۱۲ آذر ۱۴۰۵".
- An impossible date (30 February, month 13) is `none` and no run error happens.

## Reference 317 — Short month and day names, and 12-hour time: `locale_month_short` and `locale_time_long`

A narrow date column does not fit the full name, but shortening has a rule too: every language has its own short form ("Mar", "März", "janv.") and a language that does not write its months short takes the full name — no suffix or cut is made up by us. The astronomical and Hijri calendars give full names too. `locale_month_short` and `locale_weekday_short` have the same two rules and an out-of-range date is `none`. The hour has two customs too: languages that write 24-hour take the hour untouched (`locale_meridiem` is `none` for them), and languages that write 12-hour take a before or after noon label; `locale_hour12` brings the same hour onto a 12-hour face (0 and 12 both 12, 13 becomes 1) and `locale_time_long` writes the hour by the language's own custom.

```ghoghnoos
import gh.locale
fn main():
    let en = locale_parse("en-US")
    let de = locale_parse("de-DE")
    let fa = locale_parse("fa-IR")
    print(locale_month_short(3, en).unwrap_or("x"))
    print(locale_month_short(3, de).unwrap_or("x"))
    print(locale_month_short(3, fa).unwrap_or("x"))
    print(locale_month_short(14, en).unwrap_or("x"))
    print(locale_weekday_short(0, en).unwrap_or("x"))
    print(locale_weekday_short(6, de).unwrap_or("x"))
    print(locale_weekday_short(7, en).unwrap_or("x"))
    print(locale_meridiem(9, en).unwrap_or("24h"))
    print(locale_meridiem(9, de).unwrap_or("24h"))
    print(locale_meridiem(21, fa).unwrap_or("24h"))
    print(str(locale_hour12(0, en).unwrap_or(0)))
    print(str(locale_hour12(13, en).unwrap_or(0)))
    print(locale_time_long(9, 5, 0, false, en).unwrap_or("x"))
    print(locale_time_long(21, 5, 7, true, en).unwrap_or("x"))
    print(locale_time_long(9, 5, 0, false, de).unwrap_or("x"))
    print(locale_time_long(9, 5, 0, false, fa).unwrap_or("x"))
    print(locale_time_long(9, 60, 0, false, en).unwrap_or("x"))
main()
```
```text
Mar
März
خرداد
x
Mon
So.
x
AM
24h
ب.ظ
12
1
9:05 AM
9:05:07 PM
09:05
۹:۰۵ ق.ظ
x
```

- `locale_month_short` and `locale_weekday_short` have a short table only for a language that has a short form; `fa-IR` gives the full month of its own calendar ("خرداد" for astronomical month 3) and the full day, so shortening never breaks a word apart.
- The weekday index is the same 0..6 with Monday at 0 that `locale_weekday_name` and `locale_first_weekday` use; 7 is `none`.
- `locale_meridiem` is `none` for `de-DE` because it writes 24-hour, and `locale_hour12` also gives `none` for that language so nobody writes hour 13 as 1 without a label.
- `locale_time_long` writes the 12-hour time without a leading zero and with the language's own digits ("۹:۰۵ ق.ظ"), and leaves a 24-hour language to `locale_time_text` ("09:05").
- A minute or second outside 0..59 and an hour outside 0..23 is `none`; no hour is wrapped around.

## Reference 318 — Intersection and difference of intervals: `iv_intersect` and `iv_subtract`

Two questions that come up when cutting intervals: "where do these two meet" and "if we take this one from that one, what remains". `iv_intersect` gives the common part and because the bounds are closed, two touching intervals share a point and their intersection is a one-point interval. `iv_subtract` gives the remainder as a list of intervals: if b cuts one end of a one piece remains, if it is inside a two pieces, and if it covers all of a none. `iv_intersect_list` takes the same intersection for all intervals of a list and `iv_minus_list` subtracts one interval from all intervals of a list; the intervals of the first list are merged with `iv_merge_all` so each touching mass is cut once.

```ghoghnoos
import gh.interval
fn show(iv: [Int]) -> Str:
    if len(iv) == 0:
        return "تهی"
    return "[\{iv[0]},\{iv[1]}]"
fn show_all(ivs: [[Int]]) -> Str:
    var s = ""
    for iv in ivs:
        if len(s) > 0:
            s = s + " "
        s = s + show(iv)
    if len(s) == 0:
        return "هیچ"
    return s
fn main():
    print(show(iv_intersect([1, 5], [3, 8])))
    print(show(iv_intersect([1, 3], [3, 5])))
    print(show(iv_intersect([1, 3], [5, 9])))
    print(show_all(iv_subtract([1, 9], [4, 5])))
    print(show_all(iv_subtract([1, 9], [-2, 3])))
    print(show_all(iv_subtract([1, 4], [1, 4])))
    print(show(iv_intersect_list([[1, 10], [3, 12], [8, 20]])))
    print(show_all(iv_minus_list([0, 20], [[2, 4], [4, 6], [15, 16]])))
main()
```
```text
[3,5]
[3,3]
تهی
[1,3] [6,9]
[4,9]
هیچ
[8,10]
[0,1] [7,14] [17,20]
```

- The intersection of separate intervals is the empty interval (`len(iv) == 0`), not an error and not a zero interval.
- `iv_subtract` gives a list because the remainder can be two pieces; the difference of equal intervals is "none" and the difference of a separate interval returns a itself.
- `iv_intersect_list` gives the empty interval for an empty list and an all-empty list; a single interval gives itself.
- `iv_minus_list` first calls `iv_merge_all`, so `[2,4]` and `[4,6]` become one mass `[2,6]` and the remainder is `[0,1] [7,14] [17,20]`.

## Reference 319 — Shift, widen, cut and symmetric difference of intervals: `iv_shift`, `iv_pad`, `iv_split_at`, `iv_contains_all` and `iv_xor`

Five everyday jobs on one interval, each with its own boundary rule. `iv_shift` moves both ends with a number and does not touch the length. `iv_pad` opens from both sides: a positive number widens the interval and a negative narrows it, and if the two ends pass each other an empty interval comes. `iv_split_at` cuts the interval at a point and throws that point away, so cutting on one end gives a one-piece remainder and cutting a one-point interval at that point gives none. `iv_contains_all` asks whether all points of a list are in the interval and is true for an empty list. `iv_xor` gives the parts that are in one of the two intervals and not in the other, sorted by start.

```ghoghnoos
import gh.interval
fn show(iv: [Int]) -> Str:
    if len(iv) == 0:
        return "تهی"
    return "[\{iv[0]},\{iv[1]}]"
fn show_all(ivs: [[Int]]) -> Str:
    var s = ""
    for iv in ivs:
        if len(s) > 0:
            s = s + " "
        s = s + show(iv)
    if len(s) == 0:
        return "هیچ"
    return s
fn main():
    print(show(iv_shift([1, 5], 3)))
    print(show(iv_pad([5, 9], 2)))
    print(show(iv_pad([5, 9], -3)))
    print(show_all(iv_split_at([1, 9], 5)))
    print(show_all(iv_split_at([1, 9], 1)))
    print(show_all(iv_split_at([4, 4], 4)))
    print(iv_contains_all([1, 5], [1, 3, 5]))
    print(iv_contains_all([1, 5], [1, 6]))
    print(show_all(iv_xor([1, 5], [3, 8])))
    print(show_all(iv_xor([5, 9], [1, 4])))
main()
```
```text
[4,8]
[3,11]
تهی
[1,4] [6,9]
[2,9]
هیچ
true
false
[1,2] [6,8]
[1,4] [5,9]
```

- `iv_shift` and `iv_pad` keep an empty interval empty; `iv_pad` with a negative `k` larger than the length gives empty, because `iv_make` knows an end smaller than the start as empty.
- `iv_split_at` removes the cut point: cutting `[1,9]` at `1` gives the remainder `[2,9]`, not the whole interval.
- `iv_contains_all` is true for an empty list and false for an empty interval with any point; the bounds are part of the interval.
- `iv_xor` is the same `iv_subtract` in two directions and sorts the output with `iv_merge_all`; equal intervals give "none" and separate intervals both, with the smaller start first.

## Reference 320 — Adding and removing a member, and union and intersection of several sets: `insert_member`, `remove_member`, `union_all` and `intersect_all`

Four operations on sets that are lists. `insert_member` adds the member to the end only if it was not there and `remove_member` takes back all its repeats. `union_all` makes several sets one in first-appearance order and `intersect_all` gives those members of the first set that are in all the rest too. None changes the input list in place and the output is always a fresh list.

```ghoghnoos
import gh.sets
fn main():
    let empty: [[Int]] = []
    let none: [Int] = []
    print(insert_member([1, 2, 3], 2))
    print(insert_member([1, 2, 3], 4))
    print(remove_member([1, 2, 2, 3], 2))
    print(remove_member([1, 2], 9))
    print(union_all([[1, 2], [2, 3], [3, 4]]))
    print(union_all(empty))
    print(intersect_all([[1, 2, 3, 2], [2, 3, 4], [3, 2]]))
    print(intersect_all([[1, 2], none]))
main()
```
```text
[1, 2, 3]
[1, 2, 3, 4]
[1, 3]
[1, 2]
[1, 2, 3, 4]
[]
[2, 3]
[]
```

- `insert_member` does not touch the earlier order and puts the new member at the end; a member that is there is not repeated.
- `remove_member` takes back all repeats, not one; a member that is not there returns the list unchanged.
- `union_all` on an empty list of sets gives an empty list and makes the inner repeats of each set one too.
- `intersect_all` brings a repeated member of the first set once and if any of the sets is empty the result is empty.

## Reference 321 — Subset and superset, proper and equal: `superset_of`, `proper_subset_of` and `proper_superset_of`

Three complementary questions about two sets. `subset_of` was there already; these three bring the opposite direction and the "proper" case: a proper subset means it is a subset but not equal to it, so the same `subset_of` minus `same_set`.

```ghoghnoos
import gh.sets

fn main():
    let a = [1, 2, 3]
    let b = [2, 3]
    print(superset_of(a, b))
    print(superset_of(b, a))
    print(proper_superset_of(a, b))
    print(proper_subset_of(b, a))
    print(proper_subset_of(a, a))
    print(proper_superset_of(a, a))
main()
```
```text
true
false
true
true
false
false
```

- `superset_of(a, b)` is exactly `subset_of(b, a)`: every member of b must be in a.
- `proper_subset_of` and `proper_superset_of` reject the equal case; for `a` with itself both are false, although `subset_of` is true.
- Repeats and order have no effect in these three, because `subset_of` checks by membership and `same_set` by being free of repeats.

## Reference 322 — Toggling a member, all subsets and the Cartesian product: `toggle_member`, `power_set` and `cartesian`

Three set jobs that were not there before. `toggle_member` removes a member if it is there and adds it if not; `power_set` builds all subsets; `cartesian` all ordered pairs of two sets.

```ghoghnoos
import gh.sets

fn main():
    print(toggle_member([1, 2, 3], 2))
    print(toggle_member([1, 2, 3], 4))
    print(power_set([1, 2, 3]))
    print(power_set([7, 7]))
    print(power_set([]))
    let a: [Str] = ["a", "b"]
    let b: [Str] = ["x", "y"]
    print(cartesian(a, b))
    let e: [Str] = []
    print(cartesian(e, b))
main()
```
```text
[1, 3]
[1, 2, 3, 4]
[[], [1], [2], [1, 2], [3], [1, 3], [2, 3], [1, 2, 3]]
[[], [7]]
[[]]
[["a", "x"], ["a", "y"], ["b", "x"], ["b", "y"]]
[]
```

- `toggle_member` on a member that is there removes all its repeats (like `remove_member`) and on a member that is not there adds one at the end (like `insert_member`).
- `power_set` comes in binary counting order: first empty, then with each new member all earlier subsets are repeated once with that member; so its size is fixed at two to the power of the number of unique members and it gets expensive for a large list.
- `power_set` brings an input repeat once and an empty input gives one subset (empty itself), not zero.
- `cartesian` makes the repeats of both sides one and keeps first-appearance order; an empty side gives an empty result.
- All three are generic and the type comes from the first argument; for two lists of the same type, give at least one in a typed variable (`let a: [Str] = ...`), because two constant lists of the same type in one call do not satisfy inference.

## Reference 323 — First index, swapping two cells and counting distinct members: `index_of_first`, `swap_at` and `count_distinct`

Three common tools on a list that complete `index_of_last` and `sort_int`. `index_of_first` gives the first appearance, `swap_at` swaps two cells and `count_distinct` counts how many different values we have.

```ghoghnoos
import gh.lists

fn main():
    print(index_of_first([3, 1, 3], 3))
    print(index_of_first([3, 1, 3], 9))
    print(swap_at([1, 2, 3], 0, 2))
    print(swap_at([1, 2, 3], 1, 1))
    print(swap_at([1, 2, 3], 0, 5))
    print(count_distinct([1, 2, 2, 3, 1]))
    let s: [Str] = ["a", "b", "a"]
    print(count_distinct(s))
    let e: [Int] = []
    print(count_distinct(e))
main()
```
```text
Some(0)
None
[3, 2, 1]
[1, 2, 3]
[1, 2, 3]
3
2
0
```

- `index_of_first` returns the first appearance and says absence of the value with `None`, exactly the pair of `index_of_last`.
- `swap_at` always gives a fresh list and the input stays untouched; an index outside the range (negative or larger than the last) means the same list unchanged, not an error.
- `swap_at(xs, i, i)` is the same list and is good for the caller to avoid a special case in the code.
- `count_distinct` counts the unique members and the input order has no effect; an empty list gives zero.
- All three are generic and the type comes from the argument; for an empty list, give a typed variable (`let e: [Int] = []`) because an untyped empty constant does not make the type clear.



## Reference 324 — The index family with a condition: `find_index_last` and `find_index_all`

`find_index` was the only member of the family until today: the first index that satisfies the condition. Its two counterparts came — the last index and all indices.

```ghoghnoos
import gh.lists

fn main():
    print(find_index([5, 8, 5, 8], (n) => n > 4))
    print(find_index_last([5, 8, 5, 8], (n) => n > 4))
    print(find_index_all([5, 8, 5, 8], (n) => n > 4))
    print(find_index_last([5, 8, 5, 8], (n) => n > 100))
    print(find_index_all([5, 8, 5, 8], (n) => n > 100))
main()
```
```text
Some(0)
Some(3)
[0, 1, 2, 3]
None
[]
```

- `find_index_last` gives the last satisfying member in `Option[Int]`; absence means `None`, in line with `find_index` and `index_of_last`.
- `find_index_all` gives all satisfying indices in ascending order; if no member was there it gives an empty list, not `None` — because "none" for several answers is an empty list.
- Both are generic and take the condition with the same `(x) => ...` that `find_index` takes.

## Reference 325 — Integer ranks: `median_i`, `quantile_i` and `percentile_rank_i`

`median` and `percentile` were for `[Float]` and gave `Option`. For integer counts three functions came that, in line with `min_i`/`max_i`/`mode_i`, always give `Int` and answer an empty list with `0`.

```ghoghnoos
import gh.math

fn main():
    print(median_i([3, 1, 2, 9, 4]))
    print(median_i([4, 1, 3, 2]))
    print(quantile_i([1, 2, 3, 4, 5], 90))
    print(quantile_i([1, 2, 3, 4, 5], 0))
    print(percentile_rank_i([10, 20, 30, 40], 20))
    let e: [Int] = []
    print(median_i(e), quantile_i(e, 50), percentile_rank_i(e, 7))
main()
```
```text
3
2
5
1
50
0 0 0
```

- `median_i` for an even count gives the smaller of the two middle ones; it does not take the mean because the result is `Int`. (That is the same difference as with decimal `median`.)
- `quantile_i(xs, p)` takes the nearest rank: `ceil(n·p/100)` in the sorted list, at least 1, so `p=۰` gives the minimum and `p=۱۰۰` the maximum. A `p` outside `[0, 100]` is clipped, not an error.
- `percentile_rank_i(xs, v)` rounds down the percent of members `≤ v`: of the four members `[10, 20, 30, 40]` two are up to 20 ⇒ `50`.
- None of the three sorts the list in place; they work on a sorted copy and the input stays untouched.

## Reference 326 — Modes and the interquartile range: `mode_all_i`, `mode_count_i` and `iqr_i`

`mode_i` gave only one mode and took the smaller on a tie, so there was no way to see "all equal modes". These three functions complete the same family and like the rest of the `_i`s always give `Int` or `[Int]`, not `Option`.

```ghoghnoos
import gh.math

fn main():
    print(mode_all_i([3, 1, 3, 2, 2]))
    print(mode_count_i([5, 5, 1, 1, 9]))
    print(iqr_i([1, 2, 3, 4, 5, 6, 7, 8]))
    let e: [Int] = []
    print(mode_all_i(e), mode_count_i(e), iqr_i(e))
main()
```
```text
[2, 3]
2
4
[] 0 0
```

- `mode_all_i` gives all values with the highest frequency, ascending and without repeat; in `[3, 1, 3, 2, 2]` both 3 and 2 came twice ⇒ `[2, 3]`.
- `mode_count_i` is that maximum frequency itself; for `[5, 5, 1, 1, 9]` the value 2, because two values share the record.
- `iqr_i` is the difference of the 75th and 25th percentiles with the same rank definition as `quantile_i`; for 1 to 8 the ranks become 6 and 2 ⇒ `6 - 2 = 4`. Three equal values give a zero range.
- An empty list answers all three with zero/empty list and none changes the input in place.

## Reference 327 — Fitting a line: `fit_width`, `wrap_lines` and `justify_line`

`truncate` only cuts and `wrap_text` gave one multi-line string. These three functions complete fitting text in a fixed width: filling to the exact width, breaking into a list of lines, and two-sided alignment.

```ghoghnoos
import gh.strings

fn main():
    print(fit_width("سلام دنیا", 6, " "))
    print(wrap_lines("یک دو سه چهار", 7))
    print(justify_line("یک دو", 10))
    print(len(justify_line("یک", 6)))
main()
```
```text
سلام …
["یک دو", "سه چهار"]
یک      دو
6
```

- `fit_width(s, width, fill)` makes the length exactly `width`: a longer one is cut with `truncate` (the last character is "…") and a shorter one is filled with `pad_right`. A zero or negative width gives the empty string.
- `wrap_lines(text, width)` gives the list of lines (unlike `wrap_text`, which gives a multi-line string) and breaks a word longer than the width itself, so no line goes past `width`: `abcdefgh` at width 3 becomes `["abc", "def", "gh"]`.
- `justify_line(s, width)` makes runs of spaces one and spreads the extra evenly among the words; the first spaces get one more so the sum is exactly `width`. A single-word line is simply filled.
- Counting is by character everywhere, not by byte, so Persian text is aligned right.

## Reference 328 — Camera: `camera_open`, `camera_frame` and `camera_draw`

The `camera_*` family opens a V4L2 camera and draws its frame on the canvas. `camera_open(path)` gives a handle and `-1` if the device is not there; `camera_width`, `camera_height` and `camera_name` give that handle's details; `camera_frame(h, timeout_ms)` returns a raw YUYV frame and an empty string if there is no frame; and `camera_draw(h, x, y, w, hgt)` draws the fresh frame in that rectangle. You do not write the `site` argument — the code generator passes the current canvas itself, exactly like `fill_rect`.

```ghoghnoos
fn main():
    let frame = "LULU"
    let rgb = yuyv_to_rgb(frame, 2, 1)
    print(bytes_len(rgb), byte_at(rgb, 0), byte_at(rgb, 1), byte_at(rgb, 2))
main()
```
```text
6 1 122 0
```

- `yuyv_to_rgb(frame, w, h)` is the same internal conversion of `camera_draw` and can be called separately too: each pixel gives three RGB bytes, so a 2×1 frame is six bytes. For `Y=۷۶` and `U=V=۸۵` the colour is roughly light gray: `(1, 122, 0)`.
- In the frame loop keep the same order: get a fresh `camera_frame`, draw with `camera_draw`, then `present()`. Close the handle at the end with `camera_close(h)` and do not close `-1`.
- `camera_open` on a machine that has no video device gives `-1` and the program should see that, not crash; the same behaviour holds in an environment without a display.

## Reference 329 — Editing the query string: `uri_query_set`, `uri_query_has`, `uri_query_keys` and two address functions

Reading the query was there with `uri_query_get` and `uri_query_all`, but changing it was not: to build a fresh address with a fresh parameter we had to build the string by hand. `uri_query_set(q, name, value)` replaces the key with one fresh value — it drops all occurrences of that key and puts one fresh pair at the end, because two same-named values are usually a bug not a wish. `uri_query_has` says whether the key is there (a key without a value is there too), `uri_query_keys` gives the keys in order and decoded, and `uri_url_query_set` and `uri_url_query_without` do the same two jobs on a full address and keep the `#...` fragment in its place.

```ghoghnoos
import gh.uri

fn main():
    let q = "a=1&b=x%20y&a=2"
    print(uri_query_set(q, "a", "9"))
    print(uri_query_set(q, "c", "3"))
    print(uri_query_has(q, "b"), uri_query_has(q, "z"))
    print(uri_query_keys(q))
    print(uri_url_query_set("https://h/p?x=1#f", "x", "2"))
    print(uri_url_query_without("https://h/p?x=1&y=2#f", "x"))

main()
```
```text
b=x%20y&a=9
a=1&b=x%20y&a=2&c=3
true false
["a", "b", "a"]
https://h/p?x=2#f
https://h/p?y=2#f
```

- `uri_query_set` writes the key with percent encoding (`uri_pct_encode`), but keeps the other pieces of the query as they are: `b=x%20y` stays the same and `%20` is not encoded again.
- The key's place is always the end of the query; the order of the other keys is kept and an empty query gives only the fresh pair (`k=v`).
- `uri_query_keys` gives a repeated key as many times as it occurs (`["a", "b", "a"]`) and also counts a key without a value (`?x&y=2`); for values call `uri_query_all`.
- `uri_url_query_set` and `uri_url_query_without` take the query from the address, change it and put it back with `uri_with_query`; so the fragment stays in its place and no useless `?` is left.

## Reference 330 — Linear map and general determinant: `mat_vec_mul`, `mat_minor`, `mat_det` and `mat_pow`

The `gh.matrix` family had row, column and the product of two matrices until now, but four needs waited behind the door: multiplying a matrix by a vector (`mat_vec_mul`), taking a minor (`mat_minor`) for determinant expansion, the determinant itself for any size (`mat_det`), and matrix power (`mat_pow`). The general determinant is computed with the Bareiss algorithm: each step does only multiplication and subtraction and **exact division**, so the integer result is not spoiled by any rounding and stays right on large numbers too.

```ghoghnoos
import gh.matrix

fn main():
    let m = [[2, 1], [3, 4]]
    print(mat_vec_mul(m, [1, 2]))
    print(mat_vec_mul(m, [1, 2, 3]))
    print(mat_minor([[1, 2, 3], [4, 5, 6], [7, 8, 9]], 0, 1))
    print(mat_minor([[1, 2], [3, 4]], 2, 0))
    print(mat_det([[1, 2], [3, 4]]), mat_det3([[1, 2, 3], [4, 5, 6], [7, 8, 10]]))
    print(mat_det([[2, 0, 1, 3], [1, 4, 0, 2], [0, 3, 5, 1], [6, 1, 2, 0]]))
    print(mat_det([[1, 2], [3, 4], [5, 6]]), mat_det([[9]]))
    print(mat_pow([[1, 1], [0, 1]], 0), mat_pow([[2, 0], [0, 2]], 3))
    print(mat_pow([[1, 2], [3, 4]], -1), mat_pow([[1, 2, 3], [4, 5, 6]], 2))

main()
```
```text
[4, 11]
[]
[[4, 6], [7, 9]]
[]
-2 -3
-388
0 9
[[1, 0], [0, 1]] [[8, 0], [0, 8]]
[] []
```

- `mat_vec_mul(m, v)` gives entry `i` as the sum of `m[i][t] * v[t]`; if the vector length is not the same as the column count, it gives an empty list — like the usual rule of this family that the answer to an error is an empty list, not a crash.
- `mat_minor(m, r, c)` cuts row `r` and column `c` and gives the `(n-1)×(n-1)` matrix; out of range gives an empty matrix. With this and `mat_det` you can write the determinant recursively too, but Bareiss is faster.
- `mat_det` gives 0 on a non-square or empty matrix and stands beside `mat_det2` and `mat_det3`: the same 3×3 matrix gives `-3` by both paths. A determinant of zero means the matrix is not invertible — this same number makes the invertibility question one line.
- `mat_pow(m, k)` gives identity (`mat_identity`) for power zero, an empty list for a negative power and a non-square matrix, and fast exponentiation brings the number of products from `k` to the logarithm of `k`; so `mat_pow(m, 20)` is computed with a few products.

## Reference 331 — Strongly connected components and the spanning forest: `scc_of`, `scc_count`, `mst_edges` and `mst_weight`

`gh.graph` had a path and a cycle and a topological order until now, but two structural questions waited behind the door: "which nodes can reach each other both ways?" and "which lightest edges connect them all?" The strongly connected components are counted by the Kosaraju method: one depth-first traversal gives a finish order and a second traversal on the reversed graph in the reverse of that order separates the components. Both traversals are stack-based and not recursive so a large graph does not fill the call stack.

```ghoghnoos
import gh.graph

fn main():
    let g1 = [[1], [2], [0, 3], []]
    print(scc_of(g1), scc_count(g1))
    let g2 = [[1, 2], [2], []]
    print(scc_of(g2), scc_count(g2))
    print(scc_of([]), scc_count([]))
    let adj = [[1, 2], [0, 3], [0, 3], [1, 2]]
    let ws = [[4, 1], [4, 2], [1, 3], [2, 3]]
    print(mst_edges(adj, ws), mst_weight(adj, ws))
    let adj2 = [[1], [0], []]
    let ws2 = [[7], [7]]
    print(mst_edges(adj2, ws2), mst_weight(adj2, ws2))
    print(mst_edges(adj, [[-1, 1], [4, 2], [1, 3], [2, 3]]), mst_weight(adj, [[-1, 1], [4, 2], [1, 3], [2, 3]]))

main()
```
```text
[0, 0, 0, 1] 2
[0, 1, 2] 3
[] 0
[[0, 2, 1], [2, 3, 3], [3, 1, 2]] 6
[[0, 1, 7]] 7
[] -1
```

- `scc_of` gives each node its component number, from 0 and one after another; nodes of one component have the same number and two nodes with the same number can reach each other both ways without exception. An empty graph gives an empty list and an out-of-range neighbour is ignored.
- `scc_count` is the count of those same components; a directed acyclic graph (`g2`) gives each node its own component, and the loop `0←1←2←0` makes all three one.
- `mst_edges` reads the graph as **undirected**: the edge `u → v` with the same weight goes from `v` to `u` too. Its algorithm is Prim and at each step it takes the lightest edge that joins a fresh node to the tree; the result is `[u, v, weight]` in the order of choice.
- A separate component gets its own tree, so a disconnected graph also has an answer: `adj2` with the lone node gives `[0, 1, 7]` and total 7. A negative weight makes the answer meaningless, so `mst_weight` gives the number −1 and `mst_edges` an empty list.

## Reference 332 — Order guard, merging and the largest ones: `is_sorted_i`, `merge_sorted_i`, `sort_desc_int` and `top_k_int`

Ascending sort and binary search were already in `gh.lists`, but four everyday jobs were still written by hand: before binary search someone had to check the list is sorted, two sorted lists had to be merged in one pass, reports often want descending not ascending, and "the three largest" took half a page of code. All four functions give a fresh list without changing the input, and `sort_by` stays stable, so equal members keep their original order.

```ghoghnoos
import gh.lists

fn main():
    print(is_sorted_i([]), is_sorted_i([3]), is_sorted_i([1, 2, 2, 3]), is_sorted_i([1, 3, 2]))
    print(merge_sorted_i([1, 4, 9], [2, 3, 10]))
    print(merge_sorted_i([], [2, 3]), merge_sorted_i([1], []))
    print(sort_desc_int([3, 1, 4, 1, 5]), sort_desc_int([]))
    print(top_k_int([5, 1, 4, 2, 3], 2), top_k_int([5, 1, 4], 0), top_k_int([5, 1], 9))
main()
```
```text
true true true false
[1, 2, 3, 4, 9, 10]
[2, 3] [1]
[5, 4, 3, 1, 1] []
[5, 4] [] [5, 1]
```

- `is_sorted_i` does not break on equality: `[1, 2, 2, 3]` is sorted and only a strict drop (`[1, 3, 2]`) is rejected. An empty and a one-member list are always true, so this guard costs nothing before `binary_search_i`.
- `merge_sorted_i` merges two **sorted** lists in one pass and on equality gives the benefit to the first list, so it is stable. If the input is not sorted the output is not sorted either — its guard is `is_sorted_i`.
- `sort_desc_int` is the same `sort_by` with a `>` comparison, not reversing an ascending list: that way equal members are not moved and the original order stays.
- `top_k_int` gives the first k members after descending sort; k less than one gives an empty list, and k more than the length gives all members descending (`[5, 1]` with k=9 is those same two members). For very large lists where only the head of the list is needed, this function sorts the whole list — the same cost as sort, no more.

## Reference 333 — Remainder, sign and range: `dec_mod`, `dec_sign`, `dec_clamp` and `dec_between`

Four everyday questions on a decimal number still had no library answer: the remainder of division, the sign (negative/zero/positive), falling in a range, and whether it is in a range or not. The remainder has exactly the rule of `dec_trunc`, that is, division is rounded toward zero and the result has the sign of the dividend; if the number is divisible by the divisor the result is exact zero. Clamping and range checking are both closed ranges and both sort swapped ends themselves, so `dec_clamp(5, 10, 0)` gives `5` too.

```ghoghnoos
import gh.numeric

fn main():
    let a = dec_from_str("-7.5")
    let b = dec_from_str("2")
    print(dec_to_str(dec_mod(a, b)), dec_to_str(dec_mod(dec_from_str("7.5"), b)))
    print(dec_to_str(dec_mod(dec_from_str("7.5"), dec_from_str("2.5"))), dec_to_str(dec_mod(dec_from_int(10), dec_from_int(3))))
    print(dec_to_str(dec_mod(dec_from_int(5), dec_from_int(0))))
    print(dec_sign(a), dec_sign(dec_from_int(0)), dec_sign(dec_from_int(3)))
    print(dec_to_str(dec_clamp(dec_from_int(15), dec_from_int(0), dec_from_int(10))), dec_to_str(dec_clamp(dec_from_int(0 - 1), dec_from_int(0), dec_from_int(10))))
    print(dec_to_str(dec_clamp(dec_from_int(5), dec_from_int(10), dec_from_int(0))))
    print(dec_between(dec_from_int(10), dec_from_int(0), dec_from_int(10)), dec_between(dec_from_str("10.5"), dec_from_int(0), dec_from_int(10)))
main()
```
```text
-1.5 1.5
0 1
0
-1 0 1
10 0
5
true false
```

- `dec_mod` raises both sides to a common scale before dividing, so no digit is lost on the way: `7.5 % 2.5` is exact zero, not a rounded zero. The result's sign is the dividend's — `-7.5 % 2` becomes `-1.5` and `7.5 % -2` becomes `1.5` — and division by zero, like `dec_div` and `big_div`, gives zero so a program that falls on empty data does not stop.
- `dec_sign` has three states not two: `-1`, `0` and `1`. Zero at any scale is zero, because `dec_make` normalizes zero digits.
- `dec_clamp` and `dec_between` both take the range as closed, so both ends are accepted: `10` is in `[0, 10]` and `10.5` is not. If the two ends come swapped, they are sorted and the behaviour stays the same.

## Reference 334 — Around primes: `next_prime`, `prev_prime`, `prime_gap` and `prime_pi`

Four usual questions about prime numbers: the first prime after n, the largest prime before n, the gap between these two around n, and the count of primes up to n. The search goes through the same `is_prime` and each edge is explicit: `next_prime` for n smaller than 2 always gives 2, and `prev_prime` for n ≤ 2 gives zero so that "no earlier prime" stays separate from "found 2".

```ghoghnoos
import gh.math

fn main():
    print(next_prime(10), next_prime(1), next_prime(28))
    print(prev_prime(10), prev_prime(3), prev_prime(2))
    print(prime_gap(10), prime_gap(13), prime_gap(1))
    print(prime_pi(30), prime_pi(100), prime_pi(1))
main()
```
```text
11 2 29
7 2 0
1 4 1
10 25 0
```

- `next_prime` skips even numbers and tests only odd candidates; for n smaller than 2 the answer is always 2, so `next_prime(1)` becomes 2 and `next_prime(2)` becomes 3.
- `prev_prime(3)` becomes 2, not 1: the number 2 is the only even prime and an odd-only search must not miss it — right here on the way we fell into a trap once and fixed it in `prime_gap` too.
- `prime_gap` gives the distance from the largest prime smaller than or equal to n to the first prime after it; if n itself is not prime, the gap is counted from n to the first prime after it and `prime_gap(10)` becomes 4 (from 7 to 11). For n < 2 the gap is to the first prime: `prime_gap(1)` becomes 1.
- `prime_pi` is the count of primes up to n: `prime_pi(30)` becomes 10 and `prime_pi(100)` becomes 25. Its growth rate is quadratic; for large ranges do not use binary search on it.

## Reference 335 — Back end, reverse rotation, window sums and even cutting: `pop_back`, `unrotate`, `window_sums` and `chunked`

The queue family lacks four things: taking from the back, reversing a rotation, the sum of each contiguous window and cutting a list into equal-sized pieces. All four functions do not touch the input list and give a fresh output.

```ghoghnoos
import gh.queue

fn main():
    let q = [1, 2, 3, 4, 5]
    print(pop_back(q), unrotate(rotate(q, 2), 2))
    print(window_sums(q, 2), window_sums(q, 5), window_sums(q, 0))
    print(chunked(q, 2), chunked(q, 9), chunked(q, 0))
main()
```
```text
[1, 2, 3, 4] [1, 2, 3, 4, 5]
[3, 5, 7, 9] [15] []
[[1, 2], [3, 4], [5]] [[1, 2, 3, 4, 5]] []
```

- `pop_back` on an empty queue also gives empty, on the side of `dequeue`, so the consumer's loop sees no exception.
- `unrotate` is the same `rotate` with `n - s` and reverses the convention: `unrotate(rotate(q, 2), 2)` is the same q and a negative `k` fits the same account (`k % n` normal then to the right).
- `window_sums` moves with a running sum: after the first sum, each step drops one member and adds one, so the total cost does not come from a quadratic growth. An invalid size (zero, negative, larger than the length) and an empty list all give `[]`; for the windows themselves not their sum, it is `sliding_windows`.
- `chunked` accepts a short last piece — `[1,2,3,4,5]` with size 2 becomes `[[1,2],[3,4],[5]]` — and a zero or negative size gives an empty list, not an error.

## Reference 336 — A fresh name, leaves and the difference of two documents: `json_rename_key`, `json_leaves`, `json_count` and `json_diff`

Reading one document is not enough; sometimes a key must be renamed without its place changing, all leaf values taken with their path, counted, and two documents compared line by line. A leaf means any value that is not an object and not an array; the path is dotted and an array index is part of the path too.

```ghoghnoos
import gh.json

fn main():
    let doc = json_parse("{\"name\":\"old\",\"tags\":[\"a\",\"b\"],\"deep\":{\"x\":1}}").unwrap()
    print(json_write(json_rename_key(doc, "name", "title")))
    print(json_write(json_rename_key(doc, "nope", "z")))
    let lv = json_leaves(doc)
    print(lv.len(), lv[0].0, json_write(lv[1].1), lv[3].0)
    print(json_count(doc), json_count(json_parse("[]").unwrap()), json_count(json_parse("3").unwrap()))
    let other = json_parse("{\"title\":\"new\",\"tags\":[\"a\",\"c\"],\"extra\":true}").unwrap()
    print(json_diff(doc, other))
    print(json_diff(doc, doc))
main()
```
```text
{"title":"old","tags":["a","b"],"deep":{"x":1.0}}
{"name":"old","tags":["a","b"],"deep":{"x":1.0}}
4 name "a" deep.x
4 0 1
["removed:name", "changed:tags.1", "removed:deep.x", "added:title", "added:extra"]
[]
```

- `json_rename_key` keeps the key's place and changes only its name, so the document order does not break; a missing key returns the document untouched and a non-object value returns its own copy.
- `json_leaves` gives the leaves in document order as "path, value" pairs: `name`, `tags.0`, `tags.1` and `deep.x`. An empty object and an empty array have no leaf, so `json_count([])` is zero and `json_count(3)` is one.
- `json_diff` has three labels: `added`, `removed` and `changed`; the first document comes first and the second document after it. Equality is checked with `json_equal`, so key order is not a difference and two equal documents give an empty list. A key rename in this view is "removed + added", because the leaf path changed.

## Reference 337 — Middle, two ends, nearest and interval union: `iv_mid`, `iv_lo`, `iv_hi`, `iv_nearest`, `iv_union` and `iv_enclose`

Six more questions on intervals got a library answer: the middle point, the two separate ends, the interval of a list nearest to a number, merging overlapping intervals, and the smallest interval that encloses them all. `iv_mid` on an empty interval gives zero and for two even ends rounds down. `iv_nearest` measures distance from the nearest end and on equal distances returns the earlier interval in the list. `iv_union` makes overlapping or touching intervals one and gives them sorted.

```ghoghnoos
import gh.interval

fn main():
    print(iv_mid([2, 7]), iv_mid([1, 6]), iv_mid([]))
    print(iv_lo([3, 9]), iv_hi([3, 9]), iv_lo([]), iv_hi([]))
    print(iv_nearest([[0, 4], [10, 12]], 6))
    print(iv_nearest([[0, 4], [8, 10]], 5))
    print(iv_nearest([], 5))
    print(iv_nearest([[5, 2], [7, 9]], 1))
    print(iv_union([[1, 3], [4, 6], [9, 10]]))
    print(iv_union([[5, 5], [2, 2], [3, 4]]))
    print(iv_union([]))
    print(iv_union([[7, 2], [1, 3]]))
    print(iv_enclose([[1, 3], [5, 9]]))
    print(iv_enclose([]))
main()
```
```text
4 3 0
3 9 0 0
[0, 4]
[0, 4]
[]
[7, 9]
[[1, 6], [9, 10]]
[[2, 5]]
[]
[[1, 3]]
[1, 9]
[]
```

- `iv_nearest` does not take an empty interval or a reversed interval (start larger than end) as a candidate; if no candidate remains it gives an empty list. Distance is measured from the nearest end, so `5` between `[0, 4]` and `[8, 10]` reaches `[0, 4]` and on equal distances the first interval is chosen.
- `iv_union` drops reversed intervals and merges touching intervals too: `[1,3]` and `[4,6]` become one, because their boundary is shared. It accepts unsorted input too; the output is always sorted by smaller start.
- `iv_enclose`, instead of merging, takes only the minimum of starts and the maximum of ends; so unlike `iv_union` it covers the gap between intervals: `[[1,3],[5,9]]` becomes `[1, 9]`. An empty list gives the empty interval.
- `iv_lo` and `iv_hi` give zero for the end of an empty interval and `iv_mid` zero too; before them, check emptiness with `iv_empty` if zero means something else to you.

## Reference 338 — Reflowing, cutting from the middle and hanging indent: `reflow`, `truncate_middle` and `hang_indent`

Three more tools on text: `reflow` arranges paragraphs again, `truncate_middle` cuts a long string from the middle and `hang_indent` makes a break with a hanging indent.

```ghoghnoos
import gh.strings

fn show(s: Str):
    print("»" + s + "«")

fn main():
    show(reflow("الف  ب\nپ ت", 4))
    show(reflow("a  b c\n d\n\ne f", 3))
    show(reflow("a   b", 0))
    show(truncate_middle("report-2026-final.json", 14))
    show(truncate_middle("کوتاه", 5))
    show(truncate_middle("abcdef", 1))
    show(truncate_middle("abcdef", 3))
    show(hang_indent("الف ب پ ت", 4, 2))
    show(hang_indent("الف ب پ ت", 4, 0))
    show(hang_indent("الف ب پ ت", 0, 2))
main()
```
```text
»الف
ب پ
ت«
»a b
c d

e f«
»a b«
»report-…l.json«
»کوتاه«
»…«
»a…f«
»الف
  ب پ
  ت«
»الف
ب پ
ت«
»الف ب پ ت«
```

- `reflow` collapses runs of spaces and the line breaks inside one paragraph and breaks each paragraph to the given width; a paragraph boundary is an empty line and stays there. A zero or negative width only collapses the spaces and does not break.
- `truncate_middle` unlike `truncate` keeps both head and tail and puts "…" in the middle — for an address and a file name whose end is meaningful. The output length never passes the width; width 1 gives only "…" and width 2 keeps the head (`a…`).
- `hang_indent` breaks the text with the same `wrap_lines` and gives the first line without indent and the rest with `indent` spaces of indent; the width is measured before adding the indent, so if you want a hard cap give `width` smaller by `indent`. A zero or negative width returns the text untouched.

## Reference 339 — Diagonal, symmetry and row and column sums: `mat_diag`, `mat_is_symmetric`, `mat_row_sums` and `mat_col_sums`

Four common questions on an integer matrix: the main diagonal elements, being symmetric, the sum of each row and the sum of each column. `mat_diag` goes up to the smaller dimension, so it works without error on a non-square matrix too. `mat_is_symmetric` says true only when the matrix is square and every element equals its mirror.

```ghoghnoos
import gh.matrix

fn main():
    let a: [[Int]] = [[1, 2], [3, 4]]
    let s: [[Int]] = [[1, 2], [2, 3]]
    print(mat_diag(a), mat_diag([[1, 2, 3], [4, 5, 6]]), mat_diag([]))
    print(mat_is_symmetric(s), mat_is_symmetric(a), mat_is_symmetric([[1, 2, 3], [4, 5, 6]]))
    print(mat_row_sums(a), mat_row_sums([[1, 2, 3], [4, 5, 6]]), mat_row_sums([]))
    print(mat_col_sums(a), mat_col_sums([[1, 2, 3], [4, 5, 6]]))
    print(mat_col_sums([[1, 2, 3], [4]]))
main()
```
```text
[1, 4] [1, 5] []
true false false
[3, 7] [6, 15] []
[4, 6] [5, 7, 9]
[5, 2, 3]
```

- `mat_diag` on a 2×3 matrix gives only two elements (`[1, 5]`) and on an empty matrix an empty list; it measures the dimensions itself with `mat_rows` and `mat_cols`.
- `mat_is_symmetric` gives `false` for a non-square and empty matrix, not an error.
- `mat_row_sums` and `mat_col_sums` tolerate rows of unequal length: in `[[1,2,3],[4]]` the column sums become `[5, 2, 3]` and columns without a member get zero.

## Reference 340 — Subtraction, being diagonal and being identity: `mat_sub`, `mat_is_diagonal` and `mat_is_identity`

`mat_sub` like `mat_add` gives an empty list for unequal dimensions, not an error. `mat_is_diagonal` asks whether all elements outside the main diagonal are zero and `mat_is_identity` makes the same question stricter: the main diagonal must be one too. Both give `false` for a non-square and empty matrix.

```ghoghnoos
import gh.matrix

fn main():
    let a: [[Int]] = [[5, 6], [7, 8]]
    let b: [[Int]] = [[1, 2], [3, 4]]
    print(mat_sub(a, b), mat_sub(a, [[1, 1]]), mat_sub([], []))
    print(mat_is_diagonal([[1, 0], [0, 2]]), mat_is_diagonal([[1, 2], [0, 3]]))
    print(mat_is_diagonal([[1, 0, 0], [0, 2, 0], [0, 0, 3]]), mat_is_diagonal([[1, 0, 0], [0, 2, 0]]))
    print(mat_is_identity(mat_identity(3)), mat_is_identity([[1, 0], [0, 2]]), mat_is_identity([[0, 0], [0, 0]]))
    print(mat_is_diagonal([]), mat_is_identity([]))
main()
```
```text
[[4, 4], [4, 4]] [] []
true false
true false
true false false
false false
```

- `mat_sub(a, [[1, 1]])` gives an empty list because the dimensions are not the same; subtraction never gives an error.
- `mat_is_diagonal` requires being square, so a 2×3 matrix with a zero third column is `false` too.
- `mat_is_identity` is true on `mat_identity(3)` and false on a matrix with one diagonal element 2.

## Reference 341 — Being triangular and being zero: `mat_is_upper`, `mat_is_lower` and `mat_is_zero`

`mat_is_upper` and `mat_is_lower` ask about being triangular: the matrix must be square and all entries on one side of the main diagonal zero. A diagonal matrix is both upper and lower triangular. `mat_is_zero` only asks whether no entry is nonzero — for an empty matrix that has no entry it gives `true`, unlike the two triangular functions, which take an empty matrix as `false`.

```ghoghnoos
import gh.matrix

fn main():
    let u: [[Int]] = [[1, 2, 3], [0, 4, 5], [0, 0, 6]]
    let l: [[Int]] = [[1, 0, 0], [7, 2, 0], [8, 9, 3]]
    let d: [[Int]] = [[1, 0], [0, 2]]
    print(mat_is_upper(u), mat_is_upper(l), mat_is_upper(d))
    print(mat_is_lower(l), mat_is_lower(u), mat_is_lower(d))
    print(mat_is_upper([[1, 2]]), mat_is_lower([]), mat_is_upper([]))
    print(mat_is_zero([[0, 0], [0, 0]]), mat_is_zero([[0, 1]]))
    print(mat_is_zero([]), mat_is_zero([[0], []]))
main()
```
```text
true false true
true false true
false false false
true false
true true
```

- `mat_is_upper(d)` and `mat_is_lower(d)` are both true: a diagonal matrix is both upper and lower triangular.
- The single row `[[1, 2]]` is not square, so both triangular questions give `false`.
- `mat_is_zero`, unlike the triangular functions, takes an empty matrix and a matrix with an empty row as `true`, because there is no entry to contradict it.

## Reference 342 — Indenting and removing a shared indent: `indent_text` and `dedent_text`

`indent_text(text, prefix)` puts the prefix at the head of every line; an empty prefix puts two spaces instead of an error. `dedent_text(text)` removes the largest common space prefix among lines that have characters — an empty line counts no indent and stays untouched. The two are inverse: `dedent_text(indent_text(src, "  "))` gives the same `src`. Its relative is `dedent` (Reference 180), which also knows Unicode spaces and drops empty lines at both ends; for ordinary multi-line text prefer `dedent`.

```ghoghnoos
import gh.strings

fn main():
    let src = "سطر یک\nسطر دو\nسطر سه"
    print(indent_text(src, "» "))
    print(indent_text("a\nb", ""))
    print(dedent_text("    الف\n      ب\n    ج"))
    print(dedent_text("الف\n  ب"))
    print(dedent_text("x\n\n  y"))
    print(dedent_text(indent_text(src, "  ")))
main()
```
```text
» سطر یک
» سطر دو
» سطر سه
  a
  b
الف
  ب
ج
الف
  ب
x

  y
سطر یک
سطر دو
سطر سه
```

- The common maximum in the third sample is four spaces; so "  ب" does not reach "ب" and stays "  ب".
- In "x\n\n  y" the minimum indent of lines with characters is zero, so nothing is cut and the empty line stays in its place.

## Reference 343 — Being two-part: `two_color` and `is_bipartite`

`two_color(adj)` gives each node a colour from {0, 1} so that every edge has two ends of different colours; if that is not possible it gives `None`. The check is undirected: the edge u→v is seen from both sides, like `components_of`. `is_bipartite(adj)` is the same question with a true/false answer.

```ghoghnoos
import gh.graph

fn main():
    let g = [[1, 2], [0], [0], [4], [3]]
    match two_color(g):
        Some(c):
            print(c)
        None:
            print("None")
    let odd = [[1], [2], [0]]
    print(two_color(odd))
    print(two_color([[0]]))
    print(is_bipartite(g))
    print(is_bipartite(odd))
main()
```
```text
[0, 1, 1, 0, 1]
None
None
true
false
```

- An odd cycle means a cycle with an odd number of edges; the second sample is a triangle and is not bipartite.
- The self loop `[[0]]` is a one-edge odd cycle, so it gives `None`.
- A duplicate edge wants two different colours and is always satisfied; the colouring starts each component from the smallest node and the starting node always gets colour 0.

## Reference 344 — Checked division arithmetic: `checked_div`, `checked_rem`, `saturating_neg` and `abs_diff`

Four fresh functions of `gh.int` make the boundaries of division safe. Native division by zero and negating the minimum both give a run-time error; here those same two cases are rejected before the operation and `None` comes back. `saturating_neg` sticks the negation of the minimum to the upper boundary and `abs_diff` gives the absolute difference without overflow.

```ghoghnoos
import gh.int

fn main():
    print(checked_div(7, 2))
    print(checked_div(7, 0))
    let mn = -9223372036854775807 - 1
    print(checked_div(mn, -1))
    print(checked_rem(7, 2))
    print(checked_rem(mn, -1))
    print(checked_rem(7, 0))
    print(saturating_neg(5))
    print(saturating_neg(mn))
    print(abs_diff(7, 2))
    print(abs_diff(2, 7))
    print(abs_diff(mn, 0))
main()
```
```text
Some(3)
None
None
Some(1)
Some(0)
None
-5
9223372036854775807
5
5
9223372036854775807
```

- `checked_rem(mn, -1)`, unlike division, is not an error: the mathematical remainder is zero and the engine gives the same.
- `abs_diff` is always non-negative and the argument order does not change it; the farthest possible distance is `INT_MAX_64`.

## Reference 345 — Fourier transform: `dft` and `fft`

`dft(re, im)` gives the discrete Fourier transform at any length with cost O(n²); `fft(re, im)` gets the same result with bit-reversal and radix-2 butterflies in O(n log n) and accepts only power-of-two lengths. The convention is negative power: e^{-2πi jk/n}. Input and output are both a pair of lists of real and imaginary parts.

```ghoghnoos
import gh.math

fn show(p: ([Float], [Float])):
    let (r, i) = p
    print(r)
    print(i)

fn main():
    show(dft([1.0, 2.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0]))
    let f = fft([1.0, 2.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0])
    match f:
        Some(p):
            show(p)
        None:
            print("None")
    print(fft([1.0, 2.0, 3.0], [0.0, 0.0, 0.0]))
main()
```
```text
[3.0, 1.0000000000000002, -1.0, 0.9999999999999997]
[0.0, -2.0, -2.4492935982947064e-16, 2.0]
[3.0, 1.0000000000000002, -1.0, 0.9999999999999999]
[0.0, -2.0, 0.0, 2.0]
None
```

- The transform of `[1, 2, 0, 0]` is analytically `[3, 1−2i, −1, 1+2i]`; the imaginary part −2 shows in the output and the zero part stays as a rounded `e-16`.
- `fft` and `dft` are the same up to rounding error; `fft` gives `None` for non-power-of-two lengths and for all lengths `dft` can be used.

## Reference 346 — Segment crossing and winding number: `geo_segments_cross` and `geo_winding`

`geo_segments_cross` checks the crossing of two closed segments with four orientations: a proper crossing, touching at one end and a collinear overlap are all "yes". `geo_winding` gives the number of turns of a point around a polygon: 1 for counter-clockwise, −1 for clockwise and 0 for outside; unlike `geo_inside`, the nonzero/zero answer makes sense for self-crossing paths too.

```ghoghnoos
import gh.geo

fn main():
    print(geo_segments_cross(0, 0, 4, 4, 1, 0, 1, 5))
    print(geo_segments_cross(0, 0, 1, 1, 2, 2, 3, 3))
    print(geo_segments_cross(0, 0, 2, 0, 3, 0, 5, 0))
    print(geo_segments_cross(0, 0, 1, 1, 1, 1, 2, 2))
    let sq = [[0, 0], [4, 0], [4, 4], [0, 4]]
    print(geo_winding(sq, 2, 2))
    print(geo_winding(sq, 5, 2))
    let cw = [[0, 0], [0, 4], [4, 4], [4, 0]]
    print(geo_winding(cw, 2, 2))
main()
```
```text
true
false
false
true
1
0
-1
```

- Two separate collinear segments do not cross; touching at one end is enough to say "yes".
- The winding for a counter-clockwise square is 1 and for the same square in reverse order −1; the sign shows the direction of the turn.

## Reference 347 — Tree and forest: `is_tree`, `is_forest`, `tree_parents` and `tree_height`

We see the directed graph as undirected: a forest means no self loop and no cycle, and a tree means a one-component forest; an empty graph is a forest but not a tree. `tree_parents` goes level by level from the root and gives each node's parent (root and unreachable −1), and `tree_height` builds the height of the rooted tree from the distances.

```ghoghnoos
import gh.graph

fn main():
    let tr = [[1, 2], [3], [], []]
    print(is_tree(tr))
    print(is_forest(tr))
    let cyc = [[1], [2], [0]]
    print(is_forest(cyc))
    print(is_tree(cyc))
    print(is_tree([]))
    print(is_forest([[0]]))
    let fr = [[1], [], [3], []]
    print(is_forest(fr))
    print(is_tree(fr))
    print(tree_parents(tr, 0))
    print(tree_parents(tr, 9))
    print(tree_height(tr, 0))
    print(tree_height(tr, 3))
main()
```
```text
true
true
false
false
false
false
true
false
[-1, 0, 0, 1]
[-1, -1, -1, -1]
2
0
```

- A self loop and a cycle break being a forest; the separate pair [[1], [], [3], []] is a forest but not a tree.
- Parents and height go on forward edges; a node outside the graph as root gives all −1 and height −1.

## Reference 348 — Leaves and diameter of a tree: `tree_leaves` and `tree_diameter`

A leaf is a node with no forward edge out of it and the output of `tree_leaves` is in node number order; a one-node root is a leaf itself. The tree diameter comes in two level-by-level searches: the farthest node from the root, then the farthest node from that one — the second distance is the longest path in the tree and its number of edges is reported.

```ghoghnoos
import gh.graph

fn main():
    let tr = [[1, 2], [3], [], [4], []]
    print(tree_leaves(tr, 0))
    print(tree_leaves([[1], []], 0))
    print(tree_leaves(tr, 9))
    print(tree_diameter(tr, 0))
    print(tree_diameter(tr, 3))
    print(tree_diameter([[1], [2], [3], []], 0))
    print(tree_diameter(tr, 9))
main()
```
```text
[2, 4]
[1]
[]
4
4
3
-1
```

- The tree 0→1→3→4 and 0→2 has two leaves (2 and 4; node 1 is not a leaf because it has child 3) and its diameter is 4: the path 2–0–1–3–4.
- The diameter from the root and from any other node is the same; the second search goes from the farthest node and the result stays the same. The chain of four edges 0→1→2→3 has diameter 3 too.

## Reference 349 — Distance matrix: `dist_matrix`

Row i and column j of the matrix is the shortest path distance from i to j on forward edges: each node gets 0 from itself and an unreachable pair gets −1. The matrix is built from one level-by-level search for each node, so it is unweighted, and an empty graph gives an empty matrix.

```ghoghnoos
import gh.graph

fn main():
    let tr = [[1, 2], [3], [], [4], []]
    print(dist_matrix(tr))
    print(dist_matrix([]))
    print(dist_matrix([[1], [0]]))
    print(dist_matrix([[1], [0]])[0][1])
main()
```
```text
[[0, 1, 1, 2, 3], [-1, 0, -1, 1, 2], [-1, -1, 0, -1, -1], [-1, -1, -1, 0, 1], [-1, -1, -1, -1, 0]]
[]
[[0, 1], [1, 0]]
1
```

- The first row of a tree has a number everywhere because nothing is unreachable from the root; the rows of leaves are full of −1 and only their own diagonal became 0.
- Two nodes going both ways give distance 1 to each other: the matrix [[0, 1], [1, 0]] — that symmetric shape does not come from a one-way directed graph.

## Reference 350 — Centre and radius of a graph: `eccentricity_of`, `graph_radius` and `graph_center`

The eccentricity of each node is the distance to the farthest node from it; the radius is the least eccentricity and the centre are the nodes whose eccentricity equals the radius. Outputs are in node number order, an empty graph gives radius −1 and an empty centre, and separate nodes get eccentricity 0.

```ghoghnoos
import gh.graph

fn main():
    let path = [[1], [0, 2], [1, 3], [2]]
    print(eccentricity_of(path))
    print(graph_radius(path))
    print(graph_center(path))
    print(graph_radius([]))
    print(graph_center([]))
    print(eccentricity_of([[1], []]))
main()
```
```text
[3, 2, 2, 3]
2
[1, 2]
-1
[]
[1, 0]
```

- The four-node chain has eccentricities 3/2/2/3: the two ends are far and the middle is nearest; the radius is 2 and the centre is those two middle nodes.
- In the disconnected pair, neither node has a farthest unreachable node and both have eccentricity 0; so the radius is 0 and the centre is both nodes.

## Reference 351 — Diameter of a graph: `graph_diameter`

The diameter of a graph is the greatest eccentricity — the longest shortest distance among all reachable pairs; an empty graph gives −1. Compare with Reference 348: there the diameter of a rooted tree came from two searches, and here the diameter of any graph comes from the eccentricities.

```ghoghnoos
import gh.graph

fn main():
    let path = [[1], [0, 2], [1, 3], [2]]
    print(graph_diameter(path))
    print(graph_diameter([[1], [0]]))
    print(graph_diameter([[1], []]))
    print(graph_diameter([]))
    print(tree_diameter(path, 0))
main()
```
```text
3
1
1
-1
3
```

- In a reachable chain the graph diameter and the rooted tree diameter come out the same from either end (3); the diameter is defined from eccentricities and has nothing to do with the root.
- The disconnected pair gives diameter 1, not 0: node 0 reaches node 1 and that is its farthest reach; in the two-way sample of Reference 350 where all distances were 1 the diameter stays 1 too. An empty graph is still −1 so it is different from a "graph without nodes".

## Reference 352 — Nearest member of a set: `nearest_of`

The distance of each node to the nearest member of a set of roots: all members sit in the level-by-level search queue at once and the wave goes from all together. The output for each node is either the distance to the nearest member or −1 if there is no way; a member outside the graph is ignored and an empty set makes everything −1.

```ghoghnoos
import gh.graph

fn main():
    let path = [[1], [0, 2], [1, 3], [2]]
    print(nearest_of(path, [0]))
    print(nearest_of(path, [0, 3]))
    print(nearest_of(path, []))
    print(nearest_of(path, [9]))
    print(nearest_of([[1], []], [1]))
main()
```
```text
[0, 1, 2, 3]
[0, 1, 1, 0]
[-1, -1, -1, -1]
[-1, -1, -1, -1]
[-1, 0]
```

- With two members at the two ends of a chain, the wave comes from both sides and the middle (1 and 2) gets distance 1; with one member it is the usual search distances.
- Member 9 outside the graph has no effect and the output like an empty set is all −1; in a one-way pair, node 0 does not reach the member and stays −1.

## Reference 353 — Topological sort: `topo_sort`

An order of nodes where every edge goes from earlier to later: each time the smallest node with no remaining prerequisite is taken so the output is unique. An edge to a node outside the graph is ignored; if there is a cycle (even a self edge) it gives an empty list and an empty graph is an empty list too.

```ghoghnoos
import gh.graph

fn main():
    let dag = [[1, 2], [3], [3], []]
    print(topo_sort(dag))
    print(topo_sort([[1], [2], []]))
    print(topo_sort([[0]]))
    print(topo_sort([[1], [2], [0]]))
    print(topo_sort([[5]]))
    print(topo_sort([]))
main()
```
```text
[0, 1, 2, 3]
[0, 1, 2]
[]
[]
[0]
[]
```

- In the diamond sample, node 0 comes before its two same-level nodes because "the smallest without a prerequisite" is picked; node 3 becomes free when both its edges arrive and comes last.
- A three-node cycle and a self edge both give an empty list; the edge 5 outside the graph has no effect, so node 0 gets an order alone.

## Reference 354 — Critical path: `critical_path`

The longest path in an acyclic graph, in edges: on the topological order from last to first, for each node we keep the best "next step" and go from the farthest end node to the start. The end node is the smallest index of the maximum so the output stays unique. An empty graph or one with a cycle gives an empty list; a single node gives itself.

```ghoghnoos
import gh.graph

fn main():
    print(critical_path([[1, 2], [3], [3], []]))
    print(critical_path([[1], [2], []]))
    print(critical_path([[0]]))
    print(critical_path([[1], [2], [0]]))
    print(critical_path([[1], []]))
main()
```
```text
[0, 1, 3]
[0, 1, 2]
[]
[]
[0, 1]
```

- In the diamond sample there are two two-edge paths (0→1→3 and 0→2→3); because the end node is "the smallest index of the maximum", node 1 is picked instead of 2 and the path 0→1→3 is printed.
- A one-way pair gives a two-node path and a single node without edges its own one-member list; a three-node cycle is still an empty list.

## Reference 355 — Two-partition: `bipartition`

It splits the undirected graph into two groups so every edge is between the two groups: a search colouring from every colourless start, neighbours the opposite colour. The output is "two groups"; an odd cycle (including a self edge) gives two empty lists. For only a yes/no question, `is_bipartite` of Reference 343 is there.

```ghoghnoos
import gh.graph

fn main():
    print(bipartition([[1], [0, 2], [1]]))
    print(bipartition([[1], [0]]))
    print(bipartition([[0], []]))
    print(bipartition([[1, 2], [0, 2], [0, 1]]))
    print(bipartition([[1], [0, 2], [1, 0]]))
main()
```
```text
[[0, 2], [1]]
[[0], [1]]
[[], []]
[[], []]
[[], []]
```

- A three-node path is two-grouped and its head and tail make no difference; the single edge makes an empty group allowed and a single node gets both an empty group and itself (in the second group).
- A triangle is an odd cycle and gives two empty lists; an even cycle like 0→1→2→0 stays two-grouped and comes out by colouring.

## Reference 356 — Farthest distance in an acyclic graph: `dag_longest_dist`

On an acyclic graph it gives the longest distance (most edges) of each node from the source: nodes go in topological order and the distance of each head spreads to the tail of the edge. The source is 0 and unreachable nodes get `-۱`; a graph with a cycle, an empty graph or a source outside gives an empty list.

```ghoghnoos
import gh.graph

fn main():
    print(dag_longest_dist([[1], [2], []], 0))
    print(dag_longest_dist([[1, 2], [2], []], 0))
    print(dag_longest_dist([[1], [], [1], []], 0))
    print(dag_longest_dist([[1], [0], []], 0))
    print(dag_longest_dist([[1, 2], [3], [3], []], 1))
main()
```
```text
[0, 1, 2]
[0, 1, 2]
[0, 1, -1, -1]
[]
[-1, 0, -1, 1]
```

- The direct edge 0→2 does not shorten the distance: it is "farthest" and the path 0→1→2 wins with two edges.
- Nodes 2 and 3 in the third sample have no path from the source and stay `-۱`; the topological order guarantees each node got its final distance before spreading.

## Reference 357 — Bridge and articulation point: `bridges` and `articulation_points`

An edge whose removal breaks the graph in two is a "bridge" and a node whose removal does the same is an "articulation point". Both are checked directly: the edge (or node) is removed and the count of connected components is compared with the full graph; if it grew, it is a bridge or articulation point. The graph is taken undirected, a loop and a parallel edge are never a bridge and a lone node is not an articulation point.

```ghoghnoos
import gh.graph

fn main():
    print(bridges([[1, 2], [0, 2], [0, 1, 3], [2]]))
    print(articulation_points([[1, 2], [0, 2], [0, 1, 3], [2]]))
    print(bridges([[1, 2], [0, 2], [0, 1]]))
    print(articulation_points([[1, 2], [0, 2], [0, 1]]))
    print(bridges([[1], [0, 2], [1, 3], [2]]))
    print(articulation_points([[1], [0, 2], [1, 3], [2]]))
    print(bridges([[1, 1], [0, 0]]))
    print(articulation_points([]))
main()
```
```text
[[2, 3]]
[2]
[]
[]
[[0, 1], [1, 2], [2, 3]]
[1, 2]
[]
[]
```

- A triangle with a tail: only edge 2—3 is a bridge and only node 2 is an articulation point; the three edges of the triangle hold each other, so none is a bridge and the triangle has no articulation point.
- Every edge of a four-node chain is a bridge and its two middle nodes are articulation points; the head and tail break nothing when removed.
- Two parallel edges between 0 and 1 are not bridges: removing one, the other keeps the way open; an empty graph gives empty for both outputs too.

## Reference 358 — Transitive closure: `reaches` and `transitive_closure`

"Where can we reach from this node?" `reaches(adj, src)` is the list of nodes that have a path (one or more edges) from `src` — `src` itself is always there even if it has no edge to itself. `transitive_closure(adj)` answers the same question for all nodes at once: row `u` is the list of nodes reached from `u`. The directed graph is taken as it is; in a cycle, each node reaches all members of its cycle (and itself).

```ghoghnoos
import gh.graph

fn main():
    print(reaches([[1, 2], [3], [3], []], 0))
    print(reaches([[1, 2], [3], [3], []], 3))
    print(reaches([[1, 2], [3], [3], []], 9))
    print(reaches([[1], [2], [0]], 0))
    print(reaches([[], []], 1))
    print(transitive_closure([[1, 2], [3], [3], []]))
    print(transitive_closure([[1], [2], [0]]))
    print(transitive_closure([[]]))
main()
```
```text
[0, 1, 2, 3]
[3]
[]
[0, 1, 2]
[1]
[[0, 1, 2, 3], [1, 3], [2, 3], [3]]
[[0, 1, 2], [0, 1, 2], [0, 1, 2]]
[[0]]
```

- Diamond 0→1, 0→2, 1→3, 2→3: node 0 reaches all, node 3 only itself; each row of the closure gathers the rooted paths.
- A number outside the range gives an empty list and no error; in a three-node cycle all three rows become the same because each node reaches the whole cycle.
- The single node itself of a one-node graph without edges is in the closure too: the empty path is a path too.

## Reference 359 — Transitive reduction and path count: `transitive_reduction` and `path_counts`

Every acyclic directed graph has edges that other paths make redundant: if we reach `v` from `u` both by one edge and by two edges, the direct edge is extra. `transitive_reduction(adj)` returns the same graph with the fewest edges that still keeps all paths — the edge `u→v` stays only when there is no two-edge or longer path from `u` to `v`. `path_counts(adj, src)` answers another question: how many unique paths reach each node from `src`? `src` itself has one way (the empty path) and an unreachable node zero.

```ghoghnoos
import gh.graph

fn main():
    print(transitive_reduction([[1, 2], [3], [3], []]))
    print(path_counts([[1, 2], [3], [3], []], 0))
    print(transitive_reduction([[1, 2, 3], [3], [3], []]))
    print(path_counts([[1, 2, 3], [3], [3], []], 0))
    print(transitive_reduction([[1], [2], [0]]))
    print(path_counts([[1], [2], [0]], 0))
    print(transitive_reduction([]))
    print(path_counts([[]], 0))
    print(transitive_reduction([[1, 9], []]))
    print(path_counts([[0, 1], []], 9))
main()
```
```text
[[1, 2], [3], [3], []]
[1, 1, 1, 2]
[[1, 2], [3], [3], []]
[1, 1, 1, 3]
[]
[]
[]
[1]
[[1], []]
[]
```

- Diamond 0→1, 0→2, 1→3, 2→3 has no extra edge, so the reduction is the same graph; but the path count from 0 to 3 is two: by way of 1 and by way of 2.
- Adding the direct edge 0→3, the reduction removes that edge (0→1→3 takes its place) and the path count becomes three.
- Both functions make sense only for an acyclic graph and give an empty list on a cycle; an empty graph is empty too and the path count of a single node from itself becomes `[1]`.
- An edge to a node outside the range is ignored and a source outside gives an empty list.

## Reference 360 — Euler path and circuit: `has_euler_path`, `euler_path` and `euler_circuit`

A traversal that goes each edge exactly once is an "Euler path" and its existence condition is read from the degrees: the nodes with edges must be one piece and except one start node (`out−in=1`) and one end node (`in−out=1`), the in-degree and out-degree of the rest must be equal. `has_euler_path(adj)` checks this condition, `euler_path(adj)` gives the sequence of traversal nodes (its length is one more than the count of valid edges) and `euler_circuit(adj)` gives that same sequence only when it returns to the start node.

```ghoghnoos
import gh.graph

fn main():
    print(has_euler_path([[1], [0]]))
    print(euler_path([[1], [0]]))
    print(euler_path([[1, 2], [0], [0]]))
    print(has_euler_path([[1], [2], []]))
    print(euler_path([[1], [2], []]))
    print(euler_circuit([[1], [2], []]))
    print(has_euler_path([[1, 2], [], []]))
    print(has_euler_path([[1], [0], [3], [2]]))
    print(euler_path([[1], [0], []]))
    print(euler_path([[1, 9], []]))
    print(has_euler_path([]))
    print(euler_path([[]]))
    print(euler_circuit([[]]))
main()
```
```text
true
[0, 1, 0]
[0, 1, 0, 2, 0]
true
[0, 1, 2]
[]
false
false
[0, 1, 0]
[0, 1]
false
[0]
[0]
```

- Two nodes with a go-and-back edge are a circuit, so they have both a path and a circuit: `[0, 1, 0]`.
- In the graph 0→1, 0→2, 1→0, 2→0 the fourth edge takes the traversal from 0 to 1 and 2 and brings it back to 0; with one edge less (0→1→2) it is only a path and not a circuit, so `euler_circuit` gives an empty list.
- A lone node has no edge and does not break the one-piece condition of nodes with edges, but two separate components with edges make the answer wrong.
- An empty graph has no edge and `has_euler_path` gives false; a one-node graph without edges has an empty path and circuit and gets `[0]`.
- An edge to a node outside the range is ignored, so 0→9 adds nothing to the traversal.

## Reference 361 — Finding a cycle: `cycle_of`, `cycle_vertices` and `is_dag`

`cycle_of(adj)` gives a real cycle as a sequence of nodes whose first and last node is the same, and if the graph is acyclic it gives an empty list. `cycle_vertices(adj)` gives all nodes that are on at least one cycle: a node is on a cycle if its strongly connected component has more than one node or it has a self loop. `is_dag(adj)` asks about being acyclic too.

```ghoghnoos
import gh.graph

fn main():
    print(cycle_of([[1, 2], [2], []]))
    print(cycle_vertices([[1, 2], [2], []]))
    print(is_dag([[1, 2], [2], []]))
    print(cycle_of([[1], [2], [0]]))
    print(cycle_vertices([[1], [2], [0]]))
    print(cycle_of([[1], [0], [3], [2]]))
    print(cycle_vertices([[1], [0], [3], [2]]))
    print(cycle_of([[0, 1], [2], [1]]))
    print(cycle_vertices([[0, 1], [2], [1]]))
    print(cycle_of([[1], [2], [1]]))
    print(cycle_vertices([[1], [2], [1]]))
    print(cycle_of([[1, 9], [0]]))
    print(cycle_of([]))
    print(is_dag([]))
main()
```
```text
[]
[]
true
[0, 1, 2, 0]
[0, 1, 2]
[0, 1, 0]
[0, 1, 2, 3]
[0, 0]
[0, 1, 2]
[1, 2, 1]
[1, 2]
[0, 1, 0]
[]
true
```

- In the full cycle 0→1→2→0 the sequence closes with node 0 itself; in the two separate components {0,1} and {2,3} the first cycle is taken from the smallest node and all four nodes are on a cycle.
- A node that only reaches a cycle (0→1→2→1) is not on the cycle and `cycle_vertices` gives only 1 and 2.
- A self loop gives the cycle `[0, 0]` and `cycle_vertices` brings that node too.
- An edge to a node outside the range is ignored and does not prevent the answer.

## Reference 362 — Built-in `Ord` and `Eq` constraints

Generic functions can constrain a type parameter with `Ord` or `Eq`, with no prelude: these two interfaces are built in. On a parameter with the `Ord` constraint the operators `<`, `<=`, `>` and `>=` are allowed and on a parameter with `Eq` equality `==` and `!=` make sense. The type that replaces the parameter at call time must have that same interface: numbers and text and characters are ordered and equal by the language itself, and for your own structure you implement the interface with `impl Ord for` (a `cmp` function that gives negative/zero/positive) or `impl Eq for`.

```ghoghnoos
import gh.lists

fn biggest[T: Ord](xs: [T]) -> Option[T]:
    if len(xs) == 0:
        return None
    var best = xs[0]
    var i = 1
    while i < len(xs):
        if best < xs[i]:
            best = xs[i]
        i = i + 1
    return Some(best)

fn same[T: Eq](a: T, b: T) -> Bool:
    return a == b

struct Pt:
    x: Int

impl Ord for Pt:
    fn cmp(self, other: Pt) -> Int:
        return self.x - other.x

fn main():
    print(biggest([3, 9, 4]))
    print(biggest(["pear", "apple"]))
    print(biggest([1.5, 2.5]))
    print(sort_ord([3, 1, 2]))
    print(sort_desc_ord(["a", "c", "b"]))
    print(min_of([3, 1, 2]))
    print(is_sorted([1, 2, 2]))
    print(same(Pt(1), Pt(1)))
    print(same([1, 2], [1, 2]))
    print(Pt(1).cmp(Pt(2)))
    print(Pt(5).cmp(Pt(2)))
main()
```
```text
Some(9)
Some("pear")
Some(2.5)
[1, 2, 3]
["c", "b", "a"]
Some(1)
true
true
true
-1
3
```

- `sort_ord`, `sort_desc_ord`, `min_of`, `max_of` and `is_sorted` in `gh.lists` work on any ordered type and take the place of the old `sort_int`/`sort_str`/`_i` family.
- The body of a generic function without a constraint has no comparison: calling `<` on an unconstrained parameter is rejected with "عملگر مقایسه روی نوع T تعریف نشده است".
- A structure that has not implemented `Ord` is rejected at call time: "نوع Pt رابط «Ord» را پیاده نکرده است".
- Comparing structures themselves with `<` is not there yet; structures are compared with `.cmp()` and their equality with a generic function on `Eq` or the structural equality.

## Reference 363 — Inference from the expected type and the empty list

A generic call whose type parameter is not solved from the arguments is taken from the expected type of the result: if the result falls into a variable with a clear type or is returned, that type replaces the parameter. The empty list also does not stay untyped this way.

```ghoghnoos
fn empty[T]() -> [T]:
    return []

fn sum(xs: [Int]) -> Int:
    var t = 0
    for x in xs:
        t = t + x
    return t

fn pick(flag: Bool) -> [Str]:
    if flag:
        return ["a"]
    return []

struct Bag:
    items: [Int]

fn main():
    print(sum([]))
    let e: [Int] = empty()
    print(e)
    print(pick(true))
    let b = Bag([])
    print(b.items)
    let nested: [[Int]] = empty()
    print(nested)
    let ys = [[1], []]
    print(ys)
main()
```
```text
0
[]
["a"]
[]
[]
[[1], []]
```

- `sum([])` gives zero because the element type `[Int]` is known; inference from the expected type binds the parameter right here.
- `let e: [Int] = empty()` and `return []` in a function with a clear return type and a struct field all have a type anchor; `[[1], []]` also takes the inner type of the empty list from the list beside it.
- An unanchored call like `let xs = []` or `sort_ord([])` is still ambiguous and rejected with "نوع پارامتر «T» از آرگومان‌ها معلوم نمی‌شود"; give it a type.

## Reference 364 — `join_any`: joining any list type

`join_with` takes only a text list; for other types `join_any[T](xs, sep, show)` in `gh.strings` first takes each member to text with the `show` function and puts the separator between them. An empty list gives the empty string.

```ghoghnoos
import gh.strings

fn main():
    print(join_any([1, 2, 3], "، ", (n) => "\{n:d}"))
    print(join_any([true, false], "|", (b) => "\{b}"))
    print(join_any([[1, 2], [3]], "; ", (row) => join_any(row, "-", (n) => "\{n:d}")))
    print(join_any(empty_int(), ",", (n) => "\{n}"))

fn empty_int() -> [Int]:
    return []
main()
```
```text
1، 2، 3
true|false
1-2; 3
```

## Reference 365 — Default parameter

The final parameters of a top-level function can take a default value: `fn f(a: Int, b: Int = 10)`. A call can leave out the final parameters or give the argument by name (`f(5, c: 7)`).

```ghoghnoos
fn greet(name: Str, mark: Str = "!") -> Str:
    return "سلام " + name + mark

fn add(a: Int, b: Int = 10, c: Int = 1) -> Int:
    return a + b + c

fn main():
    print(greet("علی"))
    print(greet("سارا", "؟"))
    print(greet(name: "رضا"))
    print(add(5))
    print(add(5, 2))
    print(add(5, c: 7))
main()
```
```text
سلام علی!
سلام سارا؟
سلام رضا!
16
8
22
```

- **Top-level function only:** a method and an interface function are rejected with "پارامتر پیش‌فرض فقط در تابع آفاقی مجاز است"; `sink`/`inout` have no default either ("پارامتر sink/inout مقدار پیش‌فرض ندارد").
- **Order:** after the first default parameter a non-default parameter does not come ("پارامتر بی‌پیش‌فرض بعد از پارامتر پیش‌فرض نمی‌آید").
- **Evaluation:** the default value is evaluated at the call place and against the bindings of that place, not in the body of the defining function.
- **Named:** a named argument can fill middle parameters too: `add(5, c: 7)` means `b` keeps its default.
- **Type check:** the default value and the sent argument are both checked against the parameter type; an incompatible type errors right there.
- It works in a generic function too and the type constraint is inferred from the arguments as usual.

## Reference 366 — HTTP/1.1 server: `gh.http_server`

`gh.http_server` is a small HTTP/1.1 server on the language's own sockets; it has no external dependency and answers one request per connection.

- `http_read(conn, timeout_ms) -> Option[HttpReq]` reads the header and the body up to `Content-Length` and turns them into an `HttpReq` with fields `method`, `target`, `path`, `query`, `headers` and `body`; an incomplete or broken request is `None`. A body over 8 megabytes and an unfinished header over 64 kilobytes are rejected.
- `http_respond(conn, status, content_type, body) -> Bool` sends a full response with a byte `Content-Length` and `Connection: close` and closes the connection.
- `http_status_text(code)` gives the status text of a common code; `http_header(req, name)` returns the header value without regard to case; `http_query_param(req, key)` gives the raw value of a query parameter.
- A full server sample with the paths `/health`, `/`, `/hello` and `/echo` is in `examples/http_server.gh`.

```ghoghnoos
import gh.http_server
print(http_status_text(200), http_status_text(404))
```
```text
OK Not Found
```

## Reference 367 — Constant-time text comparison: `ct_equal_text` in `gh.crypto`

Ordinary text comparison (`==`) stops at the first different character and that shorter time can be a sign of the value of one side; for a password, token, fingerprint and message digest it is dangerous. `ct_equal_text(a, b)` has no such fault: it always goes to the end of the longer text, puts a neutral value for the shorter, and gathers the differences with `|` and `^` into one accumulator; so its time does not depend on where the first difference is.

- The output is `Bool`: `true` only when the two texts are the same length and equal character by character.
- Characters are compared with `char_code`, so Persian and multi-byte text behaves like Latin.
- Unequal lengths are recorded in the same accumulator (`d = 1`) and the loop goes on to the end; only the length itself is known beforehand.
- For comparing raw bytes (`[Int]`) there is `ct_equal` inside the library; `ct_equal_text` gives the same meaning for `Str`.

```ghoghnoos
import gh.crypto
print(ct_equal_text("کد", "کد"), ct_equal_text("abc", "abd"))
```
```text
true false
```

## Reference 368 — Constant-time byte comparison: `ct_equal_bytes` in `gh.crypto`

The same rule of Reference 367 for raw `Bytes`, where the data may not be valid UTF-8 and `text()` rejects it; it is used for comparing a key, a cipher tag and an HMAC response before turning to text.

- `ct_equal_bytes(a, b) -> Bool` goes to the end of the longer sequence, puts a neutral value for the shorter part and gathers with `|` and `^`.
- Unequal lengths are recorded in the accumulator from the start (`d = 1`) and the loop is not shortened; only the length itself is known beforehand.
- Because there is no direct access to one byte of `Bytes` in the language, byte-by-byte comparison is done with `bytes_slice(a, i, 1)` and the equality of that one byte; so on each repetition a one-byte slice is compared and the loop does not leave before the end.

```ghoghnoos
import gh.crypto
print(ct_equal_bytes(bytes("سلام"), bytes("سلام")), ct_equal_bytes(bytes("abc"), bytes("ab")))
```
```text
true false
```

## Reference 369 — Circular rotation and bit width: `rotate_left`, `rotate_right` and `bit_width` in `gh.bits`

`rotate_left(a, n)` and `rotate_right(a, n)` rotate the bits of a 64-bit two's complement integer in a 64-ring; `n` may be larger than 64 or negative, because it first comes in modulo 64 (with a non-negative result). Rotation with `n = 0` (or any multiple of 64) returns the number unchanged and `rotate_right(rotate_left(a, k), k)` is always `a`.

- For a negative number the arithmetic right shift (`>>`) does not do the job; the result is cut with the mask `(1 << k) - 1` so the upper bits rotate right down properly instead of being filled with the sign bit.
- `bit_width(a)` gives the number of bits needed to show `a`: 0 for zero, for 1 to `2^63-1` it is `floor(log2(a)) + 1`, and for every negative number 64 (all the sign-extended bits). This is the same `64 - leading_zeros(a)`.

```ghoghnoos
import gh.bits
print(hex_text(rotate_left(0x123456789abcdef0, 8)))
print(hex_text(rotate_right(0x123456789abcdef0, 8)))
print(hex_text(rotate_left(-2, 1)), hex_text(rotate_left(1, -1)), rotate_left(5, 64))
print(hex_text(rotate_right(1, 1)), hex_text(rotate_right(-1, 3)))
print(bit_width(0), bit_width(1), bit_width(255), bit_width(-1))
```
```text
3456789abcdef012
f0123456789abcde
fffffffffffffffd 8000000000000000 5
8000000000000000 ffffffffffffffff
0 1 8 64
```

## Reference 370 — Swapping bytes and counting ones: `swap_endian32`, `swap_endian64` and `parity` in `gh.bits`

`swap_endian32(a)` reverses the four least significant bytes of `a` (`0x11223344` → `0x44332211`) and if bit 31 of the sign is set it extends the result from it so it sits right in a 64-bit two's complement integer: `swap_endian32(0x000000FF)` is `-16777216`, which is the same `0xFFFFFFFFFF000000`. `swap_endian64(a)` does the same on all eight bytes and does not move the bits; for example `swap_endian64(1)` is the same `2^56`.

`parity(a)` counts the one bits over all 64 bits (including the sign bit of a negative number) and gives 1 if their count is odd and 0 if even; so `parity(-1)` is zero because all 64 bits are one.

```ghoghnoos
import gh.bits
print(hex_text(swap_endian32(0x11223344)), swap_endian32(0x000000FF))
print(hex_text(swap_endian64(0x0102030405060708)), swap_endian64(1))
print(parity(7), parity(5), parity(-1), parity(0))
```
```text
44332211 -16777216
807060504030201 72057594037927936
1 0 0 0
```

## Reference 371 — Euclidean division: `div_euclid` and `rem_euclid` in `gh.int`

In native division the remainder `a % b` has the sign of `a`; for example `-7 % 3` becomes `-1`. `rem_euclid(a, b)` always brings the remainder into the range `[0, |b|)`: if `r = a % b` is negative, one `|b|` is added to it, so `rem_euclid(-7, 3)` is `2`. `div_euclid(a, b)` is the matching quotient so that `a = q × b + r` holds with that same non-negative remainder: `div_euclid(-7, 3)` is `-3` because `3 × -3 + 2 = -7`. The sign of `b` has no effect on the remainder and is counted only in the quotient: `rem_euclid(7, -3)` is `1` too but `div_euclid(7, -3)` becomes `-2`. Division by zero and `INT_MIN / -1` give a Persian error message, not a wrong value.

```ghoghnoos
import gh.int
print(div_euclid(7, 3), rem_euclid(-7, 3))
print(div_euclid(-7, -3), rem_euclid(7, -3))
```
```text
2 2
3 1
```

## Reference 372 — Integer power: `checked_pow`, `wrapping_pow` and `saturating_pow` in `gh.int`

The three power functions work with repeated squaring and differ only in behaviour on overflow. `checked_pow(a, e)` accepts only a non-negative power (`0^0 = 1`) and gives `Some` if no step overflows: `checked_pow(2, 62)` is `Some(4611686018427387904)` but `checked_pow(10, 19)`, since it passes `INT_MAX`, becomes `None` and `checked_pow(5, -1)` is `None` too. `wrapping_pow(a, e)` wraps modulo 2^64: `wrapping_pow(2, 63)` is the same `INT_MIN`, that is `-9223372036854775808`, and `wrapping_pow(2, 64)` becomes zero. `saturating_pow(a, e)` sticks to the boundary: `saturating_pow(10, 19)` is `INT_MAX`, and `saturating_pow(-2, 64)`, whose absolute value passes `|INT_MIN|`, sticks to `INT_MAX` because the first crossing of the boundary is with a positive addition/product. A negative power in the last two is a run-time error.

```ghoghnoos
import gh.int
print(checked_pow(2, 10), checked_pow(2, 62), checked_pow(10, 19), checked_pow(0, 0), checked_pow(5, -1))
print(wrapping_pow(2, 63), wrapping_pow(2, 64), wrapping_pow(3, 5))
print(saturating_pow(10, 19), saturating_pow(-2, 63), saturating_pow(-2, 64), saturating_pow(2, 10))
```
```text
Some(1024) Some(4611686018427387904) None Some(1) None
-9223372036854775808 0 243
9223372036854775807 -9223372036854775808 9223372036854775807 1024
```

## Reference 373 — Rounding division: `div_floor` and `div_ceil` in `gh.int`

Division `/` in this language takes the quotient toward zero (`-7 / 2` is `-3`), so for rounding down or up there are two functions `div_floor(a, b)` and `div_ceil(a, b)`. Both work with the remainder `a % b`: if the remainder is zero the native quotient is right; otherwise in `div_floor` when the remainder's sign is not the same as the divisor's one is taken from the quotient, and in `div_ceil` when it is the same, one is added. As a result `div_floor(7, 2)` is `3`, `div_ceil(7, 2)` is `4`, `div_floor(-7, 2)` is `-4`, `div_ceil(-7, 2)` is `-3`, `div_floor(7, -2)` is `-4` and `div_ceil(7, -2)` is `-3`; and `div_floor(-7, -2)` is `3` and `div_ceil(-7, -2)` is `4`. Division by zero and `INT_MIN_64 / -1` are a run-time error in both.

```ghoghnoos
import gh.int
print(div_floor(7, 2), div_ceil(7, 2))
print(div_floor(-7, 2), div_ceil(-7, 2))
print(div_floor(7, -2), div_ceil(7, -2))
print(div_floor(-7, -2), div_ceil(-7, -2))
print(div_floor(-6, 2), div_ceil(-6, 2), div_floor(0, 5), div_ceil(0, -5))
```
```text
3 4
-4 -3
-4 -3
3 4
-3 -3 0 0
```

## Reference 374 — Base-two floor and ceiling: `log2_floor` and `log2_ceil` in `gh.bits`

The two functions work on the count of leading zeros (`leading_zeros`): `log2_floor(a)` is the position of the most significant one bit and `log2_ceil(a)` is the same and one more if a is not a power of two. For `1` both give `0`, for `64` both `6`, and for `100` the floor is `6` and the ceiling `7`; zero and negative numbers have no definition and give `0`. Being a power of two and the next power of two are themselves in `gh.math` (`is_pow2`, `next_pow2`).

```ghoghnoos
import gh.bits
print(log2_floor(1), log2_floor(64), log2_floor(100), log2_floor(0), log2_floor(-8))
print(log2_ceil(1), log2_ceil(64), log2_ceil(100), log2_ceil(65), log2_ceil(0))
```
```text
0 6 6 0 0
0 6 7 7 0
```

## Reference 375 — Quotient and remainder together: `div_rem` and `is_divisible` in `gh.int`

`div_rem(a, b)` gives both results of division toward zero in one list: the first element is the quotient and the second the remainder, which has the sign of `a`. So `div_rem(7, 2)` is `[3, 1]`, `div_rem(-7, 2)` is `[-3, -1]`, `div_rem(-6, 3)` is `[-2, 0]` and `div_rem(0, 5)` is `[0, 0]`. `is_divisible(a, b)` says whether the remainder is zero: `is_divisible(12, 4)` is `true`, `is_divisible(12, 5)` is `false` and `is_divisible(-9, 3)` is `true`; `INT_MIN_64` is divisible by `-1` and gives `true`. Division by zero and `INT_MIN_64 / -1` are a run-time error in `div_rem`.

```ghoghnoos
import gh.int
print(div_rem(7, 2), div_rem(-7, 2), div_rem(-6, 3), div_rem(0, 5))
print(is_divisible(12, 4), is_divisible(12, 5), is_divisible(-9, 3), is_divisible(0, 7))
```
```text
[3, 1] [-3, -1] [-2, 0] [0, 0]
true false true true
```

## Reference 376 — Absolute value in three modes: `checked_abs`, `wrapping_abs` and `saturating_abs` in `gh.int`

The absolute value of `INT_MIN_64` does not fit in 64-bit arithmetic because its absolute value is one more than `INT_MAX_64`; the three functions close this boundary each in its own way. `checked_abs(a)` gives `None` for `INT_MIN_64` and `Some` for the rest: `checked_abs(5)` is `Some(5)`, `checked_abs(-7)` is `Some(7)` and `checked_abs(0)` is `Some(0)`. `wrapping_abs(a)` wraps modulo 2^64, so `wrapping_abs(INT_MIN_64)` stays the same `-9223372036854775808`. `saturating_abs(a)` sticks to the boundary: `saturating_abs(-7)` is `7` and `saturating_abs(INT_MIN_64)` is `9223372036854775807`.

```ghoghnoos
import gh.int
print(checked_abs(5), checked_abs(-7), checked_abs(0), checked_abs(INT_MIN_64))
print(wrapping_abs(5), wrapping_abs(-7), wrapping_abs(INT_MIN_64))
print(saturating_abs(5), saturating_abs(-7), saturating_abs(INT_MIN_64))
```
```text
Some(5) Some(7) Some(0) None
5 7 -9223372036854775808
5 7 9223372036854775807
```

## Reference 377 — Bit extraction and insertion: `bit_extract` and `bit_insert` in `gh.bits`

`bit_extract(a, offset, width)` returns bits `offset` to `offset + width - 1` as a non-negative number and `bit_insert(a, offset, width, value)` replaces that same slice with the least significant bits of `value` and leaves the rest of the bits of `a` untouched. For example `bit_extract(0x1234, 4, 8)` is `35` because `0x23` remains, and `bit_extract(53, 1, 3)` is `2` (because 53 is the same binary 110101). `bit_insert(0, 4, 4, 0xF)` is `240` and `bit_insert(0xFF, 4, 4, 0x3)` becomes `63`. A width outside 64 bits is cut at the end of the number: `bit_extract(255, 6, 10)` is `3`; an `offset` outside `0..63` or a negative width gives `0` in reading and `a` itself in writing.

```ghoghnoos
import gh.bits
print(bit_extract(0x1234, 4, 8), bit_extract(-1, 0, 4), bit_extract(53, 1, 3))
print(bit_extract(255, 6, 10), bit_extract(255, 64, 4), bit_extract(255, 0, 0))
print(bit_insert(0, 4, 4, 0xF), bit_insert(0xFF, 4, 4, 0x3), bit_insert(0, 0, 4, -1))
print(bit_insert(255, 64, 4, 5), bit_insert(255, 0, 0, 5))
```
```text
35 15 2
3 0 0
240 63 15
255 255
```

## Reference 378 — Extended common divisor: `egcd(a, b)` in `gh.math`

`egcd(a, b)` returns the triple `[g, x, y]` where `a*x + b*y = g` and `g` is non-negative and is the same `gcd(a, b)`; the coefficients come from the Euclidean algorithm. For example `egcd(240, 46)` is `[2, -9, 47]` because `240×(-9) + 46×47 = 2`, and `egcd(81, 57)` becomes `[3, -7, 10]`. If `b = 0` we get `[|a|, sign of a, 0]`: `egcd(12, 0)` is `[12, 1, 0]` and `egcd(-12, 8)` is `[4, -1, -1]`. `egcd(0, 0)` is `[0, 1, 0]`.

```ghoghnoos
import gh.math
let r = egcd(240, 46)
print(r[0], r[1], r[2], 240 * r[1] + 46 * r[2])
let p = egcd(12, 0)
let q = egcd(0, 12)
let z = egcd(0, 0)
print(p[0], p[1], p[2])
print(q[0], q[1], q[2])
print(z[0], z[1], z[2])
let u = egcd(-12, 8)
let v = egcd(12, -8)
let w = egcd(-12, -8)
print(u[0], u[1], u[2])
print(v[0], v[1], v[2])
print(w[0], w[1], w[2])
let t1 = egcd(35, 15)
let t2 = egcd(81, 57)
let t3 = egcd(7, 5)
print(t1[0], t1[1], t1[2])
print(t2[0], t2[1], t2[2])
print(t3[0], t3[1], t3[2])
```
```text
2 -9 47 2
12 1 0
12 0 1
0 1 0
4 -1 -1
4 1 1
4 -1 1
5 1 -2
3 -7 10
1 -2 3
```

## Reference 379 — List prefix and suffix: `has_prefix` and `has_suffix` in `gh.lists`

`has_prefix(xs, prefix)` says whether the first elements of `xs` are exactly `prefix` and `has_suffix(xs, suffix)` checks the same for the final elements with `suffix`. An empty prefix or suffix is always true, and a length larger than `xs` itself is always false: `has_prefix([1, 2, 3], [1, 2])` is `true` and `has_prefix([1, 2, 3], [2])` is `false`; `has_suffix([1, 2, 3], [2, 3])` is `true` and `has_suffix([1, 2, 3], [1, 2])` is `false`. It works on non-numeric lists too: `has_suffix(["a"], ["a"])` is `true`.

```ghoghnoos
import gh.lists
let e: [Int] = []
print(has_prefix([1, 2, 3], [1, 2]), has_prefix([1, 2, 3], [2]), has_prefix([1, 2, 3], []))
print(has_prefix(e, e), has_prefix(e, [1]), has_prefix([1, 2], [1, 2, 3]))
print(has_suffix([1, 2, 3], [2, 3]), has_suffix([1, 2, 3], [1, 2]), has_suffix([1, 2, 3], []))
print(has_suffix(["a"], ["a"]), has_suffix([1, 2, 3], [1, 2, 3, 4]), has_suffix(e, e))
```
```text
true false true
true false false
true false true
true false true
```

## Reference 380 — Dropping a list prefix and suffix: `drop_prefix` and `drop_suffix` in `gh.lists`

`drop_prefix(xs, prefix)` if the start of `xs` is exactly `prefix` drops it and returns the rest, otherwise returns the whole `xs` unchanged; `drop_suffix` does the same for `suffix` at the end. An empty prefix or suffix does not change the list: `drop_prefix([1, 2, 3], [1])` is `[2, 3]`, `drop_prefix([1, 2, 3], [2])` is `[1, 2, 3]`, and `drop_suffix([1, 2, 3], [2, 3])` is `[1]`. It works on non-numeric lists too: `drop_prefix(["a", "b"], ["a"])` is `["b"]`.

```ghoghnoos
import gh.lists
let e: [Int] = []
print(drop_prefix([1, 2, 3], [1]), drop_prefix([1, 2, 3], [2]), drop_prefix([1, 2, 3], []))
print(drop_prefix([1, 2, 3], [1, 2]), drop_prefix(e, e), drop_prefix([1], [1, 2]))
print(drop_suffix([1, 2, 3], [2, 3]), drop_suffix([1, 2, 3], [1, 2]), drop_suffix([1, 2, 3], []))
print(drop_suffix(["a", "b"], ["b"]), drop_suffix(["a"], ["a"]), drop_suffix(e, e))
```
```text
[2, 3] [1, 2, 3] [1, 2, 3]
[3] [] [1]
[1] [1, 2, 3] [1, 2, 3]
["a"] [] []
```

## Reference 381 — Removing all repeats of a substring: `remove_all` in `gh.strings`

`remove_all(s, sub)` removes every non-overlapping repeat of `sub` from `s` and glues the rest; an empty substring returns `s` unchanged. `remove_all("a-b-a-c", "a-")` is `"b-c"`, `remove_all("aaaa", "aa")` is `""` (pair by pair, not overlapping) and `remove_all("abc", "x")` is `"abc"`.

```ghoghnoos
import gh.strings
print(remove_all("a-b-a-c", "a-"), remove_all("aaaa", "aa"), remove_all("abc", "x"))
print(remove_all("abc", ""), remove_all("a b c", " "), remove_all("", "a"))
print(remove_all("one two two", "two"), remove_all("xababx", "ab"))
```
```text
b-c  abc
abc abc 
one   xx
```

## Reference 382 — Transforming all values of a hash map: `hash_map_map_values` in `gh.hashmap`

`hash_map_map_values(m, f)` returns a map of the same size with the same keys and the same capacity whose each cell's value is transformed with `f`; `f` can change the value type too (from text to number or the other way). An empty map returns empty too and `hash_map_get_or` on an absent key gives the default value.

```ghoghnoos
import gh.hashmap
let m: HashMap[Str] = hash_map_seed("آ", "یک", 4)
let m2 = hash_map_put(m, "ب", "دو")
let len_map = hash_map_map_values(m2, (s) => len(s))
print(hash_map_get_or(len_map, "آ", 0), hash_map_get_or(len_map, "ب", 0), hash_map_get_or(len_map, "zz", -1))
let bang = hash_map_map_values(m2, (s) => s + "!")
print(hash_map_get_or(bang, "ب", "-"), hash_map_len(bang))
let none382: [(Str, Int)] = []
let emp382: HashMap[Int] = hash_map_from(none382, 2)
print(hash_map_len(hash_map_map_values(emp382, (n) => n * 2)))
```
```text
2 2 -1
دو! 2
0
```

## Reference 383 — Recognising a single digit or letter character: `is_digit_char` and `is_alpha_char` in `gh.strings`

`is_digit_char(c)` says whether `c` is a digit character — Latin, Persian or Arabic; `is_alpha_char(c)` says a letter — Latin or a letter of the Arabic and Persian script. Both accept only one character: an empty or multi-character string is false, not an error. A digit and a sign and a space are not a letter and a letter is not a digit.

```ghoghnoos
import gh.strings
print(is_digit_char("7"), is_digit_char("۷"), is_digit_char("٣"), is_digit_char("a"), is_digit_char(""), is_digit_char("12"))
print(is_alpha_char("A"), is_alpha_char("م"), is_alpha_char("گ"), is_alpha_char("ک"), is_alpha_char("7"), is_alpha_char(" "), is_alpha_char("ab"), is_alpha_char("۵"))
```
```text
true true true false false false
true true true true false false false false
```

## Reference 384 — Counting overlapping repeats: `count_overlap` in `gh.strings`

`count_overlap(s, sub)` counts the repeats of `sub` in `s`, but unlike `count_of` it also counts overlapping repeats: in "aaa" it sees the substring "aa" twice, because it goes one character forward each time. An empty substring gives zero, not an endless loop.

```ghoghnoos
import gh.strings
print(count_overlap("aaa", "aa"), count_of("aaa", "aa"), count_overlap("aaaa", "aa"), count_overlap("abc", ""), count_overlap("سلام سلام", "سلام"))
```
```text
2 1 3 0 2
```

## Reference 385 — Putting a prefix and suffix: `ensure_prefix` and `ensure_suffix` in `gh.strings`

`ensure_prefix(s, p)` puts the prefix `p` only when `s` does not already start with it; `ensure_suffix(s, p)` does the same for the suffix. An empty prefix or suffix, or one that is already there, leaves the string unchanged — so calling them again does not change the result.

```ghoghnoos
import gh.strings
print(ensure_prefix("bar", "foo"), ensure_prefix("foobar", "foo"), ensure_prefix("x", ""))
print(ensure_suffix("bar", ".txt"), ensure_suffix("a.txt", ".txt"), ensure_prefix("سلام", "به "))
```
```text
foobar foobar x
bar.txt a.txt به سلام
```

## Reference 386 — Counting lines: `count_lines` in `gh.strings`

`count_lines(text)` is the count of the text's lines: an empty text has zero lines and a trailing newline makes no extra empty line, so "a" and "a\n" are both one line and "\n" is one line. A Windows newline is counted the same newline.

```ghoghnoos
import gh.strings
print(count_lines(""), count_lines("a"), count_lines("a\n"), count_lines("a\nb"), count_lines("\n"), count_lines("\n\n"), count_lines("a\r\nb\r\n"))
```
```text
0 1 1 2 1 2 2
```

## Reference 387 — Transform with position: `map_indexed` in `gh.lists`

`map_indexed(xs, f)` like `map_all` transforms each member, but gives the member's own position (from 0) to `f` too: `f(position, member)`. An empty list gives an empty list and the output length equals the input length.

```ghoghnoos
import gh.lists
let empty: [Int] = []
print(map_indexed([10, 20, 30], (i, x) => i * 100 + x))
print(map_indexed(["a", "b"], (i, s) => s + ":" + str(i)))
print(map_indexed(empty, (i, x) => i))
```
```text
[10, 120, 230]
["a:0", "b:1"]
[]
```

## Reference 388 — Removing repeated lines: `unique_lines` in `gh.strings`

`unique_lines(s)` breaks the text into lines and keeps only the first occurrence of each line in the same order; an empty line is counted like any other line and the trailing newline is kept.

```ghoghnoos
import gh.strings
print(unique_lines("b\na\nb\nc\na"))
print(unique_lines("x\nx\nx"))
print("[" + unique_lines("") + "]")
```
```text
b
a
c
x
[]
```

## Reference 389 — A stable key-value store: `gh.kv`

`gh.kv` is a key-value store on one text file. Keys are always kept sorted, the search is binary, and Persian keys and values stay safe with TAB and newline, because both are escaped before writing and opened when reading. `kv_save` first writes the neighbouring file and then puts it in place of the main file by replacing, so a half-finished write does not spoil the store.

```ghoghnoos
import gh.kv
let p = "/tmp/gh-kv-tut.txt"
if exists(p):
    remove_file(p)
var kv = kv_empty()
kv = kv_set(kv, "نام", "ققنوس")
kv = kv_set(kv, "سال", "۱۴۰۵")
kv = kv_set(kv, "نام", "ققنوس تازه")
print(kv_len(kv))
print(kv_keys(kv))
print(kv_save(p, kv))
print(kv_read(p, "نام"))
kv_put(p, "زبان", "ققنوس")
print(kv_count(p))
kv_remove(p, "سال")
print(kv_keys(kv_load(p)))
remove_file(p)
```
```text
2
["سال", "نام"]
true
Some("ققنوس تازه")
3
["زبان", "نام"]
```

- The store is invariant in memory: `kv_set` and `kv_del` return a fresh store and do not change the previous one; so you can keep the earlier version and see the difference.
- `kv_get` gives the value in `Option[Str]`: `Some` means it is there, `None` it is not. `kv_has` only says yes/no.
- For working directly on the file there are `kv_read`, `kv_put`, `kv_remove` and `kv_count`; each one reads the file, makes one change and returns. For several changes in a row, read the store once and write once.
- The format itself is also available: `kv_render(kv)` the file text and `kv_parse(text)` the store from text; useful for backing up or sending the store in one message.

## Reference 390 — Running processes in parallel: `run_parallel`, `spawn_all` and `wait_all` in `gh.process`

Concurrency in this language is process-based: each child has separate memory and the outputs of `spawn` and `wait` (Reference 14) are gathered in one place with these three functions. `spawn_all` puts all commands in the background at once and gives each child's number in order; `wait_all` waits for all to finish in that same order and returns the `[exit code, signal]` pair of each; `run_parallel` does both jobs together and only puts each command's exit code in that same place in the input list.

```ghoghnoos
import gh.process
unsafe:
    print(run_parallel(["exit 0", "exit 3", "true"]))
    let pids = spawn_all(["true", "false"])
    print(len(pids))
    let ends = wait_all(pids)
    print(ends[0][0])
    print(ends[1][0])
```
```text
[0, 3, 0]
2
0
1
```

- The order of the outputs is the order of the commands, even though the jobs finish at the same time and out of order; that is why the result is repeatable.
- `spawn_all` and `wait_all` like `spawn` and `wait` must be called inside an `unsafe` block, because they run an external process.
- Each command is run through the system shell, so `"exit 3"` works too; for heavy work give several independent commands so they spread over the free cores.

## Reference 391 — Filtering and gathering a hash map: `hash_map_keep` and `hash_map_to_pairs` in `gh.hashmap`

`hash_map_keep(m, f)` builds a fresh map that keeps only the cells where `f(key, value)` is true; the capacity and bucket places are those of the original map and `hash_map_len` gives the count of the kept ones. `hash_map_to_pairs(m)` puts all `(key, value)` pairs in one list so they can be worked with the list functions (sorting, joining, counting); its order is the same order as `hash_map_keys` and `hash_map_vals`. Neither changes the input map and an empty map works right too.

```ghoghnoos
import gh.hashmap
let m0: HashMap[Int] = hash_map_seed("آ", 1, 8)
let m1 = hash_map_put(m0, "bb", 20)
let m2 = hash_map_put(m1, "ccc", 300)
let big = hash_map_keep(m2, (k, v) => v >= 20)
print(hash_map_keys(big), hash_map_len(big))
print(hash_map_to_pairs(big))
let none471: [(Str, Int)] = []
let emp471: HashMap[Int] = hash_map_from(none471, 2)
print(hash_map_to_pairs(emp471), hash_map_len(hash_map_keep(emp471, (k, v) => true)))
```
```text
["bb", "ccc"] 2
[("bb", 20), ("ccc", 300)]
[] 0
```

- The picker takes two arguments too: key and value; if only the value matters, ignore the key's name.
- To bring the filtered map back to sorted pairs, sort the output of `hash_map_to_pairs` with `sort_by_str_key` (Reference 259).
- `hash_map_map_values` (Reference 382) changes the values but does not prune cells; for pruning, this same `hash_map_keep` is there.

## Reference 392 — Joining and prefixing the key-value store: `kv_merge` and `kv_starting` in `gh.kv`

`kv_merge(a, b)` joins two sorted stores in one pass; the common key comes from `b` and the output is sorted too. `kv_starting(kv, prefix)` gives a fresh store with keys that start with the given prefix — for namespacing keys like `db.host` and `db.port`. Both leave the inputs untouched and answer an empty store right too.

```ghoghnoos
import gh.kv
let a = kv_set(kv_set(kv_empty(), "app.name", "ققنوس"), "app.version", "2")
let b = kv_set(kv_set(kv_empty(), "app.version", "3"), "db.host", "local")
let merged = kv_merge(a, b)
print(kv_keys(merged))
print(kv_get(merged, "app.version"), kv_get(merged, "db.host"))
let db = kv_starting(merged, "db.")
print(kv_keys(db), kv_len(db))
let none472 = kv_starting(kv_empty(), "x")
print(kv_len(none472), kv_keys(kv_merge(kv_empty(), a)))
```
```text
["app.name", "app.version", "db.host"]
Some("3") Some("local")
["db.host"] 1
0 ["app.name", "app.version"]
```

- If the value of `a` must win, swap the two arguments: `kv_merge(b, a)`.
- `kv_starting(kv, "")` returns the whole store; a missing prefix gives an empty store.

## Reference 393 — Copying and moving a text file: `copy_text` and `move_text` in `gh.fs`

`copy_text(src, dst)` rewrites all the source text into the destination and `move_text(src, dst)` removes the source after a successful copy. Both are `unsafe` and `true` means the job was done.

- A missing source file ⇒ `false`; with `size` it is separated from a real empty file, which is copied right too.
- Source and destination being the same path after cleaning ⇒ no job and `true`; so "copying onto itself" does not empty the file.
- If the copy fails, `move_text` leaves the source untouched and gives `false`.
- This reference also closes the old `write` bug: the return of `write` used to be compared with the character count and for Persian text ("سلام" is eleven characters and twenty bytes) it gave `false` even with a full write; now it is compared with the byte count.

```ghoghnoos
import gh.fs

unsafe:
    write("/tmp/gh-copy-src.txt", "سلام ققنوس\n")
    print(copy_text("/tmp/gh-copy-src.txt", "/tmp/gh-copy-dst.txt"))
    print(read("/tmp/gh-copy-dst.txt") == "سلام ققنوس\n")
    print(move_text("/tmp/gh-copy-dst.txt", "/tmp/gh-copy-moved.txt"))
    print(size("/tmp/gh-copy-dst.txt"), read("/tmp/gh-copy-moved.txt"))
    print(copy_text("/tmp/gh-none.txt", "/tmp/gh-copy-x.txt"))
    print(copy_text("/tmp/gh-copy-src.txt", "/tmp/gh-copy-src.txt"), size("/tmp/gh-copy-src.txt"))
    remove("/tmp/gh-copy-src.txt")
    remove("/tmp/gh-copy-moved.txt")
```
```text
true
true
true
-1 سلام ققنوس

false
true 20
```

- For moving without reading all the text (the same kernel rename) the low-level function is in `gh.os_linux`; these two are simple and safe and read the text.
- An existing destination is overwritten; check with `size(dst)` before copying.

## Reference 394 — The nth prime: `nth_prime` in `gh.math`

`nth_prime(n)` counting from one, gives the nth prime: 1 → 2, 5 → 11 and 100 → 541. For n < 1 there is no number and it returns zero so that "absence" stays separate from a find — the same convention as `prev_prime`. The search uses `next_prime` and skips evens.

```ghoghnoos
import gh.math
print(nth_prime(1), nth_prime(5), nth_prime(100))
print(nth_prime(0), nth_prime(-3))
print(prime_pi(nth_prime(100)))
```
```text
2 11 541
0 0
100
```

- Automatic check: `prime_pi(nth_prime(100))` always gives 100 — counting the primes up to the hundredth prime is again the hundredth prime.
- For the list of all primes up to n, write the loop with `next_prime`; for counting, `prime_pi` is direct.

## Reference 395 — Remainder and greatest common divisor of a big number: `big_mod` and `big_gcd` in `gh.numeric`

`big_mod(a, b)` gives the non-negative remainder `a mod b` in the range `[0, |b|)` — the same convention as `pow_mod` — and unlike `big_divmod` has no truncation-to-zero sign: (−1) mod 7 is 6 not −1. `big_gcd(a, b)` gives the greatest common divisor with the Euclidean algorithm on absolute values; `gcd(a, 0) = |a|` and the result is always non-negative. For an empty `b`, `big_mod` returns zero so division by zero does not leak.

```ghoghnoos
import gh.numeric
let a = big_pow(big_from_int(10), 30)
print(big_to_str(big_mod(a, big_from_int(7))))
print(big_to_str(big_mod(big_sub(big_zero(), big_from_int(1)), big_from_int(7))))
print(big_to_str(big_gcd(big_from_int(1071), big_from_int(462))))
print(big_to_str(big_gcd(big_pow(big_from_int(2), 40), big_pow(big_from_int(2), 12))))
print(big_to_str(big_mod(big_from_int(5), big_zero())), big_to_str(big_gcd(big_zero(), big_from_int(12))))
```
```text
1
6
21
4096
0 12
```

- For a big modular power, write the multiplication loop with this same `big_mod` at each step; the result never grows beyond `b`.
- `big_divmod` (the same reference) gives a signed remainder; for modular arithmetic, `big_mod` is right.

## Reference 396 — Isolated nodes, sources and sinks: `isolated_nodes`, `source_nodes` and `sink_nodes` in `gh.graph`

Three questions about the place of nodes in a directed graph, all in node number order and without touching the graph:

- `isolated_nodes(adj)` gives the nodes that have neither an edge into them nor one out of them; a loop (u → u) does not make the node isolated because it has a neighbour and its in-degree is one.
- `source_nodes(adj)` gives the sources: in-degree 0.
- `sink_nodes(adj)` gives the sinks: out-degree 0.

An isolated node is both a source and a sink, so it comes in both lists.

```ghoghnoos
import gh.graph
let g = [[1], [2], [], []]
print(isolated_nodes(g))
print(source_nodes(g), sink_nodes(g))
let g2 = [[0], []]
print(isolated_nodes(g2), source_nodes(g2), sink_nodes(g2))
let empty476: [[Int]] = []
print(isolated_nodes(empty476), source_nodes(empty476), sink_nodes(empty476))
```
```text
[3]
[0, 3] [2, 3]
[1] [1] [1]
[] [] []
```

- An empty graph gives empty for all three.
- For the leaves of a rooted tree, `tree_leaves` (Reference 348) is right; these three work on a general directed graph.

## Reference 397 — Negating and mapping a matrix: `mat_neg` and `mat_map` in `gh.matrix`

`mat_neg(m)` mirrors every entry and `mat_map(m, f)` replaces every entry with `f`; both leave the matrix shape untouched, even unequal rows. An empty matrix stays empty and `mat_map` works with a one-argument closure.

```ghoghnoos
import gh.matrix
let m = [[1, -2], [3, 0]]
print(mat_neg(m))
print(mat_map(m, (v) => v * v))
let e477: [[Int]] = []
print(mat_neg(e477))
let jag = [[1], [2, 3]]
print(mat_map(jag, (v) => v + 10))
```
```text
[[-1, 2], [-3, 0]]
[[1, 4], [9, 0]]
[]
[[11], [12, 13]]
```

- `mat_neg(m)` is the same `mat_scale(m, -1)`; `mat_map` takes the place of any other entry-wise transform (for example `(v) => v * 3 + 1`).

## Reference 398 — Making a set from a raw list: `unique_of` and `count_unique` in `gh.sets`

The `gh.sets` functions worked on a list without repeats but had no way to build one from a raw list. `unique_of(xs)` makes the same list unique and keeps the order of each value's first appearance; `count_unique(xs)` gives the count of unique members, the same `len(unique_of(xs))` without building a fresh list. The input stays untouched and is checked with `==`, so it works on text, numbers and any other type.

```ghoghnoos
import gh.sets
print(unique_of([3, 1, 3, 2, 1]))
print(count_unique([3, 1, 3, 2, 1]))
print(unique_of(["ب", "آ", "ب"]), count_unique(["ب", "آ", "ب"]))
let empty478: [Int] = []
print(unique_of(empty478), count_unique(empty478))
```
```text
[3, 1, 2]
3
["ب", "آ"] 2
[] 0
```

- The order is stable: `[3, 1, 2]` not `[1, 2, 3]`; for sorting, pass the output to `sort_int` or `sort_str`.
- The cost of both in the worst case is quadratic (the same rule as the rest of the module); for large lists, `gh.hashmap` is right.

## Reference 399 — Cutting off the head of the queue: `drop_front` and `keep_front` in `gh.queue`

`drop_front(q, n)` gives the whole queue but the first n members and `keep_front(q, n)` that same first n members; both keep the order and do not change the input queue. `drop_front` is the plural counterpart of a single `dequeue` for taking in bulk and `keep_front` is the counterpart of `keep_last` from the head side.

- `n <= 0`: `drop_front` copies the whole queue and `keep_front` gives an empty queue.
- `n` larger than the length: `drop_front` gives an empty queue and `keep_front` the whole queue.

```ghoghnoos
import gh.queue
let q0: [Int] = []
let q = enqueue_all(q0, [10, 20, 30, 40])
print(drop_front(q, 2), drop_front(q, 0), drop_front(q, 9))
print(keep_front(q, 2), keep_front(q, 0), keep_front(q, 9))
print(keep_front(q, -1), drop_front(q, -3))
```
```text
[30, 40] [10, 20, 30, 40] []
[10, 20] [] [10, 20, 30, 40]
[] [10, 20, 30, 40]
```

- `keep_front(q, n)` is the same `drain_front(q, n)` but its name comes from the "keeping" side; for a window traversal, use its pair with `drop_front(q, 1)` in the loop.

## Reference 400 — The length of a month and adding years: `month_length` and `date_add_years` in `gh.time`

`month_length(y, m)` gives the count of the days of a Gregorian month (February in a leap year 29, months 4/6/9/11 thirty, the rest thirty-one) and for a month outside the range 1 to 12 returns zero. `date_add_years(d, n)` is the same `date_add_months(d, n * 12)`, so it also has the rule of clamping the day to the end of the target month: 29 February of a leap year going one year forward becomes 28 February of the next year.

```ghoghnoos
import gh.time
let d0 = Date(year: 2024, month: 2, day: 29)
let d1 = date_add_years(d0, 1)
print(month_length(2024, 2), month_length(2023, 2), month_length(2026, 9), month_length(2026, 13))
print(d1.year, d1.month, d1.day)
let d2 = date_add_years(Date(year: 2026, month: 12, day: 3), -2)
print(d2.year, d2.month, d2.day)
```
```text
29 28 30 0
2025 2 28
2024 12 3
```

- `month_length(2026, 0)` is zero too; to read a month's length from a date, give `month_length(d.year, d.month)`.

## Reference 401 — Swapping letter case and breaking into words: `swap_case` and `split_words` in `gh.strings`

`swap_case(s)` swaps the case of every Latin letter and leaves the other characters (Persian, digit, sign) untouched. `split_words(s)` breaks the text into a list of words with the same rule as `snake_case`: ASCII separators and the lower-to-upper case transition are word boundaries. (For capitalizing the first letter or Unicode title case, `capitalize` and `title_case` are in `gh.unicode`.)

```ghoghnoos
import gh.strings
print(swap_case("Hello World"))
print(swap_case("سلام A1"))
print(split_words("hello_world  again"))
print(split_words("my-varName"))
print(split_words("سلام دنیا"))
print(len(split_words("")))
```
```text
hELLO wORLD
سلام a1
["hello", "world", "again"]
["my", "var", "Name"]
["سلام", "دنیا"]
0
```

- `split_words("my-varName")` breaks on the lower-to-upper case transition too; `split_words("")` gives an empty list.

## Reference 402 — Removing consecutive repeats and counting runs: `dedupe_adjacent` and `run_count` in `gh.queue`

`dedupe_adjacent(xs)` keeps only the first of each run of equal members; unlike `dedupe` in `gh.lists`, a repeat separated from its equal stays (`[1, 2, 1]`). `run_count(xs)` says how many runs of equal members the list is made of and gives zero for an empty list. Both work on any member type and do not change the input.

```ghoghnoos
import gh.queue
print(dedupe_adjacent([1, 1, 2, 2, 2, 1]))
print(dedupe_adjacent(["a", "a", "b"]))
print(run_count([1, 1, 2, 2, 2, 1]))
print(run_count([]))
let q0: [Int] = []
print(dedupe_adjacent(q0))
```
```text
[1, 2, 1]
["a", "b"]
3
0
[]
```

- `len(dedupe_adjacent(xs))` equals `run_count(xs)`; `run_count([7])` is one.

## Reference 403 — Counting loops and the graph complement: `loop_count` and `complement_graph` in `gh.graph`

`loop_count(adj)` gives the count of `u → u` edges; a repeated loop is counted separately too, so `[[0, 0], []]` has two loops. `complement_graph(adj)` builds a fresh graph with the same nodes (0 to n-1) in which every edge `u → v` is not in the original graph; a loop never enters the complement and the neighbours of each node in the complement are ascending.

```ghoghnoos
import gh.graph
print(loop_count([[0, 1], [2], []]))
print(loop_count([[1], [0]]))
print(loop_count([[0, 0], []]))
print(complement_graph([[1, 2], [2], []]))
print(complement_graph([[0], []]))
let g0: [[Int]] = []
print(complement_graph(g0))
```
```text
1
0
2
[[], [0], [0, 1]]
[[1], [0]]
[]
```

- `edge_count(complement_graph(adj))` equals `n * (n - 1) - edge_count(adj) + loop_count(adj)` when there is no duplicate edge; `complement_graph` on an empty graph gives an empty list.

## Reference 404 — The smallest and largest matrix entry: `mat_min` and `mat_max` in `gh.matrix`

`mat_min(m)` and `mat_max(m)` give the smallest and largest entry of all rows. An empty matrix or a matrix with no entry returns zero for both, so if zero can be a real answer, check emptiness separately with `len(m) == 0`.

```ghoghnoos
import gh.matrix
print(mat_min([[3, 1], [4, 0]]), mat_max([[3, 1], [4, 0]]))
print(mat_min([[-5, 2]]), mat_max([[-5, 2]]))
let m0: [[Int]] = []
print(mat_min(m0), mat_max(m0))
print(mat_max(mat_neg([[3, 1], [4, 0]])))
```
```text
0 4
-5 2
0 0
0
```

- In `mat_neg([[3, 1], [4, 0]])` the entry 0 stays the same 0, so the maximum is zero; `mat_min` and `mat_max` see all rows on a jagged matrix too.

## Reference 405 — The smallest and largest numeric column: `csv_min_col` and `csv_max_col` in `gh.csv`

These two functions look at column `col` on the data rows (without the header) and count only the integer cells; an empty or non-numeric cell is ignored and if there is no numeric cell they give zero. (For a sum and mean that count a non-numeric cell as zero, there are `csv_sum_col` and `csv_avg_col`.)

```ghoghnoos
import gh.csv
let rows = [["name", "age"], ["آرش", "31"], ["مریم", "7"], ["کیان", ""]]
print(csv_min_col(rows, 1), csv_max_col(rows, 1))
print(csv_min_col([["a", "b"]], 0), csv_max_col([["a", "b"]], 0))
print(csv_min_col([["k", "v"], ["x", "-5"], ["y", "2"]], 1), csv_max_col([["k", "v"], ["x", "-5"], ["y", "2"]], 1))
```
```text
7 31
0 0
-5 2
```

- These two functions do not see the header; give the column by number and to find the number from the name, check `csv_row_map` or the header order.

## Reference 406 — All query parameters and reading a cookie: `http_query_pairs` and `http_cookie` in `gh.http_server`

`http_query_pairs(req)` gives all query parameters in order as a list of (name, raw value); a part without `=` has the value "" and an empty query gives an empty list. `http_cookie(req, name)` reads the cookie with the given name from the `Cookie` header and gives "" if it is not there. Neither decodes percent encodings; for decoding give `url_decode` in `gh.web`.

```ghoghnoos
import gh.http_server
let req = HttpReq(method: "GET", target: "/demo?a=1&b&c=", path: "/demo", query: "a=1&b&c=", headers: ["Cookie: sid=abc; theme=dark", "Host: example.com"], body: "")
print(http_query_pairs(req))
print(http_cookie(req, "theme"), http_cookie(req, "sid"), http_cookie(req, "none") == "")
let req0 = HttpReq(method: "GET", target: "/", path: "/", query: "", headers: [], body: "")
print(len(http_query_pairs(req0)), http_cookie(req0, "x") == "")
```
```text
[("a", "1"), ("b", ""), ("c", "")]
dark abc true
0 true
```

- For a single parameter `http_query_param` is shorter; for several cookies or counting them, combine `http_query_pairs` with `http_header(req, "cookie")`.

## Reference 407 — Running a command in another folder and the exit code of several commands: `run_in_dir` and `run_codes` in `gh.process`

`run_in_dir(dir, command)` runs the command inside the folder `dir` and afterwards returns the program's place to that same earlier folder; if the folder does not open it gives `-2` and if the command fails the return happens too. `run_codes(commands)` returns the exit code of each command separately (the output text is thrown away). Both are unsafe and are called inside an `unsafe:` block.

```ghoghnoos
import gh.process
unsafe:
    let r = run_in_dir("/tmp", "pwd")
    print(r[0], r[1] != "")
    print(run_codes(["true", "false", "exit 3"]))
    let bad = run_in_dir("/ناموجود-qq", "ls")
    print(bad[0])
```
```text
0 true
[0, 1, 3]
-2
```

- `run_in_dir` gives the `[exit code, output]` pair like `run`; for only the exit code `run_codes([command])[0]` is shorter.

## Reference 408 — Flattening and vertical stacking of a matrix: `mat_flatten` and `mat_vstack` in `gh.matrix`

`mat_flatten(m)` pours all the entries row by row into one list and accepts unequal rows too. `mat_vstack(a, b)` glues two matrices one behind the other and builds a fresh matrix; the inputs stay untouched and an empty `a` is allowed too.

```ghoghnoos
import gh.matrix
print(mat_flatten([[1, 2], [3]]))
print(mat_vstack([[1, 2]], [[3, 4]]))
print(mat_flatten([[]]))
print(mat_vstack([], [[9]]))
```
```text
[1, 2, 3]
[[1, 2], [3, 4]]
[]
[[9]]
```

- `len(mat_flatten(m))` equals the count of all entries; for gluing side by side (horizontally) there is not yet a function and it is built with `mat_map`/a loop.

## Reference 409 — Merging two maps: `hash_map_merge` in `gh.hashmap`

`hash_map_merge(a, b)` builds a fresh map that has all pairs of `a` and `b`; for a common key, the value of `b` wins. The input maps stay untouched and the output capacity is the same capacity as `a`.

```ghoghnoos
import gh.hashmap
let a = hash_map_from([("a", 1), ("b", 2)], 8)
let b = hash_map_from([("b", 20), ("c", 3)], 8)
let m = hash_map_merge(a, b)
print(hash_map_len(m), hash_map_get_or(m, "a", 0), hash_map_get_or(m, "b", 0), hash_map_get_or(m, "c", 0))
let n = hash_map_merge(hash_map_seed("x", 9, 8), m)
print(hash_map_len(n), hash_map_get_or(n, "x", 0))
```
```text
3 1 20 3
4 9
```

- For keeping only some pairs there is `hash_map_keep` and for transforming values `hash_map_map_values`; `hash_map_merge(m, m)` becomes equal to itself.

## Reference 410 — Escaping text for web markup: `markup_escape` and `markup_unescape` in `gh.web`

`markup_escape(s)` turns the five characters `& < > " '` into `&amp; &lt; &gt; &quot; &#39;` and `markup_unescape(s)` turns them back; it also reads numeric entities such as `&#39;` and `&#x27;` and leaves any entity it does not recognize untouched.

```ghoghnoos
import gh.web
print(markup_escape("<a href=\"x\">Tom & Jerry's</a>"))
print(markup_unescape("&lt;a&gt; &amp; &#39;x&#x27; ok"))
print(markup_unescape(markup_escape("a < b & c > d")))
print(markup_unescape("&unknown; &amp"))
print(markup_escape("") == "")
```
```text
&lt;a href=&quot;x&quot;&gt;Tom &amp; Jerry&#39;s&lt;/a&gt;
<a> & 'x' ok
a < b & c > d
&unknown; &amp
true
```

- `markup_escape` walks byte by byte, so every byte of Persian text passes through untouched; `markup_unescape` advances up to `;` and, if the entity is not valid, writes the same `&` back.

## Reference 411 — All cookies and the redirect response: `http_cookie_pairs` and `http_redirect` in `gh.http_server`

`http_cookie_pairs(req)` gives every cookie of the `Cookie` header, in order, as a list of (name, value) pairs; empty segments and ones without `=` are ignored. `http_redirect(conn, location)` sends a `302 Found` response with a `Location` header and an empty body over the connection, closes the connection, and reports whether the send succeeded.

```ghoghnoos
import gh.http_server
let req = HttpReq(method: "GET", target: "/", path: "/", query: "", headers: ["Cookie: sid=abc; theme=dark; x=1"], body: "")
print(http_cookie_pairs(req))
let req0 = HttpReq(method: "GET", target: "/", path: "/", query: "", headers: [], body: "")
print(len(http_cookie_pairs(req0)))
```
```text
[("sid", "abc"), ("theme", "dark"), ("x", "1")]
0
```

- `http_cookie(req, name)` is shorter when you want only one cookie; instead of counting by hand, take the length of `http_cookie_pairs(req)`.
- Use this function for a temporary redirect; for other codes call `http_respond(conn, status, content_type, body)`.

## Reference 412 — Removing Persian diacritics: `strip_harakat` in `gh.unicode`

`strip_harakat(s)` removes Persian and Arabic diacritics from text: the range `U+064B..U+065F` (fatḥa, ḍamma, kasra, sukūn, shadda, tanwīn and the like) and `U+0670` (dagger alif). All other characters, including digits and signs, stay untouched.

```ghoghnoos
import gh.unicode
print(strip_harakat("مُحَمَّد"))
print(strip_harakat("کِتابِ مَن"))
print(strip_harakat("سَلَام") == "سلام")
print(strip_harakat("") == "")
```
```text
محمد
کتاب من
true
true
```

- To compare text that may carry diacritics, call `strip_harakat` first and then `fold_equal`.
- Text without diacritics is itself; if a text has none, `strip_harakat` returns a version equal to it.

## Reference 413 — Dropping and transforming one CSV column: `csv_drop_col` and `csv_map_col` in `gh.csv`

`csv_drop_col(rows, i)` drops column `i` from every row (the header too) and leaves a row that lacks that column untouched. `csv_map_col(rows, i, f)` applies the function `f` to column `i` of data rows only; the header (row 0) and shorter rows are untouched.

```ghoghnoos
import gh.csv
let rows = [["name","age","city"],["سارا","31","شیراز"],["علی","27","رشت"]]
print(csv_drop_col(rows, 1))
print(csv_drop_col(rows, 9))
print(csv_map_col(rows, 0, (v) => v + "!"))
print(csv_map_col(rows, 5, (v) => v + "!"))
```
```text
[["name", "city"], ["سارا", "شیراز"], ["علی", "رشت"]]
[["name", "age", "city"], ["سارا", "31", "شیراز"], ["علی", "27", "رشت"]]
[["name", "age", "city"], ["سارا!", "31", "شیراز"], ["علی!", "27", "رشت"]]
[["name", "age", "city"], ["سارا", "31", "شیراز"], ["علی", "27", "رشت"]]
```

- An out-of-range index in both functions means "do nothing"; the same table is returned.
- To trim or clean the whitespace of a column, call `csv_map_col(rows, i, (v) => trim(v))`.

## Reference 414 — Replacing the path and the fragment: `uri_with_path` and `uri_with_fragment` in `gh.uri`

`uri_with_fragment(u, frag)` replaces the fragment and, with an empty `frag`, removes it. `uri_with_path(u, path)` changes the path and keeps the query, the fragment and the host prefix untouched; if the path does not start with `/`, the function adds it.

```ghoghnoos
import gh.uri
print(uri_with_fragment("https://x.ir/a?q=1#old", "new"))
print(uri_with_fragment("https://x.ir/a?q=1#old", ""))
print(uri_with_fragment("https://x.ir/a", "#top"))
print(uri_with_path("https://x.ir/old/page?q=1#f", "/new"))
print(uri_with_path("https://x.ir", "about"))
print(uri_with_path("https://x.ir/a?q=1", ""))
```
```text
https://x.ir/a?q=1#new
https://x.ir/a?q=1
https://x.ir/a#top
https://x.ir/new?q=1#f
https://x.ir/about
https://x.ir?q=1
```

- In `uri_with_fragment`, if `frag` comes with `#` it is placed just once.
- Change the query with `uri_with_query`; these two functions preserve the query.

## Reference 415 — A markup table: `render_markdown_table` in `gh.table`

`render_markdown_table(head, rows)` builds the table with `|` and a `---` separator line; a `|` inside a cell is escaped as `\|` and a newline is replaced with a space. Short rows are padded with empty cells up to the header count.

```ghoghnoos
import gh.table
print(render_markdown_table(["نام","سن"], [["سارا","31"],["علی","27"]]))
print(render_markdown_table(["a|b","c"], [["1","x\ny"]]))
print(render_markdown_table(["کلید","مقدار"], []))
```
```text
| نام | سن |
| --- | --- |
| سارا | 31 |
| علی | 27 |
| a\|b | c |
| --- | --- |
| 1 | x y |
| کلید | مقدار |
| --- | --- |
```

- For an aligned plain-text table in the terminal call `render_table`; this function is for raw text that has no fixed width.
- A data row longer than the header is cut so that no extra columns appear.

## Reference 416 — A markup table with alignment: `render_markdown_table_aligned` and `render_markdown_kv` in `gh.table`

`render_markdown_table_aligned(head, rows, aligns)` is the same markup table, with one marker per column: `<` or `l` left, `>` or `r` right, `^` or `c` center; any other marker leaves a plain `---`. `render_markdown_kv(pairs)` builds a two-column table of keys and values.

```ghoghnoos
import gh.table
print(render_markdown_table_aligned(["نام","سن"], [["سارا","31"],["علی","27"]], ["<", ">"]))
print(render_markdown_table_aligned(["کالا","تعداد","یادداشت"], [["کتاب","3","a|b"]], ["c", "l", "r"]))
print(render_markdown_kv([["نام","ققنوس"],["نسخه","1.18"]]))
```
```text
| نام | سن |
| --- | ---: |
| سارا | 31 |
| علی | 27 |
| کالا | تعداد | یادداشت |
| :---: | --- | ---: |
| کتاب | 3 | a\|b |
| کلید | مقدار |
| --- | --- |
| نام | ققنوس |
| نسخه | 1.18 |
```

- `render_markdown_table(head, rows)` calls this very function with an empty alignment list, so its output is identical to before.
- For an aligned plain-text table in the terminal call `render_table`, and for a table capped to the maximum width call `render_table_capped`.

## Reference 417 — A table with wrapped cells: `gh.table` and `render_table_wrapped`

`render_table_wrapped(head, rows, max_width, floor_w)` builds the same text table, but a cell that does not fit its column width is not cut; it breaks over several lines and the row takes as many lines as its tallest wrapped cell. Columns are still shortened with the same floor `floor_w` until the table fits in `max_width`. `wrap_cell(s, w)` breaks one cell into a list of lines of at most `w` characters, and `wrapped_row_lines(cells, ws, aligns, sep)` gives the lines of one row. Numbers stay right-aligned and an empty cell gives one empty line.

```ghoghnoos
import gh.table

let head: [Str] = ["واژه", "معنی", "بسامد"]
let rows: [[Str]] = [
    ["ققنوس", "پرنده‌ای که از خاکستر برمی‌خیزد", "3"],
    ["آذر", "ماه نهم", "12"],
]
print(render_table_wrapped(head, rows, 28, 4))
print(wrap_cell("", 5))
print(wrap_cell("یک دو سه", 4))
```

```text
واژه  | معنی         | بسامد
----------------------------
ققنوس | پرنده‌ای که  |     3
      | از خاکستر    |      
      | برمی‌خیزد    |      
آذر   | ماه نهم      |    12
[""]
["یک", "دو", "سه"]
```

- For free text such as descriptions and notes, wrapping beats cutting with `…`; when the width of one table line matters use `render_table_capped`, and when everything must stay on one line use `render_table`.

## Reference 418 — A wrapped table with a custom separator: `render_table_wrapped_sep`

`render_table_wrapped_sep(head, rows, max_width, floor_w, sep)` does the same work as `render_table_wrapped` with a custom `sep`; column shortening and cell breaking are computed with the width of that separator, and every non-space character of the separator becomes one dash in the dash line. `render_table_wrapped` itself calls it with `" | "`.

```ghoghnoos
import gh.table

let head: [Str] = ["نام", "شرح", "نمره"]
let rows: [[Str]] = [
    ["آذر بینا", "کتابخانهٔ تانسور برای عدد و ماتریس", "20"],
    ["ققنوس", "زبان", "7"],
]
print(render_table_wrapped_sep(head, rows, 30, 3, " ; "))
```

```text
نام      ; شرح          ; نمره
------------------------------
آذر بینا ; کتابخانهٔ    ;   20
         ; تانسور برای  ;     
         ; عدد و ماتریس ;     
ققنوس    ; زبان         ;    7
```

- For output in a delimited data format such as `;` or `,` use this same function; the numeric column stays right-aligned and the joined lines of a row stay aligned thanks to the empty cells.

## Reference 420 — Columns and transpose in `gh.table`: `col_values`, `select_cols`, `transpose_table`

`col_values(rows, c)` collects the cells of column `c` from every row and puts an empty cell when a row is shorter than that column. `select_cols(rows, idxs)` keeps the requested columns in the order of `idxs` (a repeated index is also allowed, and an index beyond the row gives an empty cell). `transpose_table(rows)` swaps rows and columns and its column count is the longest row length; so uneven rows are filled with empty cells in the transpose without error.

```ghoghnoos
import gh.table

let rows: [[Str]] = [["آذر", "20", "الف"], ["ققنوس", "7", "ب"], ["بینا"]]
print(col_values(rows, 1))
print(select_cols(rows, [2, 0]))
print(transpose_table(rows))
```

```text
["20", "7", ""]
[["الف", "آذر"], ["ب", "ققنوس"], ["", "بینا"]]
[["آذر", "ققنوس", "بینا"], ["20", "7", ""], ["الف", "ب", ""]]
```

- These three functions work on data and do not care about the print format; you can feed the output of `select_cols` or `transpose_table` straight into `render_table` or `render_markdown_table`.

## Reference 421 — Sorting table rows by one column: `sort_rows_by` in `gh.table`

`sort_rows_by(rows, c, numeric, desc)` sorts the rows by column `c` and gives a new list; the input is untouched. With `numeric=true` cells that are numbers (Latin or Persian digits) are compared numerically and numbers come before text, and with `desc=true` the order is reversed. The sort is stable: rows with equal values keep their original order in both directions.

```ghoghnoos
import gh.table

let rows: [[Str]] = [["ققنوس", "7"], ["آذر", "20"], ["بینا", "3"], ["مهر", "7"]]
print(sort_rows_by(rows, 1, true, false))
print(sort_rows_by(rows, 1, true, true))
print(sort_rows_by(rows, 0, false, false))
```

```text
[["بینا", "3"], ["ققنوس", "7"], ["مهر", "7"], ["آذر", "20"]]
[["آذر", "20"], ["ققنوس", "7"], ["مهر", "7"], ["بینا", "3"]]
[["آذر", "20"], ["بینا", "3"], ["ققنوس", "7"], ["مهر", "7"]]
```

- With `numeric=false` the comparison is by code point (like `sort_str`), so a Persian text column is not in local alphabetical order. You can feed the output straight into `render_table`.

## Reference 422 — Filtering, finding and unique column values in a table: `filter_rows`, `find_row`, `unique_col` in `gh.table`

`filter_rows(rows, c, needle)` gives the rows whose column-`c` cell contains `needle` as a substring. The search is Persian-aware: «علي» matches «علی» and «بينا» matches «بینا», and an empty `needle` returns every row. `find_row(rows, c, needle)` gives the number of the first row found, or `-1` if none. `unique_col(rows, c)` gives the unique values of the column in first-seen order (so it keeps the row order and does not sort).

```ghoghnoos
import gh.table

let rows: [[Str]] = [["ققنوس", "موتور", "7"], ["آذر", "زبان", "20"], ["بینا", "مولد", "7"], ["علي", "مولد", "3"]]
print(filter_rows(rows, 1, "مولد"))
print(filter_rows(rows, 0, "علی"))
print(find_row(rows, 0, "بينا"))
print(find_row(rows, 2, "99"))
print(unique_col(rows, 1))
print(unique_col(rows, 2))
```

```text
[["بینا", "مولد", "7"], ["علي", "مولد", "3"]]
[["علي", "مولد", "3"]]
2
-1
["موتور", "زبان", "مولد"]
["7", "20", "3"]
```

- You can feed the output of `filter_rows` and `unique_col` straight into `render_table` or `sort_rows_by`. `unique_col` compares the raw text (not Persian folding); if you want two spellings of one name to count as one, fold them first with `fa_normalize`.

## Reference 423 — Column name, all-column search and distinct rows: `col_index`, `filter_rows_all`, `distinct_rows` in `gh.table`

`col_index(head, name)` gives the number of the column whose header is `name`, or `-1` if none; the comparison is Persian-aware. `filter_rows_all(rows, needle)` gives the rows in which `needle` appears in at least one of their cells. `distinct_rows(rows)` drops fully duplicated rows and keeps first-seen order.

```ghoghnoos
import gh.table

let head = ["نام", "بخش", "امتیاز"]
let rows: [[Str]] = [["ققنوس", "موتور", "7"], ["آذر", "زبان", "20"], ["بینا", "مولد", "7"], ["آذر", "زبان", "20"]]
print(col_index(head, "امتیاز"))
print(col_index(head, "بخش"))
print(col_index(head, "نبود"))
print(filter_rows_all(rows, "زبان"))
print(distinct_rows(rows))
```

```text
2
1
-1
[["آذر", "زبان", "20"], ["آذر", "زبان", "20"]]
[["ققنوس", "موتور", "7"], ["آذر", "زبان", "20"], ["بینا", "مولد", "7"]]
```

- With the number that `col_index` gives you can pass the same column to `filter_rows`, `find_row`, `sort_rows_by` or `unique_col`.
- `distinct_rows` counts two rows as one only when their length and every cell are exactly equal; column order matters, so `["الف", "ب"]` and `["ب", "الف"]` are two separate rows.

## Reference 424 — Counting, grouping and summing a column: `count_rows`, `group_count`, `col_sum` in `gh.table`

`count_rows(rows, c, needle)` counts the rows whose column-`c` cell contains `needle` (a substring, Persian-aware like `filter_rows`). `group_count(rows, c)` gives each unique value of the column with its count as `[value, count]`, in first-seen order. `col_sum(rows, c)` sums the numeric cells of the column; an invalid cell (empty, dash, text) counts as zero.

```ghoghnoos
import gh.table

let rows: [[Str]] = [["ققنوس", "موتور", "7"], ["آذر", "زبان", "20"], ["بینا", "مولد", "7"], ["آذر", "زبان", "20"]]
print(count_rows(rows, 1, "زبان"))
print(count_rows(rows, 0, "آذر"))
print(group_count(rows, 1))
print(col_sum(rows, 2))
let nums: [[Str]] = [["a", "5"], ["b", "-"], ["c", "۱۲"], ["d", "متن"]]
print(col_sum(nums, 1))
```

```text
2
2
[["موتور", "1"], ["زبان", "2"], ["مولد", "1"]]
54
17
```

- `count_rows` counts with the same comparison as `filter_rows`, so its count equals `len(filter_rows(...))`.
- `group_count` checks value equality exactly (like `unique_col`) and gives the count as text so the rows are all of type `Str`.
- `col_sum` accepts Persian and Latin digits alike; empty and non-numeric cells are ignored.

## Reference 425 — Minimum, maximum and average of a column: `col_min`, `col_max`, `col_avg` in `gh.table`

`col_min(rows, c)` and `col_max(rows, c)` give the text of the smallest and largest numeric cell of column `c` exactly as it appears in the table; `col_avg(rows, c, places)` gives the exact average of the numeric cells of the column with at most `places` decimal digits, as text. The arithmetic uses exact decimal numbers, not floating point. Empty, dash and text cells are ignored in all three; a column with no numeric cell gives `""`.

```ghoghnoos
import gh.table

let rows: [[Str]] = [["الف", "7"], ["ب", "20"], ["پ", "-"], ["ت", "۱۲٫۵"], ["ث", "8"]]
print(col_min(rows, 1))
print(col_max(rows, 1))
print(col_avg(rows, 1, 2))
let words: [[Str]] = [["x", "متن"], ["y", "-"]]
print("کمینه: " + col_min(words, 1) + "|")
print("میانگین: " + col_avg(words, 1, 1) + "|")
```

```text
7
20
11.88
کمینه: |
میانگین: |
```

- `col_min` and `col_max` return the cell text itself (with Persian digits if the cell is Persian), so they serve unchanged for display in the same table.
- `col_avg` accepts Persian and Latin digits, the `٫` decimal separator and thousands separators, and does not write trailing decimal zeros; a negative `places` counts as zero.
- If a column has no numeric cell, all three give `""` so the programmer need not open an `Option`.

## Reference 426 — Median and numeric filtering of a column: `col_median`, `filter_rows_gt`, `filter_rows_lt` in `gh.table`

`col_median(rows, c, places)` gives the exact median of the numeric cells of column `c` as text: for an odd count the middle cell itself, for an even count the average of the two middle cells with at most `places` decimal digits. `filter_rows_gt(rows, c, n)` and `filter_rows_lt(rows, c, n)` give the rows whose numeric cell of column `c` is greater (or less) than `n`; the original row order is kept and empty, dash and text cells do not appear in the result.

```ghoghnoos
import gh.table

let rows: [[Str]] = [["الف", "7"], ["ب", "20"], ["پ", "۱۲٫۵"], ["ت", "-"], ["ث", "8"]]
print(col_median(rows, 1, 2))
for r in filter_rows_gt(rows, 1, 8):
    print(r[0])
for r in filter_rows_lt(rows, 1, 8):
    print(r[0])
```

```text
10.25
ب
پ
الف
```

- Comparison and sorting use the exact decimal numbers of `gh.numeric`, not truncation to integers; so «۱۲٫۵» sits correctly between «۸» and «۲۰».
- A column with no numeric cell gives `""` for `col_median` and an empty list for the two filters.
- `filter_rows_gt`/`filter_rows_lt` are strict: `n` must be an integer and the cell must pass `looks_number`.

## Reference 426 — Range, decimal sorting and numeric count of a column: `filter_rows_between`, `sort_rows_by_num`, `col_count_numeric` in `gh.table`

`filter_rows_between(rows, c, lo, hi)` gives the rows whose numeric cell of column `c` lies between `lo` and `hi` (both ends included). `sort_rows_by_num(rows, c, desc)` sorts the rows by the exact decimal value of column `c` — unlike `sort_rows_by`, which reads only integers — and empty, dash and text cells stay at the end in both directions. `col_count_numeric(rows, c)` gives the count of numeric cells of column `c`.

```ghoghnoos
import gh.table

let rows: [[Str]] = [["الف", "7"], ["ب", "20"], ["پ", "۱۲٫۵"], ["ت", "-"], ["ث", "5.5"]]
print(col_count_numeric(rows, 1))
for r in filter_rows_between(rows, 1, 6, 13):
    print(r[0])
for r in sort_rows_by_num(rows, 1, false):
    print(r[0])
for r in sort_rows_by_num(rows, 1, true):
    print(r[0])
```

```text
4
الف
پ
ث
الف
پ
ب
ت
ب
پ
الف
ث
ت
```

- In the sample, the range 6 to 13 takes only «۷» and «۱۲٫۵» (الف and پ); «۵٫۵» is below the range and «۲۰» above it.
- `filter_rows_between` with `lo` greater than `hi` gives an empty list and keeps the original row order.
- `sort_rows_by_num` is stable: rows with equal values keep their original order.
- All three functions read Persian and Latin digits, the `٫`/`.` decimal separator and thousands separators the same way.

## Reference 427 — Proxy support in `gh.web`: `https_proxy`, `all_proxy`, `socks5://` and `web_proxy_force`

`gh.web` sends `http://` and `https://` addresses through the system proxy. The proxy is read from the `https_proxy` variable and, if absent, from `all_proxy`; the `no_proxy` list and local addresses (`localhost`, `127.*`, `::1`) never go through the proxy.

- `http://host:port` — a `CONNECT` request tells the proxy which name and port to connect to.
- `socks5://host:port` (and the short form `socks://`, default port 1080) — the SOCKS5 handshake: first the "no password" method is proposed and then `CONNECT` is sent with the "domain name" type; that is, the site name is resolved on the proxy side, so no local lookup is needed for a blocked name.
- In both cases TLS and all certificate checks are end-to-end with the site itself and the proxy only sees the name and the data size.
- `web_proxy_force` (a global string, default `""`) — when set, all non-local names go through that same proxy and the environment variables are ignored; for a program that wants to try its own local proxy (for example Tor on `socks5://127.0.0.1:9050`) after the direct path fails.
- On the non-blocking path (`web_begin` and the `web_done` steps) the SOCKS5 handshake is non-blocking too: `web_begin` returns at once and the proxy response is read in the later steps, so the program window does not stall while going through the proxy. The direct connection also waits at most 4 seconds at the start, so an address that does not answer cannot hold the window for long.

## Reference 428 — `Content-Encoding: deflate` in `gh.web`

`gh.web` sends `Accept-Encoding: gzip, deflate` in the request header. If the answer comes with `Content-Encoding: deflate` (or `x-deflate`), the body is decompressed before returning:

- First the zlib stream (RFC 1950, with a two-byte header and a trailing Adler-32) is tried; if it does not open, the raw DEFLATE stream (RFC 1951) is tried, because some servers send it without the zlib wrapper.
- The body size cap (`web_max_body`) applies to the decompressed body.
- If neither opens, `web_decode_body` returns the empty string and `web_error()` gives the message "broken deflate answer".
- `gzip` and `x-gzip` open as before, and `identity` or an empty header returns the body untouched; any other encoding is rejected with "content-encoding not supported".

```ghoghnoos
import gh.web
import gh.deflate

let text = "سلام ققنوس — متن آزمایشی برای deflate"
let h = "HTTP/1.1 200 OK\r\nContent-Encoding: deflate\r\n"
let z = zlib_compress(text, 6)
print(web_decode_body(z, h) == text)
let raw = bytes_from(deflate_compress_bytes(text, 6))
print(web_decode_body(raw, h) == text)
print(web_decode_body("x", "HTTP/1.1 200 OK\r\nContent-Encoding: br\r\n") == "")
print(web_error())
print(web_decode_body(text, "") == text)
```

```text
true
true
true
content-encoding not supported: br
true
```

## Reference 429 — Several `Content-Encoding` layers in `gh.web`

If the server has stacked several encodings one after another (like `Content-Encoding: deflate, gzip`), the body is unwrapped from the last encoding to the first; that is, the reverse of the order in which the sender stacked the layers. Whitespace around each name and the value `identity` are ignored.

- If one of the layers is unknown, `web_decode_body` rejects with "content-encoding not supported: <name>".
- If unwrapping one layer fails, the message "broken gzip answer" or "broken deflate answer" comes.
- The `web_max_body` cap applies after each layer, so an intermediate body larger than the cap is not accepted either.

```ghoghnoos
import gh.web
import gh.deflate

let text = "ققنوس — دو لایه"
let inner = zlib_compress(text, 6)
let outer = gzip(inner, 6)
let h = "HTTP/1.1 200 OK\r\nContent-Encoding: deflate, gzip\r\n"
print(web_decode_body(outer, h) == text)
print(web_decode_body(outer, "HTTP/1.1 200 OK\r\nContent-Encoding: gzip, deflate\r\n") == "")
print(web_error())
```

```text
true
true
broken deflate answer
```

## Reference 430 — Reading web markup in `gh.web`: tag name, attribute value and text

Four new functions in `gh.web` make the work of building a browser, a tag cleaner or any tool that deals with web markup simpler:

- `tag_name(tag)` — gives the name of a start or end tag in lowercase; `""` if the string is not a tag.
- `tag_attr(tag, name)` — gives the value of one attribute without quotes and with entities decoded; attribute names are case-insensitive. A missing or valueless attribute is `""`.
- `markup_strip_tags(s)` — removes the tags from a piece of web markup and leaves the entities untouched.
- `markup_text(s)` — the plain text of a piece of web markup: tags removed and entities decoded.

```ghoghnoos
import gh.web

let t = "<a class=\"nav-link\" href=\"/docs?a=1&amp;b=2\">Docs</a>"
print(tag_name(t))
print(tag_attr(t, "HREF"))
print(tag_attr(t, "title") == "")
print(markup_strip_tags(t))
print(markup_text("<p>A &lt; B &amp; C</p>"))
```

```text
a
/docs?a=1&b=2
true
Docs
A < B & C
```

## Reference 431 — Reading tags and stylesheets in `gh.web`: attribute list, document tags and stylesheet declarations

Six new functions in `gh.web` simplify the work of a browser engine and tag cleaners:

- `tag_attrs(tag)` — gives the attribute names of a start tag in written order and in lowercase.
- `markup_tags(s)` — gives all tags of a document in order; comments and declarations (`<!-- -->`, `<!...>`, `<?...>`) are skipped, and a `>` inside a quoted tag value does not close the tag.
- `tag_is_void(tag)` — whether the tag is a void element with no end tag (`br`, `img`, `input`, `meta`, `link`, ...).
- `sabk_strip_comments(s)` — removes the `/* ... */` comments of a stylesheet or declaration.
- `sabk_value(decl, prop)` — the value of one property in a declaration list such as `color: red; margin: 0`; the property name is case-insensitive, the last declaration wins, and `;` inside parentheses or quotes does not break.
- `sabk_selector_split(sel)` — splits the selector list at top-level commas and gives each part trimmed; a comma inside parentheses or quotes does not break.

```ghoghnoos
import gh.web

let t = "<a class=\"nav-link\" href=\"/docs\" data-x>Docs</a>"
print(tag_attrs(t).join(","))
print(markup_tags("<p title=\"a>b\"><!-- <i> --><img src=x></p>").join("|"))
print(tag_is_void("<br>"))
print(sabk_strip_comments("a { /* x */ color: red }"))
print(sabk_value("color: red; margin: 0; COLOR: blue", "Color"))
print(sabk_selector_split("a, .b:not(.c, .d), [title=\"x,y\"]").join("|"))
```

```text
class,href,data-x
<p title="a>b">|<img src=x>|</p>
true
a {  color: red }
blue
a|.b:not(.c, .d)|[title="x,y"]
```

## Reference 432 — Parsing style declarations, blocks and the end of a tag in `gh.web`

Three new functions in `gh.web` make the layout engine and browser more complete:

- `sabk_decls(decl)` — splits a declaration list such as `color: red; margin: 0` into `[name, value]` pairs; the name is lowercase, the value is trimmed, and `;` inside parentheses or quotes does not break.
- `sabk_blocks(s)` — gives the raw text inside each `<style>` element of the document, in order.
- `tag_end(s, start)` — the index right after the end tag matching the start tag at `start`; a void element ends at its own `>`, tags of the same name nest with a counter, and without a match it gives `-1`.

```ghoghnoos
import gh.web

for p in sabk_decls("color: red; margin: 0 4px; --x: url(a;b)"):
    print(p[0] + "=" + p[1])
print(sabk_blocks("<style>a{color:red}</style><p>x</p><style>b{}</style>").join("|"))
let s = "<div><div>in</div>out</div>tail"
print(substr(s, 0, tag_end(s, 0)))
print(tag_end("<br>after", 0))
```

```text
color=red
margin=0 4px
--x=url(a;b)
a{color:red}|b{}
<div><div>in</div>out</div>
4
```

## Reference 433 — Style rules, addresses, title and attribute values in `gh.web`

Four new functions in `gh.web` make the browser engine more complete:

- `markup_title(s)` — the text of the first `<title>` element of the document, trimmed and with entities decoded; `""` if absent.
- `markup_attr_values(s, name)` — the value of one attribute from every tag of the document that has it, in document order and decoded.
- `sabk_rules(sheet)` — the top-level rules of the stylesheet as `[selector, body]` pairs; comments are removed, braces inside quotes are not counted, and a rule without a selector is skipped.
- `sabk_urls(sheet)` — the addresses written in the stylesheet's `url(...)`, unquoted and in order.

```ghoghnoos
import gh.web

let doc = "<html><head><title> A &amp; B </title></head><body><a href=\"/x\">x</a><img src=\"y.png\"><a href=\"z\">z</a></body></html>"
print(markup_title(doc))
print(markup_attr_values(doc, "href").join("|"))
let sh = "/* c */ .a, .b { color: red; } .d { x: url(data:image/png;base64,AA) }"
for r in sabk_rules(sh):
    print(r[0] + " => " + r[1])
print(sabk_urls(sh).join("|"))
```

```text
A & B
/x|z
.a, .b => color: red;
.d => x: url(data:image/png;base64,AA)
data:image/png;base64,AA
```

## Reference 434 — @media conditions and stylesheet custom properties in `gh.web`

Two new functions in `gh.web` make the browser engine more complete:

- `sabk_media(sheet)` — the top-level `@media` conditions in the stylesheet, in document order and trimmed; a nested block is skipped as a whole.
- `sabk_var_defs(sheet)` — the custom property declarations (`--name: value`) across all rules, as `[name, value]` pairs in document order.

```ghoghnoos
import gh.web

let sh = "@media (width <= 600px) { .a { color: red } } @media print { .b { --pad: 4px; --gap: 2px } } .c { --pad: 8px; color: blue }"
print(sabk_media(sh).join("|"))
for v in sabk_var_defs(sh):
    print(v[0] + "=" + v[1])
```

```text
(width <= 600px)|print
--pad=4px
--gap=2px
--pad=8px
```

## Reference 435 — Selector weight and document links in `gh.web`

Two new functions in `gh.web` make the browser engine more complete:

- `sabk_specificity(sel)` — gives the weight of a simple selector as `h*10000 + c*100 + a`: `h` the count of identifiers, `c` the count of classes, attributes and pseudo-classes, `a` the count of element names and pseudo-elements. It serves to resolve conflicts between style rules.
- `markup_links(s)` — returns all links of the document as `[address, text]` pairs in document order; the text is decoded and tag-free, and links without an address are skipped.

```ghoghnoos
import gh.web

let page = "<p><a href=\"/a?x=1&amp;y=2\">A &amp; B</a> <a>no</a> <a href=\"/c\"><b>C</b></a></p>"
for l in markup_links(page):
    print(l[0] + " => " + l[1])
print(str(sabk_specificity("nav .menu > a:hover")) + " " + str(sabk_specificity("#main")))
```

```text
/a?x=1&y=2 => A & B
/c => C
202 10000
```

## Reference 436 — Converting style lengths with `sabk_px`

`sabk_px(v, base)` returns a style length as integer pixels and gives `-1` for non-length values (like `auto` or the empty string). Units: `px` and a unitless number, `em` and `rem` (16 pixels each), `%` and `vw` and `vh` and `vmin` and `vmax` (a percentage of `base`, the size of the frame or window) and `pt` (four thirds of a pixel). Decimal numbers are supported too.

```ghoghnoos
import gh.web

print(str(sabk_px("24px", 1000)) + " " + str(sabk_px("1.5em", 1000)) + " " + str(sabk_px("50%", 800)) + " " + str(sabk_px("auto", 1000)) + " " + str(sabk_px("12pt", 1000)))
```

```text
24 24 400 -1 16
```

## Reference 437 — Evaluating a media condition with `sabk_media_match` and `sabk_media_breakpoint`

`sabk_media_match(cond, width)` says whether the condition of an `@media` block holds at the given window width (pixels). Comma-separated alternatives are equivalent (if one holds the result is true). `print` and `speech` and features this evaluator does not know (`prefers-color-scheme`, `prefers-reduced-motion`, `hover`, `pointer`, `orientation`, `forced-colors`) give false. Width units are `px`, a unitless number and `em`/`rem` (16 pixels); `min-width` and `max-width` include both ends, and the range forms `width >= N`, `width < N` and `width = N` are read too.

`sabk_media_breakpoint(cond)` gives the first width named in the condition in pixels (the same units), and `0` when the condition names no width.

```ghoghnoos
import gh.web

print(str(sabk_media_match("(max-width: 48em)", 600)) + " " + str(sabk_media_match("(max-width: 48em)", 900)) + " " + str(sabk_media_match("screen and (min-width: 768px)", 800)) + " " + str(sabk_media_match("print", 800)) + " " + str(sabk_media_match("(width >= 1000px), (max-width: 500px)", 400)))
print(str(sabk_media_breakpoint("screen and (min-width: 768px)")) + " " + str(sabk_media_breakpoint("(max-width: 48em)")) + " " + str(sabk_media_breakpoint("(width < 600px)")) + " " + str(sabk_media_breakpoint("screen")))
```

```text
true false true false true
768 768 600 0
```

## Reference 438 — Tag class and pseudo-selector argument with `markup_has_class` and `sabk_pseudo_arg`

`markup_has_class(tag, name)` says whether the given start tag has a class token equal to `name`. Classes are separated by space, tab and newline, and the comparison is exact (case matters).

`sabk_pseudo_arg(sel, name)` returns the text written inside `:name(...)` in the selector, with leading and trailing whitespace removed. The colon must be at top level (not inside quotes, brackets or another parenthesis). If that pseudo-class is absent, has no parentheses, or its parentheses are unclosed, the result is empty.

```ghoghnoos
import gh.web

let t = "<span class=\"DataMarquee__stat_value__UlEd0y big\" id=\"x\">"
print(str(markup_has_class(t, "DataMarquee__stat_value__UlEd0y")) + " " + str(markup_has_class(t, "big")) + " " + str(markup_has_class(t, "datamarquee")) + " " + str(markup_has_class("<a href=#>x</a>", "big")))
print(sabk_pseudo_arg("li.item:nth-child(2n+1) > a", "nth-child") + "|" + sabk_pseudo_arg("div:not(:is(.a, .b)) span", "not") + "|" + sabk_pseudo_arg("a[href=\":hover(x)\"]:where(.m, .n)", "where") + "|" + sabk_pseudo_arg("p:first-child", "nth-child") + "|" + sabk_pseudo_arg("p:nth-child(3n", "nth-child") + "|")
```

```text
true true false false
2n+1|:is(.a, .b)|.m, .n|||
```

## Reference 439 — Compound selector, an+b evaluation and tag attribute with `sabk_sel_compounds`, `sabk_sel_combinators`, `sabk_nth_match` and `tag_has_attr`

`sabk_sel_compounds(sel)` breaks a compound selector into its simple parts and `sabk_sel_combinators(sel)` gives the link between them: `>` child, `+` immediate sibling, `~` next sibling and `" "` descendant. Brackets, parentheses and quotes do not break; so a `>` inside `[title="x > y"]` or a `+` inside `:not(.a, .b)` does not count as a link. The link count is one less than the part count.

`sabk_nth_match(expr, pos)` says whether the one-based position `pos` matches an `an+b` form. `expr` can be `odd`, `even`, an integer, or forms like `2n+1`, `-n+3`, `3n` and ` n - 2 ` (whitespace is ignored). An invalid expression or a position below 1 gives false.

`tag_has_attr(tag, name)` says whether the start tag has an attribute of that name; the name is case-insensitive.

```ghoghnoos
import gh.web

print(sabk_sel_compounds("ul.nav > li + li a").join("|"))
let cs = sabk_sel_combinators("ul.nav > li + li a")
var cs2 = ""
for c in cs:
    cs2 = cs2 + "[" + c + "]"
print(cs2)
print(sabk_sel_compounds("div:not(.a, .b) ~ p[title=\"x > y\"] span").join("|"))
let cs3 = sabk_sel_combinators("div:not(.a, .b) ~ p[title=\"x > y\"] span")
var cs4 = ""
for c in cs3:
    cs4 = cs4 + "[" + c + "]"
print(cs4)
print(str(sabk_nth_match("2n+1", 3)) + " " + str(sabk_nth_match("2n+1", 4)) + " " + str(sabk_nth_match("odd", 5)) + " " + str(sabk_nth_match("even", 5)) + " " + str(sabk_nth_match("-n+3", 2)) + " " + str(sabk_nth_match("-n+3", 4)) + " " + str(sabk_nth_match("3", 3)) + " " + str(sabk_nth_match(" n - 2 ", 5)) + " " + str(sabk_nth_match("2n1", 3)) + " " + str(sabk_nth_match("2n+1", 0)))
print(str(tag_has_attr("<input type=\"checkbox\" disabled>", "DISABLED")) + " " + str(tag_has_attr("<input type=\"checkbox\" disabled>", "checked")) + " " + str(tag_has_attr("<a href=#>x</a>", "href")))
```

```text
ul.nav|li|li|a
[>][+][ ]
div:not(.a, .b)|p[title="x > y"]|span
[~][ ]
true false true false true false true true false false
true false true
```

## Reference 440 — Box shorthand, color and relative address with `sabk_box4`, `sabk_color` and `sabk_url_join`

`sabk_box4(v)` expands the one-to-four value box shorthand (as in `margin` and `padding`) into four values `[top, right, bottom, left]`: one value for all four sides, two values top/bottom and right/left, three values top and right/left and bottom, four values in order. Parentheses and quotes stay together; zero values or more than four give an empty result.

`sabk_color(v)` reads the color into `[r, g, b, a]` in the range 0 to 255: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`/`rgba()` (with percentages or numbers and with comma or space separators), `hsl()`/`hsla()` (degrees, `grad`, `turn`, `rad`), `transparent` and common color names. An unreadable value gives an empty result.

`sabk_url_join(base, rel)` resolves the relative address `rel` against the absolute address `base`: an address with its own scheme stays untouched, `//host/...` takes the base scheme, `/path`, `?query`, `#frag` and relative paths with `.` and `..` are resolved correctly.

```ghoghnoos
import gh.web

fn csv(xs: [Int]) -> Str:
    var o = ""
    var i = 0
    while i < len(xs):
        if i > 0:
            o = o + ","
        o = o + str(xs[i])
        i += 1
    return o

print(sabk_box4("10px").join(" "))
print(sabk_box4("10px 20px").join(" "))
print(sabk_box4("1px 2px 3px").join(" "))
print(sabk_box4("calc(10px + 2px) 4px 0 auto").join(" "))
print(sabk_box4("a b c d e").join(" ") + "|")
print(csv(sabk_color("#f0a")))
print(csv(sabk_color("#336699")))
print(csv(sabk_color("#11223380")))
print(csv(sabk_color("rgb(255, 128, 0)")))
print(csv(sabk_color("rgba(10 20 30 / 50%)")))
print(csv(sabk_color("hsl(120, 100%, 50%)")))
print(csv(sabk_color("tomato")))
print(csv(sabk_color("transparent")))
print(str(len(sabk_color("nope"))))
print(sabk_url_join("https://example.com/a/b/c.html?x=1#f", "d.png"))
print(sabk_url_join("https://example.com/a/b/c.html", "../img/x.png?v=2"))
print(sabk_url_join("https://example.com/a/b/", "/root"))
print(sabk_url_join("https://example.com/a/b?q=1", "?z=2"))
print(sabk_url_join("https://example.com/a/b?q=1#f", "#top"))
print(sabk_url_join("https://example.com/a/b", "//cdn.x.org/y.js"))
print(sabk_url_join("https://example.com/a/b", "http://other/x"))
print(sabk_url_join("https://example.com/a/b/c", "././d/../e"))
```

```text
10px 10px 10px 10px
10px 20px 10px 20px
1px 2px 3px 2px
calc(10px + 2px) 4px 0 auto
|
255,0,170,255
51,102,153,255
17,34,51,128
255,128,0,255
10,20,30,128
0,255,0,255
255,99,71,255
0,0,0,0
0
https://example.com/a/b/d.png
https://example.com/a/img/x.png?v=2
https://example.com/root
https://example.com/a/b?z=2
https://example.com/a/b?q=1#top
https://cdn.x.org/y.js
http://other/x
https://example.com/a/b/e
```

## Reference 441 — Choosing a font from the page family list with `sabk_font_style` and `sabk_font_used`

`sabk_font_style(families, weight)` walks the page's font family list from left to right and takes the first family installed on this computer to a font handle (numeric, 3 and up) that has the requested weight (0 regular, 1 bold), and connects generic families (`sans-serif`, `serif`, `monospace`, `Arial`, `Times New Roman` and the like) to their installed equivalents. If no family from the list is found the result is −1; a list holding only an unknown name gives −1.

`sabk_font_used(style)` gives the name of the font chosen for that handle; for base styles (0 to 2) and an invalid handle it returns the empty string.

```ghoghnoos
import gh.web

let a = sabk_font_style("NoSuchFamily, sans-serif", 0)
print(str(a >= 3))
print(str(len(sabk_font_used(a)) > 0))
let b = sabk_font_style("NoSuchFamily, DejaVu Sans", 1)
print(str(b >= 3))
let c = sabk_font_style("NoSuchFamily", 0)
print(str(c))
print(sabk_font_used(c) + "|")
print(sabk_font_used(0) + "|")
let d = sabk_font_style("NoSuchFamily, sans-serif", 0)
print(str(d == a))
```

```text
true
true
true
-1
|
|
true
```

## Reference 442 — Forms, percent decoding, response headers and file types in `gh.http_server`

`http_url_decode(s)` turns each `%XX` back into its byte and leaves the rest untouched; `http_form_decode(s)` is the same except that `+` becomes a space. `http_form_param(req, key)` gives the value of the form body parameter `application/x-www-form-urlencoded` with the given name (both decoded), or `""` if absent. `http_file_type(path)` gives the content type of a file from its extension (an unknown extension is `application/octet-stream`). `http_respond_with(conn, status, content_type, headers, body)` is like `http_respond` but also sends extra headers (each `"Name: value"`, such as `Set-Cookie` or `Cache-Control`) before `Content-Length`.

```ghoghnoos
import gh.http_server

print(http_url_decode("a%20b%2Fc"))
print(http_form_decode("salam+donya%21"))
let req = HttpReq(method: "POST", target: "/demo", path: "/demo", query: "", headers: ["Content-Type: application/x-www-form-urlencoded"], body: "user=ali&note=salam+donya")
print(http_form_param(req, "note"))
print(http_form_param(req, "user"), http_form_param(req, "none") == "")
print(http_file_type("/a/learn.fa.htm"))
print(http_file_type("x.bin"))
```

```text
a b/c
salam donya!
salam donya
ali true
text/html; charset=utf-8
application/octet-stream
```

- For query parameters still call `http_query_param` and `http_query_pairs`; these functions read only the form body.
- For a simple answer without extra headers `http_respond` is shorter; to serve a static file take the type with `http_file_type`.

## Reference 443 — Password hashing and verification with bcrypt in `gh.bcrypt`

`bcrypt_verify(password, hash)` checks a `$2a$CC$...` hash (CC the cost, 04 to 31) against a password and gives `true` or `false`; an unreadable or short hash gives `false`. `bcrypt_hash(password, cost, salt22)` builds a fresh hash of the shape `$2a$CC$<salt><29 chars>` with the given cost and a 22-character salt (the `./A-Za-z0-9` alphabet, like the salt inside a hash).

```ghoghnoos
import gh.bcrypt

print(bcrypt_verify("salam123", "$2a$04$VNuiIMkLawuU7gDXx8UjWu5d6ln0cQtBpS/osq6xmebNDWBBJ8oYW"))
print(bcrypt_verify("wrong", "$2a$04$VNuiIMkLawuU7gDXx8UjWu5d6ln0cQtBpS/osq6xmebNDWBBJ8oYW"))
print(bcrypt_hash("salam123", 4, "DCq7YPn5Rq63x1Lad4cll."))
print(bcrypt_hash("password", 6, "DCq7YPn5Rq63x1Lad4cll."))
```

```text
true
false
$2a$04$DCq7YPn5Rq63x1Lad4cll.yeCjos40em/9rfqiieTGx9JbWFScPQe
$2a$06$DCq7YPn5Rq63x1Lad4cll.kD3zZ845LsvMekyowTQk2VNmbDdQsWO
```

- The blowfish tables inside the module are built from the hex digits of the fractional part of π and need no setup; each time `bcrypt_verify` or `bcrypt_hash` is called the tables are expanded anew.
- A higher cost is slower: cost 10 takes about a second for one login; use 4 or 6 for quick tests.

## Reference 444 — One-time TOTP codes in `gh.totp`

`totp_code(secret, at_ms)` builds the 6-digit code of a time (milliseconds) from a base32 secret (30-second step, HMAC-SHA-1). `totp_verify(secret, token, at_ms)` checks the code one step back and forward and gives `true`/`false`; an incomplete or non-digit code is false. `totp_new_secret()` returns a fresh 20-byte secret as base32 (32 characters).

```ghoghnoos
import gh.totp

let sec = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"
print(totp_code(sec, 59000))
print(totp_code(sec, 1111111109000))
print(totp_verify(sec, "081804", 1111111109000))
print(totp_verify(sec, "081804", 1111111129000))
print(totp_verify(sec, "081804", 1111111199000))
```

```text
287082
081804
true
true
false
```

## Reference 445 — Child processes for a multi-connection server: `proc_fork` and `proc_reap`

`proc_fork()` creates a child process: in the parent it returns the child's id (a positive number), in the child itself 0, and −1 if creation fails. The child carries the image of the same program and variables at the moment of the fork, and any change it makes does not reach the parent. `proc_reap()` collects a finished child without waiting: it gives its id, or 0 if no child has finished yet; so that finished processes do not stay zombies it is called in the server after each connection (and in the accept loop). The number 57 for the `fork` system call and 61 for `wait4` was taken from this machine's syscall header.

```ghoghnoos
let pid = proc_fork()
if pid == 0:
    exit(7)
print(pid > 0)
var got = 0
var tries = 0
while got == 0 and tries < 200:
    got = proc_reap()
    if got == 0:
        sleep_ms(5)
    tries = tries + 1
print(got == pid)
print(proc_reap() == 0)
```

```text
true
true
true
```

- The server pattern: after `tcp_accept`, call `proc_fork()`; if the result is 0, answer the request in the child and `exit(0)`, and in the parent close the connection and collect finished children with `proc_reap()`.
- On a fork, parent and child both hold the sockets' descriptors; the parent must close the connection socket so that, when the child closes it after answering, the connection closes completely.

- To check TOTP codes in your program, take the time from `time_ms()` and pass it to `totp_verify`.
- Keep the secret somewhere safe and use `totp_new_secret()` to build a fresh secret when setting up two-step sign-in.

## Reference 446 — Content type, extension and document shell in `gh.http_server`

`http_safhe_type()` gives the content type of a web page and `http_safhe_ext()` its file extension; `http_sabk_type()` and `http_sabk_ext()` give the same two for a stylesheet. `http_sanad_baz(zaban, jahat, sar)` builds the opening of a document (doctype, root with language and direction, opening head and body) with head text, and `http_sanad_bast()` is its end. With these the program code takes the template name and file extension from the library itself.

```ghoghnoos
import gh.http_server

print(http_safhe_type())
print(http_sabk_ext())
print(http_sanad_baz("fa", "rtl", "<title>خانه</title>") + "<p>متن</p>" + http_sanad_bast())
```

```text
text/html; charset=utf-8
css
<!doctype html><html lang="fa" dir="rtl"><head><title>خانه</title></head><body><p>متن</p></body></html>
```

- To serve static files still call `http_file_type(path)`; these are for the place where the program builds the answer itself or builds the file address with the right extension.

## Reference 447 — Response security headers, visitor address and Origin host in `gh.http_server`

`http_security_headers(frame_self)` gives the default list of security headers: `X-Content-Type-Options`, `Referrer-Policy`, `X-DNS-Prefetch-Control`, `Permissions-Policy`, `Cross-Origin-Opener-Policy`, `Strict-Transport-Security`, `Content-Security-Policy` and `X-Frame-Options`. `http_respond`, `http_respond_with` and `http_redirect` add these headers to every response automatically, and any header of the same name the response itself carries outranks the default; if the response gives `X-Frame-Options: SAMEORIGIN`, the frame policy becomes `'self'` too. `http_client_ip(req)` reads the visitor's real address from behind the local proxy: first `cf-connecting-ip` and, if absent, the first part of `x-forwarded-for`; `http_ip_valid(s)` checks whether an address string is valid. `http_origin_host(origin)` gives the host name of the `Origin` header in lowercase with its port, and returns empty for `null`. The codes `414` and `308` also got text in `http_status_text`.

```ghoghnoos
import gh.http_server

let hs = http_security_headers(false)
print(len(hs))
print(hs[0])
print(hs[6].split(":")[0])
print(hs[7])
print(http_origin_host("https://www.Example.com:8443/x"))
print(http_origin_host("null") == "")
print(http_ip_valid("203.0.113.7"), http_ip_valid("a b"))
print(http_status_text(414), http_status_text(308))
```

```text
8
X-Content-Type-Options: nosniff
Content-Security-Policy
X-Frame-Options: DENY
www.example.com:8443
true
true false
URI Too Long Permanent Redirect
```

- To allow framing from the site itself (the 3D editor), pass the `X-Frame-Options: SAMEORIGIN` header in the header list of `http_respond_with`.
- To avoid a repeated header in responses that carry their own security header you need do nothing; the merge happens inside the same three response functions.

---

## Reference 448 — The forwarder: sending requests to the back-end server in `gh.http_server`

Three functions for building an edge server: the edge takes the visitor's request, sends it to the back-end server and passes its answer back.

`http_forward_request(req, host, port, timeout_ms)` sends the `HttpReq` request with the same status line, the same headers and the same body to `host:port`. A `Connection: close` header always replaces the request's own `Connection` so that the end of the answer is clear from the closed connection; if the request has no `Host` header, one is built from `host` and `port` themselves (port 80 stays portless). The raw forwarded answer (status line + headers + body) is returned, and if the forward did not arrive or closed before answering, the empty string is given so the edge can answer itself. Answers longer than 128 megabytes are cut.

`http_resp_code(raw)` gives the status code from the raw answer's status line (for `HTTP/1.1 200 OK` the number 200) and zero for an empty or malformed answer. `http_resp_body(raw)` gives the body: whatever came after the first blank line (the end of the headers); a bodyless answer gives the empty string. `http_resp_type(raw)` gives the content type from the same answer's `Content-Type` header in lowercase, or the empty string if absent. The status line and headers of the answer are in the same `raw`, and the edge can read or change them before passing it back to the visitor.

`http_forward_pass(conn, raw)` sends the same raw forwarded answer to the visitor untouched (cookies, redirects, body streams) and closes the connection; for paths the edge merely passes through. `http_read_max(conn, timeout_ms, max_body)` reads the request like `http_read` but you set the body cap yourself (the `http_read` default is 8 megabytes): a larger cap for upload paths and a smaller cap for writing paths.

```ghoghnoos
import gh.http_server

let req = HttpReq("GET", "/demo", "/demo", "", ["Host: پشتی"], "")
print(len(http_forward_request(req, "127.0.0.1", 1, 100)) == 0)
print(http_resp_code("HTTP/1.1 200 OK\r\nX: y\r\n\r\nsalam"))
print(http_resp_body("HTTP/1.1 200 OK\r\nX: y\r\n\r\nsalam"))
print(http_resp_code(""))
print(http_resp_body("HTTP/1.1 200 OK\r\n\r\n") == "")
print(http_resp_type("HTTP/1.1 200 OK\r\nContent-Type: Text/Plain\r\n\r\n"))
print(http_resp_type("HTTP/1.1 204 No Content\r\n\r\n") == "")
```

```text
true
200
salam
0
true
text/plain
true
```

The first line forwards to port 1, where nobody listens — so the empty string comes back and the edge knows the back end is out of reach. The next two lines read the code and body from the raw answer, and the last is two edge cases: an empty answer gives code zero and a bodyless answer an empty body. The final two lines check the content type in lowercase and its absence in a headerless answer.

## Reference 449 — Secrets: `Secret[T]`, wrapping, unwrapping and constant-time comparison

Wrap a value that must not leak out into any output, text or comparison without permission in `Secret[T]`. It has three functions:

- `secret(x)` wraps the value and gives `Secret[T]` (`T` is any type except `Unit`, `Dynamic` and `Secret` itself).
- `reveal(s)` is the only way to unwrap a secret and gives the same `T`.
- `secret_eq(a, b)` compares two secrets of the same type (`Secret[Str]`, `Secret[Bytes]`, `Secret[Char]` or `Secret[Int]`) in constant time: for a text secret it walks the longer length entirely byte by byte and accumulates the differences into one number; it has no early exit based on content, and only lengths decide the control branch.

Printing a secret, `str`, interpolation `\{...}`, conversion to `Dynamic`, arithmetic and comparison operators (`==`, `+`, `<`, ...), `len`, indexing and passing it to a function that wants an ordinary text or number are all compile errors; even when the secret is wrapped inside a list, map or struct field. `print` on a struct with a secret field also fails. At runtime `Secret[T]` has the same shape as `T`, so wrapping and unwrapping costs nothing. (Zeroing the secret's bytes when memory is freed is not implemented yet.)

```ghoghnoos
let k: Secret[Str] = secret("s3cr3t")
print(reveal(k))
print(secret_eq(k, secret("s3cr3t")))
print(secret_eq(k, secret("s3cr4t")))
let n: Secret[Int] = secret(42)
print(secret_eq(n, secret(42)))
```

```text
s3cr3t
true
false
true
```

Try the prohibitions yourself: `print(k)` says "cannot print a secret; open it only with reveal", `k == secret("s3cr3t")` says comparing with `==` leaks the secret and asks for `secret_eq`, and `len(k)` or passing `k` to a function with a `Str` parameter gives a type error.

---

## Reference 450 — Capability ceiling: `caps` in the main file

A `caps` line at the top of the main file declares the ceiling of the program's access: every builtin that reaches outside the program's own memory needs one of seven capabilities — `fs` (files: `read_file`, `write_file`, `exists`, `list_dir` and the like), `net` (`tcp_*`, `udp_*`, `http_*`, `dns_lookup`, `unix_connect`), `process` (`run_cmd`, `exec`, `exit`, `proc_fork`, `proc_reap`, `exit_code`), `env` (`env`, `home_dir`), `time` (`time_ms`, `time_us`, `sleep_ms`), `device` (`camera_*`, `clipboard_*`, `win_*`, `screen_w`, `screen_h`) and `unsafe` (every `unsafe` block and function).

The line `caps fs, net` opens only these two and makes any other builtin in the file itself and in imported modules a compile error: "capability «net» is not declared in this program's ceiling". Writing `caps` alone limits the program to the pure core, and a module that carries `caps` gives an error (the ceiling belongs only to the main file). A program with no `caps` line is as free as before; so this layer is optional and non-breaking for old code. An unknown name or a repeated capability is also a compile error.

To see what a file wants and what it declared: `ghoghnoos caps file.gh` prints the declared ceiling and the list of capabilities used. With `ghoghnoos build`, if the program has a `caps` line, a file named `<output>.caps` is emitted beside the binary with two lines `declared:` and `used:`; for a program without a `caps` line, the value `declared: *` means no limit.

```ghoghnoos
caps fs
print(exists("/"))
print(read_file("/no/such/file") == "")
```

```text
true
true
```

See the ceiling error like this: a file with `caps fs` that calls `tcp_connect` is rejected with the message "capability «net» is not declared in this program's ceiling"; and a program with `caps` alone and `read_file` stops with the message "capability «fs»...".

---

## Reference 451 — Tree lock: `gh.derakht`, a tree with capacity 10^51 points in 10^15 dimensions

`gh.derakht` is a virtual tree with no storage: its set of possible points is 10^51 — in each dimension a million roots, from each node six layers of ten thousand branches and from each branch a million leaves (10^36 leaves per dimension), and 10^15 dimensions (one quadrillion) in the chain. No node is stored in memory; the key of each node is built on the spot with keyed BLAKE3 hashing from its parent key and its own label. The seed of dimension 0 comes from the master seed, and the seed of each next dimension is built only from the opening key of the previous dimension; so opening dimension d without opening all previous dimensions is impossible.

The cosmic layer runs the same lock for eight kinds (`کهکشان`, `سیاره`, `موجود`, `درخت`, `برگ`, `ریشه`, `شاخه`, `سلول`) with an independent seed (`derakht_type_seed`) and separate dimensions: the first three kinds each have 10^12 dimensions and the other five each have 10^15 dimensions (together 5,003,000,000,000,000 dimensions). The counts are exact with `BigInt` from `gh.numeric` and have no 64-bit overflow: 2 trillion galaxies, 10^11 planets per galaxy, 2 billion creatures per planet, 37.2 trillion cells per creature, 3.04 trillion trees per planet, and in each tree 10^6 leaves, 10^7 roots and 10^5 branches. The exact total of cells is 14,880,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000 (1.488×10^46) and the total of all cosmic nodes is 14,886,748,800,608,400,000,000,000,000,020,000,000,000,000,000,000,000,000.

| Function | Task |
|---|---|
| `derakht_seed(نام)`, `derakht_type_seed(نام, نوع)` | the 32-byte seed of the master lock and the independent seed of each kind |
| `derakht_roots()`, `derakht_fan()`, `derakht_levels()`, `derakht_leafs()`, `derakht_dims()` | the tree constants: 1,000,000 roots, 10,000 branches per layer, 6 layers, 1,000,000 leaves, 10^15 dimensions; `derakht_dims_big()` gives the same dimension as `BigInt` |
| `derakht_root(دانه, r)`, `derakht_branch(کلید, i)` | the root key and the branch key from the parent key |
| `derakht_node_key(دانه, مسیر)` | the key of an inner node on path `[root, c1..c6]` |
| `derakht_leaf_key(دانه, مسیر, برگ)` | the leaf key |
| `derakht_chain(دانه, مسیرها)` | the chain of dimensions; output `Result[[Int], Str]`, which is the opening key of the last dimension |
| `derakht_code(کلید)` | the 64-character hex code of the key |
| `derakht_unlock(دانه, مسیرها, کد)`, `derakht_type_unlock(نام, نوع, مسیرها, کد)` | open the chain and compare with the code in constant time; `Bool` |
| `derakht_types()`, `derakht_type_dims(نوع)`, `derakht_all_dims()` | the kind names, the dimensions of each kind and the sum of dimensions (all `BigInt`) |
| `derakht_galaxies()`, `derakht_total_planets()`, `derakht_total_creatures()`, `derakht_total_trees()`, `derakht_total_cells()`, `derakht_total_leaves()`, `derakht_total_roots()`, `derakht_total_branches()`, `derakht_cosmos_total()`, `derakht_lock_capacity()` | the exact cosmic counts and lock capacity, all `BigInt` |
| `derakht_dim0_seed(دانه)`, `derakht_dim_leaf(دانه, بعد, مسیر)`, `derakht_next_seed(کلید, بعد)` | the seed of dimension 0, the leaf of one independent dimension and the seed of the next dimension |

Each path is eight numbers: the root number (0 to 999999), six branches (0 to 9999) and the leaf number (0 to 999999). A path of the wrong length or a number outside the range gives an `Err` message in `derakht_chain` and makes `derakht_unlock` `false`. `derakht_unlock` checks the code lowercased and in constant time; so changing one digit of the code or one number of the path does not open.

```ghoghnoos
import gh.derakht

let s = derakht_seed("قفل درختی")
print(derakht_roots(), derakht_fan(), derakht_levels(), derakht_leafs(), derakht_dims())
let paths = [[3, 1, 2, 3, 4, 5, 6, 7], [0, 0, 0, 0, 0, 0, 0, 1]]
match derakht_chain(s, paths):
    Ok(k):
        let code = derakht_code(k)
        print(len(k), len(code))
        print(derakht_unlock(s, paths, code))
        print(derakht_unlock(s, paths, "0000000000000000000000000000000000000000000000000000000000000000"))
        let bad = [[3, 1, 2, 3, 4, 5, 6, 8], [0, 0, 0, 0, 0, 0, 0, 1]]
        print(derakht_unlock(s, bad, code))
    Err(e):
        print("خطا", e)
match derakht_chain(s, [[3, 1, 2, 3, 4, 5, 6, 7]]):
    Ok(k):
        print("یک بعد", len(k))
    Err(e):
        print("خطا", e)
match derakht_chain(s, [[1000000, 1, 2, 3, 4, 5, 6, 7]]):
    Ok(k):
        print("قبول")
    Err(e):
        print("خطا", e)
match derakht_chain(s, []):
    Ok(k):
        print("قبول")
    Err(e):
        print("خطا", e)
print(big_to_str(derakht_dims_big()))
print(big_to_str(derakht_lock_capacity()))
print(big_to_str(derakht_total_cells()))
print(big_to_str(derakht_cosmos_total()))
print(big_to_str(derakht_all_dims()))
print(big_to_str(derakht_type_dims("درخت")))
match derakht_chain(derakht_type_seed("قفل درختی", "کهکشان"), paths):
    Ok(k):
        print(derakht_type_unlock("قفل درختی", "کهکشان", paths, derakht_code(k)))
    Err(e):
        print("خطا", e)
print(derakht_type_unlock("قفل درختی", "نامعلوم", paths, "00"))
```

```text
1000000 10000 6 1000000 1000000000000000
32 64
true
false
false
یک بعد 32
خطا ریشه‌ی بعد 0 بیرون از بازه است
خطا زنجیره‌ی ابعاد خالی است
1000000000000000
1000000000000000000000000000000000000000000000000000
14880000000000000000000000000000000000000000000
14886748800608400000000200000000002000000000000
5003000000000000
1000000000000000
true
false
```

## Reference 452 — Multi-line raw strings: `"""` with no escape and no interpolation

An ordinary string is one line only and interprets `\n` and `\{...}` inside it. When you want to keep multi-line text verbatim — like a piece of browser code or a template — put it between three quotes: `"""`. The content is **raw**: backslashes, braces and quotes stay exactly as written, no interpolation happens, and newlines inside the text are kept (and advance the line numbers of what follows). The string closes with the next three quotes; if a single or double quote comes before closing, it is part of the text. The empty string is `""""""` and its type is the same `Str`, so every string operation works on it.

```ghoghnoos
let s = """خط اول
خط دوم: "گیومه" و \n و \{نام}"""
print(s)
print(len(s))
let t = """"""
print(len(t))
let q = """یک "دوتا" سه"""
print(q)
```

```text
خط اول
خط دوم: "گیومه" و \n و \{نام}
36
0
یک "دوتا" سه
```

## Reference 453 — Editing an address: `uri_with_scheme`, `uri_with_host`, `uri_with_port` and `uri_query_append` in `gh.uri`

`uri_with_scheme(u, scheme)` replaces the scheme prefix; an empty `scheme` removes the prefix, and a trailing `://` or `:` in it is accepted. `uri_with_host(u, host)` changes the host and keeps the user, port, path, query and fragment; a host not inside brackets that has a `:` goes into `[...]` itself. `uri_with_port(u, port)` sets the port and `port = 0` removes it. `uri_query_append(q, name, value)` appends the new pair to the end of the query string (with or without a leading `?`) and percent-encodes the name and value; `uri_url_query_append(u, name, value)` does the same on the address itself.

```ghoghnoos
import gh.uri
print(uri_with_scheme("https://x.ir/a?q=1", "http"))
print(uri_with_scheme("https://x.ir/a", ""))
print(uri_with_host("https://u@x.ir:8443/a?q=1#f", "y.ir"))
print(uri_with_host("https://x.ir/a", "::1"))
print(uri_with_port("https://x.ir:8443/a?q=1#f", 443))
print(uri_with_port("https://u@x.ir:8443/a", 0))
print(uri_query_append("a=1", "b", "سلام"))
print(uri_url_query_append("https://x.ir/a?x=1#f", "y", "a b"))
```

```text
http://x.ir/a?q=1
x.ir/a
https://u@y.ir:8443/a?q=1#f
https://[::1]/a
https://x.ir:443/a?q=1#f
https://u@x.ir/a
a=1&b=%D8%B3%D9%84%D8%A7%D9%85
https://x.ir/a?x=1&y=a%20b#f
```

- The port in `uri_with_port` is numeric; if the current port is non-numeric it stays portless in `uri_with_host`.
- `uri_query_append` looks at `q`, not at a full address; for a full address use `uri_url_query_append`.

## Reference 454 — More address reading and editing: `uri_path_segments`, `uri_query_count`, `uri_is_http` and `uri_with_userinfo` in `gh.uri`

`uri_path_segments(u)` splits the path segments and percent-decodes them, and does not include the empty segment (from `//` or a trailing `/`). `uri_query_count(q)` gives the count of pairs in the query string. `uri_is_http(u)` says whether the scheme is `http` or `https`, regardless of letter case. `uri_with_userinfo(u, user, pass)` sets the user information (name and password are percent-encoded), and if `user` is empty removes it, keeping the host, port, path, query and fragment.

```ghoghnoos
import gh.uri
print(uri_path_segments("/a/b%20c//d/"))
print(uri_query_count("a=1&b=2&c"))
print(uri_is_http("HTTPS://x.ir/a"))
print(uri_with_userinfo("https://x.ir:8443/a?q=1", "u", "p:w"))
print(uri_with_userinfo("https://u@x.ir/a", "", ""))
```

```text
["a", "b c", "d"]
3
true
https://u:p%3Aw@x.ir:8443/a?q=1
https://x.ir/a
```

- Removing one pair from the query is done by `uri_query_without`, not `uri_query_remove` (there is no such function).
- If the address's port is non-numeric, `uri_with_userinfo` does not include it; for a numeric port both remain.

## Reference 455 — Merging queries, path depth and same origin: `uri_query_merge`, `uri_url_query_merge`, `uri_path_depth`, `uri_has_userinfo` and `uri_same_origin` in `gh.uri`

`uri_query_merge(q1, q2)` merges two query strings: keys of `q2` replace same-named keys of `q1` and the order of `q1` stays; a new key comes at the end, and a leading "?" is accepted. `uri_url_query_merge(u, q2)` does the same on a full address and keeps the fragment in place. `uri_path_depth(u)` gives the count of path segments (without the empty segment) and the root is 0. `uri_has_userinfo(u)` says whether the address has `user@` or `user:pass@`. `uri_same_origin(u1, u2)` says whether the scheme and host are the same and the effective port too (letter case is not checked; the scheme's default port counts).

```ghoghnoos
import gh.uri
print(uri_query_merge("a=1&b=2", "b=3&c=4"))
print(uri_url_query_merge("https://x.ir/a?x=1#f", "x=2&y=3"))
print(uri_path_depth("https://x.ir/a/b/"))
print(uri_has_userinfo("https://u@x.ir/a"))
print(uri_same_origin("https://x.ir:443/a", "https://x.ir/b"))
print(uri_same_origin("http://x.ir/a", "https://x.ir/a"))
```

```text
a=1&b=3&c=4
https://x.ir/a?x=2&y=3#f
2
true
true
false
```

- In `uri_query_merge`, if a key appears several times in `q2`, all its pairs stay and only same-named keys of `q1` are removed.
- `uri_same_origin` always gives `false` for an address without a scheme (like `/a`).

## Reference 456 — Sorting queries, normalization and subdomain: `uri_is_https`, `uri_without_query`, `uri_query_sorted`, `uri_url_query_sorted`, `uri_without_userinfo`, `uri_host_under` and `uri_normalize` in `gh.uri`

`uri_is_https(u)` says whether the address's scheme is `https` and is not case-sensitive. `uri_without_query(u)` removes the query from the address and keeps the fragment in place. `uri_query_sorted(q)` sorts the query pairs ascending by key (decoded), and pairs with the same key keep their own order; `uri_url_query_sorted(u)` does the same on a full address. `uri_without_userinfo(u)` removes the `user@` or `user:pass@` part, and the host, port, path, query and fragment remain. `uri_host_under(host, domain)` says whether the host is that domain itself or a subdomain of it (not case-sensitive; a leading dot in the domain is accepted). `uri_normalize(u)` gives the uniform form of an address: lowercase scheme and host, the scheme's default port removed, normalized path, and user, query and fragment untouched; an address without a scheme or host is returned unchanged.

```ghoghnoos
import gh.uri

print(uri_is_https("HTTPS://x.ir/a"))
print(uri_without_query("https://x.ir/a?b=1#f"))
print(uri_query_sorted("b=2&a=1&c=3"))
print(uri_url_query_sorted("https://x.ir/a?b=2&a=1#f"))
print(uri_without_userinfo("https://u:p@x.ir:8443/a?q=1"))
print(uri_host_under("a.b.x.ir", ".x.ir"))
print(uri_host_under("notx.ir", "x.ir"))
print(uri_normalize("HTTPS://X.IR:443/a/./b/../c?q=1#f"))
```

```text
true
https://x.ir/a#f
a=1&b=2&c=3
https://x.ir/a?a=1&b=2#f
https://x.ir:8443/a?q=1
true
false
https://x.ir/a/c?q=1#f
```

- In `uri_query_sorted` the letter case of a key matters in sorting (character by character comparison) and a leading "?" on the query is accepted.
- `uri_host_under("x.ir", "x.ir")` is true but `uri_host_under("notx.ir", "x.ir")` is false, because the dot boundary before the domain is checked.
- `uri_normalize` keeps a non-default port and does not add any `/` when the path is empty.

## Reference 457 — Bounding box and shape transforms: `geo_bbox_contains`, `geo_bbox_overlap`, `geo_bbox_union`, `geo_bbox_pad`, `geo_translate`, `geo_scale` and `geo_scale_about` in `gh.geo`

The bounding box is the same output format as `geo_bbox`: two points "minimum" and "maximum". `geo_bbox_contains(box, x, y)` says whether the point is inside the box (edges count too). `geo_bbox_overlap(a, b)` says whether the two boxes overlap or touch. `geo_bbox_union(a, b)` gives the smallest box containing both and, if one is empty, returns the other. `geo_bbox_pad(box, m)` widens the box by m on every side (negative m tightens it). `geo_translate(pts, dx, dy)` moves all points. `geo_scale(pts, k)` scales the shape about the origin and `geo_scale_about(pts, k, cx, cy)` about an arbitrary point (k=1 unchanged, k=-1 central reflection).

```ghoghnoos
import gh.geo

let box = geo_bbox([[0, 0], [10, 5], [4, 9]])
print(box)
print(geo_bbox_contains(box, 5, 5))
print(geo_bbox_contains(box, 11, 5))
print(geo_bbox_overlap(box, [[9, 4], [20, 8]]))
print(geo_bbox_union(box, [[9, 4], [20, 8]]))
print(geo_bbox_pad(box, 2))
print(geo_translate([[0, 0], [3, 4]], 10, -2))
print(geo_scale([[1, 2], [-3, 4]], 2))
print(geo_scale_about([[1, 1], [5, 1]], 2, 1, 1))
print(geo_bbox_overlap([], box))
print(geo_bbox_union(box, []))
print(geo_bbox_contains([], 0, 0))
```

```text
[[0, 0], [10, 9]]
true
false
true
[[0, 0], [20, 9]]
[[-2, -2], [12, 11]]
[[10, -2], [13, 2]]
[[2, 4], [-6, 8]]
[[1, 1], [9, 1]]
false
[[0, 0], [10, 9]]
false
```

- All these functions work with integer geometry and have no rounding; the empty box (the output of `geo_bbox` on an empty list) contains no point anywhere.
- `geo_scale` is the same as `geo_scale_about` about `(0, 0)`; a negative scale is a reflection and a zero scale puts all points on the center point.

## Reference 458 — Extensionless path and subpath: `path_without_ext`, `path_is_under`, `path_is_inside`, `path_common_all` and `paths_under` in `gh.fs`

`path_without_ext(p)` gives the full path without its last extension (based on `file_ext`), so hidden names like `.bashrc` and extensionless paths stay untouched and the path is cleaned. `path_is_under(base, target)` says whether target is base itself or a subpath of it; parts are compared whole and character by character (so `/ab` is not under `/a`), absolute and relative do not mix, and `..` is not resolved. `path_is_inside(base, target)` is the same but does not count base itself. `path_common_all(xs)` gives the longest common prefix of all paths in the list (empty list ⇒ empty string) and `paths_under(xs, base)` keeps only the paths under base, in the same order.

```ghoghnoos
import gh.fs

print(path_without_ext("/home/x/a.tar.gz"))
print(path_without_ext("/home/x/.bashrc"))
print(path_without_ext("/home/x/plain"))
print(path_is_under("/home/x", "/home/x/a/b.txt"))
print(path_is_under("/home/x", "/home/xy/a.txt"))
print(path_is_under("/home/x", "/home/x"))
print(path_is_under("rel", "/home/x"))
print(path_is_inside("/home/x", "/home/x"))
print(path_is_inside("/home/x", "/home/x/a"))
print(path_common_all(["/a/b/c", "/a/bx/d", "/a/b/e"]))
print(path_common_all([]))
print(paths_under(["/a/x", "/b/y", "/a/z/1"], "/a"))
```

```text
/home/x/a.tar
/home/x/.bashrc
/home/x/plain
true
false
true
false
false
true
/a

["/a/x", "/a/z/1"]
```

- `path_is_under("/", "/a/b")` is true because the root has no part and every absolute path starts with it; for relative paths `path_is_under("a", "a/b")` is true too.
- `path_common_all` on a one-item list returns that path itself and, like `path_common`, advances the prefix only to a part boundary.

## Reference 459 — Display width and text direction: `uni_width`, `uni_pad_left`, `uni_pad_right`, `uni_truncate`, `uni_dir`, `uni_is_rtl`, `uni_has_rtl` and `uni_strip_zero_width` in `gh.unicode`

`uni_width(s)` gives the display width of text based on character clusters: each cluster one column and a cluster with a wide base (Han, Hangul, fullwidth, emoji) two columns; zero-width characters like ZWNJ take no column. `uni_pad_left(s, w)` and `uni_pad_right(s, w)` bring text to width w with spaces (wider text stays unchanged). `uni_truncate(s, w)` cuts text longer than w cluster by cluster and puts "…"; the "…" itself takes one column of w, so the output width never exceeds w. `uni_dir(s)` gives the paragraph direction from the first strong character: "rtl", "ltr" or "neutral"; `uni_is_rtl(s)` turns that into true/false, and `uni_has_rtl(s)` says whether there is any strong right-to-left character in the text at all. `uni_strip_zero_width(s)` removes zero-width characters (ZWNJ, ZWJ, BOM and the like).

```ghoghnoos
import gh.unicode

print(uni_width("سلام"))
print(uni_width("abc"))
print(uni_width("سلام123"))
print(uni_width(""))
print(uni_pad_left("7", 3))
print(uni_pad_right("7", 5))
print(uni_pad_left("سلام", 3))
print(uni_truncate("سلام دنیا", 4))
print(uni_truncate("سلام", 4))
print(uni_truncate("سلام", 1))
print(uni_dir("سلام"))
print(uni_dir("hello"))
print(uni_dir("123"))
print(uni_is_rtl("سلام"))
print(uni_has_rtl("abc سلام"))
print(uni_has_rtl("abc"))
print(uni_strip_zero_width("a" + from_code(8204) + "b"))
print(uni_width("سلام" + from_code(8204) + "ر"))
```

```text
4
3
7
0
  7
7    
سلام
سلا…
سلام
…
rtl
ltr
neutral
true
true
false
ab
5
```

- `from_code(8204)` is the zero-width character ZWNJ itself; in «سلام‌ر» with a ZWNJ between the two parts, the last cluster attaches to the previous part but the cluster count stays 5 because ZWNJ takes no column.
- For `uni_truncate` with w equal to 1 or less only "…" comes back, and text that already fits stays untouched.
- `uni_dir("123")` is "neutral" because digits are not strong characters; `uni_has_rtl("abc سلام")` is true because there is one strong right-to-left character in the whole text.

## Reference 460 — Bit range and mask: `bit_mask`, `bit_find_first`, `bit_find_last`, `bit_clear_range`, `bit_set_range`, `bit_flip_range` and `bit_count_range` in `gh.bits`

`bit_mask(w)` gives a mask of the w least significant bits: w bits one at the bottom and zero above; `w<=0` is zero and `w>=64` is `-1`. `bit_find_first(a)` gives the index of the least significant set bit and `bit_find_last(a)` the index of the most significant set bit, and for zero both are `-1`. `bit_clear_range(a, offset, width)` sets the bits of the range to zero, `bit_set_range` to one and `bit_flip_range` flips them, and `bit_count_range` counts the set bits in the range. A range outside bits 0..63 is ignored, and a range that goes past bit 63 is cut there.

```ghoghnoos
import gh.bits

print(bit_mask(0))
print(bit_mask(4))
print(bit_mask(63))
print(bit_mask(64))
print(bit_find_first(12))
print(bit_find_first(0))
print(bit_find_first(-1))
print(bit_find_last(12))
print(bit_find_last(0))
print(bit_find_last(-1))
print(bit_clear_range(255, 2, 4))
print(bit_set_range(0, 2, 4))
print(bit_flip_range(255, 2, 4))
print(bit_count_range(255, 2, 4))
print(bit_count_range(-1, 0, 64))
print(bit_count_range(255, 70, 4))
print(bit_set_range(0, 62, 4))
```

```text
0
15
9223372036854775807
-1
2
-1
0
3
-1
63
195
60
195
4
64
0
-4611686018427387904
```

- A 64-bit integer is two's complement, so in `-1` all 64 bits are one: the least significant bit is index 0 and the most significant index 63, and `bit_count_range(-1, 0, 64)` is 64.
- `bit_set_range(0, 62, 4)` asks for bits 62 to 65 but is cut at bit 63, so bit 63 (the sign bit) becomes one too and the result is negative.
- `bit_flip_range(255, 2, 4)` flips the four bits 2 to 5: the range mask is 60 and 255 exclusive-or 60 is 195.

## Reference 461 — Key-value store: `kv_values`, `kv_pairs`, `kv_rename`, `kv_rename_prefix`, `kv_without_prefix` and `kv_take` in `gh.kv`

`kv_values(kv)` gives the values in the same alphabetical order of keys and `kv_pairs(kv)` the (key, value) pairs. `kv_rename(kv, old_key, new_key)` changes the key and carries the value with it; a missing key stays unchanged, and if the new key already exists the new value replaces the old one. `kv_rename_prefix(kv, old, new)` changes the prefix of keys and the other keys stay untouched. `kv_without_prefix(kv, prefix)` gives the store without the keys of that prefix, and `kv_take(kv, prefix, n)` keeps only the first n keys of that prefix (in alphabetical order); n zero or less gives an empty store.

```ghoghnoos
import gh.kv

let a = kv_set(kv_set(kv_set(kv_empty(), "db.host", "localhost"), "db.port", "5432"), "app.name", "x")
print(kv_values(a))
print(kv_pairs(a))
let r = kv_rename(a, "app.name", "app.title")
print(kv_keys(r))
print(kv_keys(kv_rename(a, "none", "zz")))
print(kv_keys(kv_without_prefix(a, "db.")))
print(kv_keys(kv_take(a, "db.", 1)))
print(kv_keys(kv_take(a, "db.", 0)))
print(kv_keys(kv_take(a, "db.", 9)))
let p = kv_rename_prefix(a, "db.", "pg.")
print(kv_keys(p))
print(kv_values(p))
print(kv_keys(kv_rename_prefix(a, "", "x.")))
```

```text
["x", "localhost", "5432"]
[("app.name", "x"), ("db.host", "localhost"), ("db.port", "5432")]
["app.title", "db.host", "db.port"]
["app.name", "db.host", "db.port"]
["app.name"]
["db.host"]
[]
["db.host", "db.port"]
["app.name", "pg.host", "pg.port"]
["x", "localhost", "5432"]
["app.name", "db.host", "db.port"]
```

- `kv_rename(a, "none", "zz")` returns the store unchanged because there was no key named "none".
- `kv_rename_prefix` with an empty prefix or one equal to the new prefix leaves the store unchanged; in `db.` to `pg.` the key `app.name` stays untouched and the values do not swap with the keys.

## Reference 462 — Money: absolute value, range, basis points: `money_abs`, `money_min`, `money_max`, `money_clamp`, `money_share_bp` and `money_apply_bp` in `gh.money`

`money_abs(a)` is the absolute value of an amount; `money_min` and `money_max` the smaller and larger of two amounts, and `money_clamp(a, lo, hi)` keeps the amount in the range [lo, hi] (if lo is greater than hi, lo is returned). `money_share_bp(part, whole)` gives the share of part in whole in basis points (0.01 percent) with half-up rounding, and whole zero gives zero. `money_apply_bp(a, bp)` computes bp basis points of the amount (equal to bp hundredths of a percent) with half-up rounding; for a fractional rate like 9.5 percent, that is 950 basis points.

```ghoghnoos
import gh.money

print(money_abs(-250))
print(money_abs(0))
print(money_min(300, 200))
print(money_max(300, 200))
print(money_clamp(500, 100, 400))
print(money_clamp(50, 100, 400))
print(money_share_bp(1, 3))
print(money_share_bp(1, 0))
print(money_share_bp(-1, 3))
print(money_apply_bp(100000, 950))
print(money_apply_bp(999, 5))
print(money_apply_bp(1000, 5))
```

```text
250
0
200
300
400
100
3333
0
-3333
9500
0
1
```

- `money_apply_bp(1000, 5)` is exactly half, 0.5, and half-up rounding takes it to 1, but `money_apply_bp(999, 5)` stays below half and is zero.
- `money_share_bp(-1, 3)` keeps the sign and gives −3333; `money_div_round` rounds the absolute value and then puts the sign back.

## Selection guide — Lists and sorting: which function should I call?

The list family in `gh.lists` has several synonymous names; before writing a new function, see this table:

| I want to... | Write | Reference |
|---|---|---|
| sort a list of any ordered type (number, text, decimal) ascending | `sort_ord(xs)` with the bound `T: Ord` | 362 |
| sort the same descending | `sort_desc_ord(xs)` | 362 |
| sort by my own key or rule (struct, multi-criteria comparison) | `sort_by(xs, less)` | 124 |
| get the smallest/largest of an ordered list | `min_of(xs)` / `max_of(xs)` | 362 |
| get the smallest/largest by my own rule | `min_by(xs, less)` / `max_by(xs, less)` | 124 |
| just ask whether it is sorted | `is_sorted(xs)` | 362 |
| sorted by a text/numeric key | `sort_by_str_key(xs, f)` / `sort_by_int_key(xs, f)` | 259 |
| drop duplicates | `dedup(xs)` or `unique_by(xs, key)` | 124, 198 |
| just count how many distinct values there are | `count_distinct(xs)` | 323 |
| take the k largest of a numeric list | `top_k_int(xs, k)` | 332 |
| merge two sorted numeric lists | `merge_sorted_i(a, b)` | 332 |
| sort/reverse the lines of a text | `sort_lines(s)` / `reverse_lines(s)` in `gh.strings` | 262 |

- `sort_int`, `sort_str`, `sort_desc_int` and `is_sorted_i` are older names for the same work and remain for compatibility; in new code use `sort_ord`/`sort_desc_ord`/`is_sorted`.
- For a custom ordered type it is enough to write `impl Ord for` with a `cmp` function (reference 362); then all the table's functions with `T: Ord` work on it.
- The reducers (`map_all`, `keep_if`, `fold_all`, `flat_map`, `partition`, `windows`, `chunks`) are in `gh.lists`, and `gh.iter` has a lazy iterator; see references 124 and 135.

## Selection guide — Text and Unicode

| I want to... | Write | Reference |
|---|---|---|
| cut a text to a width or put an ellipsis | `truncate`, `truncate_mid`, `truncate_middle`, `fit_width` | 136, 191, 327, 338 |
| pad left/right or center | `pad_left`, `pad_right`, `center` | 136, 150 |
| break text into lines of a given width | `wrap_text`, `wrap_lines` | 163, 327 |
| split text into lines and indent | `split_lines`, `indent`, `dedent`, `strip_blank_edges` | 180 |
| remove extra and leading/trailing spaces | `squeeze_space`, `trim_start`, `trim_end`, `is_blank` | 136, 150, 191 |
| count characters/words or read a number from text | `count_of`, `count_words`, `is_digits`, `to_int_or` | 136, 172, 181 |
| extract a prefix, suffix or what is between two markers | `strip_prefix`, `strip_suffix`, `split_once`, `between`, `strip_quotes` | 166, 199 |
| build a slug and naming | `slugify`, `snake_case`, `kebab_case`, `camel_case` | 161, 172 |
| normalize Persian digits and text | `fa_normalize`, `fa_equal`, `fa_contains`, `en_digits` | 164, 224 |
| make text safe for a web document | `escape_markup` | 232 |
| join the members of a list of any type into one text with a separator | `join_any(xs, sep, show)` in `gh.strings` | 364 |
| search with a pattern | `regex_find`, `regex_all` in `gh.regex` | 185 |
| Unicode operations (normalization, classification, text direction) | `gh.unicode` and `gh.unicode_data` | step 59; 153, 154, 155, 192 |
| unification for text comparison | `fa_equal` or `gh.unicode` | 224 |

## Selection guide — Graphs

All functions in `gh.graph` take an adjacency list `adj: [[Int]]` (nodes from 0); if you have weights, also give `ws: [[Int]]`:

| I want to... | Write | Reference |
|---|---|---|
| know the unweighted distance from one node to all | `bfs_dist(adj, start)` | 279 |
| get the breadth/depth traversal order | `bfs_order`, `dfs_order` | 279 |
| find an unweighted or lightest path between two nodes | `path_between(adj, src, dst)`, `wpath(adj, ws, src, dst)` | 280, 281 |
| get the lightest distance from one node | `wdist(adj, ws, src)` | 281 |
| get a topological order or detect cycles | `topsort`/`topo_sort`, `has_cycle`, `cycle_of`, `cycle_vertices`, `is_dag` | 279, 280, 353, 361 |
| separate connected or strongly connected components | `components_of`, `is_connected`, `scc_of`, `scc_count` | 279, 331 |
| get the minimum spanning tree | `mst_edges`, `mst_weight` | 331 |
| is the graph bipartite/tree/forest? | `two_color`, `is_bipartite`, `is_tree`, `is_forest` | 343, 347 |
| get the center, radius and diameter of the graph | `graph_center`, `graph_radius`, `graph_diameter` | 350, 351 |
| see degrees, neighbors and edges | `deg_out`, `in_deg`, `neighbors_of`, `edges_of`, `has_edge`, `bad_edges` | 279, 280 |
| get an Euler path and circuit | `has_euler_path`, `euler_path`, `euler_circuit` | 360 |
| remove extra edges or count paths | `transitive_reduction`, `path_counts` | 359 |
