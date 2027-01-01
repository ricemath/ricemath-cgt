# Blood compiler faults found by the ricemath-cgt port

This file records compiler faults found by this port, for the Blood developers.
A fault that Blood 0.0.25 has and this port meets gets one section below.

Each fault section has these parts:

- Title: one line that names the fault.
- Reproducer: the smallest complete source in a code block, with its `package.blood`.
- Commands: the exact commands, run with `BLOOD_TOOLCHAIN_AUTO=0` and `BLOOD_OFFLINE=1`.
- Versions: the output of `blood --version`, the operating system and version, and the processor architecture.
- Expected output.
- Actual output, with complete messages.
- Workaround.
- Notes: attempts made and sizes found.

## Faults

No compiler fault has been found yet. The first step (error, nim, subtraction and the private
two-word integer) compiled and passed its native tests with `blood check`, `blood lint` and
`blood test` on Blood 0.0.25.
