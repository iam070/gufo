# Windows HIP toolchain notes

Two build-system changes make Gufo's HIP sources compile on Windows with the
TheRock 10.1 SDK, `clang-cl` and CMake 4.x. This page records what they change,
why they are needed, and the configure line used for the local Strix Halo
build. For prerequisites and the general Windows recipe, see
[BUILD-WINDOWS.md](../../BUILD-WINDOWS.md).

## What changed

| File | Change | Why |
| --- | --- | --- |
| `cmake/toolchains/windows-therock.cmake` | Sets `MSVC_VERSION` to `"1930"`, `CMAKE_HIP_COMPILER_FORCED` to `TRUE` and `CMAKE_MSVC_RUNTIME_LIBRARY` to `""` before naming the compilers | CMake 4.x runs HIP try-compiles as HIP-only scratch projects with no C/CXX front end or runtime libraries, so its MSVC front-end detection rejects the compiler. The pinned TheRock SDK satisfies the ABI the forced check skips. |
| `CMakeLists.txt`, `if (WIN32)` block under `ENGINE_ENABLE_HIP` | Rewrites `-TP ` to `-x hip ` in `CMAKE_HIP_COMPILE_OBJECT` | CMake's clang-cl HIP rule passes `-TP`, which forces C++ mode. The device pass never runs, so `.hip` and `.hip.cpp` sources fail with undeclared HIP language builtins. `-x hip` makes `clang-cl` compile host and device code for the offload architecture. |

The toolchain snippet must stay above the `CMAKE_*_COMPILER` assignments so
CMake sees the forced compiler settings before probing. The `-TP` rewrite sits
after the existing `/Fo` to `-o` rewrite in the same `WIN32` block, so it
applies to the final compile rule whether or not ccache is enabled.

## How the pieces fit

`windows-base` (preset) chain-loads `cmake/toolchains/windows-therock.cmake`
through vcpkg. The toolchain reads `HIP_PATH`, finds `clang-cl.exe` under
`lib/llvm/bin` or `bin`, sets `CMAKE_{C,CXX,HIP}_COMPILER` to it, adds the SDK
root to `CMAKE_PREFIX_PATH` and sets `ROCM_PATH`. The `CMakeLists.txt` `WIN32`
block then adjusts the HIP compile rule: `/Ob1` to `/Ob2`, `/O2` to
`/O2 /clang:-O3`, `/Fo<OBJECT>` to `-o <OBJECT>`, and `-TP` to `-x hip`.
The last rewrite is the fix for the missing device pass; the others predate it.

## Configure and build

The local deployment build selects the shipped extension lock set and asks for
every extension, so a model such as `qwen4_35b_a3b` is not dropped from the
binary:

```cmd
python tools\windows\patch_sdk_math.py %HIP_PATH%
tools\windows\vs-env.cmd cmake --preset windows-release -DGUFO_EXTENSIONS_FROM_LOCK=ON -DGUFO_EXTENSIONS=*
tools\windows\vs-env.cmd cmake --build --preset windows-release
```

The build writes `build\windows-release\gufo.exe` together with the staged
TheRock runtime DLLs, `rocblas\` and `hipblaslt\`. Keep the folder together when
copying the executable; only `gufo.exe` is replaced on an update.

For host-only checks the CPU preset builds without HIP:

```cmd
tools\windows\vs-env.cmd cmake --preset windows-cpu-test
tools\windows\vs-env.cmd cmake --build --preset windows-cpu-test --target component_text_cache_test
```

`component_text_cache_test` has one failure at upstream `8623ffde`:
`PersistedGridServesAnotherQuestionAfterRestart`. It fails the same way without
the cache changes and is not caused by this toolchain work.

## Verification (2026-12-17)

- `windows-release` configured and built with the commands above; the resulting
  `gufo.exe` is 103,842,816 bytes with sha256
  `cfeed51360a2fd4f1f80603ea9c47d0eb7f10119d66f4e580b6c15b38c9fb782`.
- The binary was deployed as `C:\Users\lin\gufo\gufo.exe` and starts the
  `qwen4-35b-a3b-q4` model with `--speculative dflash2 --sessions 2
  --context 225280`, disk KV enabled, `/v1/models` reporting
  `context_length: 225280`.
- Both fixes are local to `iam070/gufo` on top of upstream `8623ffde`. If
  upstream changes the clang-cl HIP rule or CMake toolchain detection, recheck
  these two hunks before rebasing.
