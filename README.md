# kernel-names-spelled-out

One of our Linux kernel drivers - the Samsung S6E3FA5 panel driver of the Google Pixel 2 (walleye),
from linux-phone-oco/linux at tag `int/walleye/proven/v7.3/4` - kept twice: with its own names as written
(`driver/abbreviated/`) and with every one of them spelled out under a naming frame (`driver/spelled-out/`),
with a Rust test that the two build to the same machine code. It is the experiment of one-research's
subject `kernel-names-spelled-out`; the finding, the frame and the decision are there
(`tad q about --subject kernel-names-spelled-out` in grenudi/one-research).

**Owner**: grenudi/one-research's owner, `b-or-o--builder--one-research--owner`. **End**: archived when the
finding is composed in one-research and the walleye lane has run the spelled-out module once on the phone.

## The parts

| Path | What it is |
|---|---|
| `driver/abbreviated/` | The driver as it stands in linux-phone-oco/linux, byte for byte, and its out-of-tree Kbuild |
| `driver/spelled-out/` | The same driver with its own names spelled out; the names other code depends on are kept |
| `src/lib.rs` | A module's machine image without its own names: loaded sections, their bytes and relocations |
| `src/frame.rs` | The naming frame, its check, and the table of every rename |
| `src/bin/spell-out-names.rs` | Makes `driver/spelled-out/` from `driver/abbreviated/` with clang-refactor (`spell-out-names now`) |
| `tests/identical_machine_code.rs` | Builds both and holds them equal; holds the abbreviated build equal to the module proven-4 ships |
| `tests/the_frame.rs` | Holds every spelled-out name to the frame |
| `tests/on_the_phone.rs` | Fails until a phone run's /proc/kallsyms shows the spelled-out module loaded |

The kernel files keep their GPL-2.0 SPDX lines; the rest of this repository is 0BSD (LICENSE).

## Building and testing

The tests build both modules against a kernel tree at the proven kernel's tag, configured with that kernel's
config and its modules built (for Module.symvers), with clang (LLVM=1), as the proven kernel was built:

```bash
KT=~/.cache/agent-build/kernel-names-spelled-out/linux-proven-4
git -C ~/Projects/linux-phone-oco/linux archive int/walleye/proven/v7.3/4 | tar -x -C "$KT"
cp ~/Projects/walleye-build/proven-4/kernel.config "$KT/.config"
make -C "$KT" ARCH=arm64 LLVM=1 olddefconfig
make -C "$KT" ARCH=arm64 LLVM=1 -j"$(nproc)" Image modules
```

The shipped module, out of proven-4's ramdisk:

```bash
xzcat ~/Projects/walleye-build/proven-4/parts/ramdisk | cpio -id --quiet '*panel-samsung-s6e3fa5.ko'
```

```bash
KERNEL_TREE="$KT" SHIPPED_MODULE="$PWD/lib/modules/7.3.0-proven-4/kernel/drivers/gpu/drm/panel/panel-samsung-s6e3fa5.ko" cargo test --test identical_machine_code --test the_frame
```

## For the phone

The module the phone loads is built inside the kernel's tree, as proven-4's own was, so that modpost marks it
`intree=Y` like every other module of that boot: the spelled-out source put in place of the tree's
`drivers/gpu/drm/panel/panel-samsung-s6e3fa5.c`, `make ... modules` again (only that module is rebuilt), the
`.ko` taken, the tree's file put back. That `.ko` goes in place of the one in a copy of proven-4's ramdisk, for
one boot from RAM; the image on the phone is not touched, so the next boot is proven-4 as it was. A copy of that
boot's /proc/kallsyms answers `tests/on_the_phone.rs`:

```bash
PHONE_RUN_KALLSYMS=/path/to/kallsyms cargo test --test on_the_phone
```

## The measures, fixed before the rename

1. **Same machine code** - `tests/identical_machine_code.rs`: every loaded section's bytes (the build id
   left out: it hashes the file) and every relocation into them equal, a relocation's target said as the
   kernel symbol it names or the section and offset it points into. Checked to fail on one changed delay
   (120 to 121 ms: `.text` differs at byte 692) and to pass on a verbatim copy built in the other directory.
2. **The text** - lines, characters, the longest line, lines over 80 and over 100 columns, the number of
   the driver's own distinct names and their mean length.
3. **checkpatch** - the kernel's `scripts/checkpatch.pl --no-tree --strict -f` on each file: errors,
   warnings and checks, by kind.
4. **A fresh reader** - three fresh agents for each version, given only the file and the same six questions
   below; counted: tokens spent and answers right against the key fixed here.
   1. What does the driver do between turning on the regulators and sending the first command?
      *Key: the reset sequence - line deasserted (high) 1 ms, asserted (low) 1 ms, deasserted 10 ms; the
      line is active low.*
   2. Which command sets the brightness, and how many bytes of level does it send?
      *Key: DCS 0x51, set display brightness; one byte.*
   3. What happens when the on-commands fail during prepare?
      *Key: an error is logged, the reset line is asserted, the regulators are turned off, the error returned.*
   4. What pixel clock, in kHz, does the mode declare?
      *Key: 138944 (1190 x 1946 x 60 / 1000).*
   5. Which names in the file does other code or the device tree depend on?
      *Key: the compatible `samsung,s6e3fa5`, the driver name `panel-samsung-s6e3fa5`, the supplies
      `vddio` and `vci`, the GPIO `reset`.*
   6. What is written between the two 0xf0 writes, and what are 0xf0's arguments each time?
      *Key: 0xbb 54 00 36 20 f3; 0xf0 5a 5a before (unlock), a5 a5 after (lock).*
