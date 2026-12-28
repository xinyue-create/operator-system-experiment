use core::arch::asm;
const SBI_CONSOLE_GETCHAR: usize = 2;

#[inline(always)]
fn sbi_call(which: usize, arg0: usize, arg1: usize, arg2: usize) -> usize {
    let mut ret;
    unsafe {
        asm!(
            "ecall",
            inlateout("x10") arg0 => ret,
            in("x11") arg1,
            in("x12") arg2,
            in("x17") which,
        );
    }
    ret
}

const SBI_CONSOLE_PUTCHAR: usize = 1;
const SBI_SHUTDOWN: usize = 8;

pub fn console_putchar(c: usize) {
    sbi_call(SBI_CONSOLE_PUTCHAR, c, 0, 0);
}

pub fn shutdown() -> ! {
    sbi_call(SBI_SHUTDOWN, 0, 0, 0);
    panic!("shutdown failed");
}
const SBI_SET_TIMER: usize = 0;
pub fn set_timer(timer: usize) {
    sbi_call(SBI_SET_TIMER, timer, 0, 0);
}
pub fn console_getchar() -> usize {
    let c = sbi_call(SBI_CONSOLE_GETCHAR, 0, 0, 0);
    // OpenSBI 在没有输入时返回 -1（usize::MAX），统一转换成 0，
    // 这样 sys_read 中可以用 c == 0 判断“暂无输入”。
    if c == usize::MAX { 0 } else { c }
}