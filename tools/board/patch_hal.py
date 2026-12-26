"""Prepares a copy of esp-hal 1.3.0 for esp-emu 1.6.0, which has no CLINT for the ESP32-P4:
https://github.com/espressif/esp-emulator/issues/105. The software interrupt then goes through
the registers that ESP-IDF uses. Only for the emulator; the firmware for the board stays as it is.
"""
import pathlib
import sys

hal = pathlib.Path(sys.argv[1]) / "src/interrupt"


def change(name, *edits):
    path = hal / name
    text = path.read_text()
    for old, new in edits:
        assert text.count(old) == 1, (name, old)
        text = text.replace(old, new)
    path.write_text(text)


change("riscv.rs", ("""    #[cfg(soc_has_clint)]
    crate::peripherals::CLINT::regs()
        .msip()
        .write(|w| w.msip().clear_bit());
""", ""))
change("ipc/riscv.rs", ("""    if core == Cpu::current() {
        CLINT::regs()
    } else {
        CLINT_OTHER_CORE::regs()
    }
    .msip()
    .write(|w| w.msip().set_bit());
""", """    unsafe { HP_SYS::regs().cpu_intr_from_cpu(core as usize).as_ptr().write_volatile(1) };
"""), ("peripherals::{CLINT, CLINT_OTHER_CORE}", "peripherals::{HP_SYS, Interrupt}"),
       ("CpuInterrupt = CpuInterrupt::Interrupt3;", "CpuInterrupt = CpuInterrupt::Interrupt33;"),
       ("CLINT::regs().msip().as_ptr()", "HP_SYS::regs().cpu_intr_from_cpu(core as usize).as_ptr()"),
       ("    crate::interrupt::bind_cpu_interrupt(CLINT_INTERRUPT, handler);\n", """    crate::interrupt::bind_cpu_interrupt(CLINT_INTERRUPT, handler);
    let source = match core {
        Cpu::ProCpu => Interrupt::FROM_CPU_INTR0,
        Cpu::AppCpu => Interrupt::FROM_CPU_INTR1,
    };
    crate::interrupt::map_raw(core, source, CLINT_INTERRUPT as u32);
"""))
# The emulator does not tell which peripheral raised an interrupt: the status registers read zero.
# Every handler bound to the raised line then runs. Each one checks its own peripheral.
change("mod.rs", ("""    fn interrupt_status_word(cpu: Cpu, word: usize) -> u32 {
""", """    fn interrupt_status_word(cpu: Cpu, word: usize) -> u32 {
        if word < 32 {
            return u32::MAX;
        }
"""))
