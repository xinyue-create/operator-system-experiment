#![no_std]
#![no_main]
#![feature(alloc_error_handler)]

use core::arch::global_asm;

extern crate alloc;

#[macro_use]
extern crate bitflags;

#[macro_use]
mod console;
mod lang_items;
mod sbi;
mod syscall;
mod trap;
mod loader;
mod config;
mod task;
mod timer;
mod sync;
mod mm;

global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("link_app.S"));

fn clear_bss() {
    extern "C" {
        fn sbss();
        fn ebss();
    }
    unsafe {
        core::slice::from_raw_parts_mut(
            sbss as *const () as usize as *mut u8,
            ebss as *const () as usize - sbss as *const () as usize,
        ).fill(0);
    }
}

#[no_mangle]
pub fn rust_main() -> ! {
    clear_bss();
    println!("[kernel] Hello, world!");
    
    // 1. 初始化内存管理子系统（堆分配器、物理帧分配器、激活内核页表）
    mm::init();
    println!("[kernel] back to world!");
    
    // 2. 测试内核页表权限设置
    mm::remap_test();
    
    // 3. 初始化 Trap 机制（设置内核态陷阱入口）
    trap::init();
    
    // 4. 开启时钟中断并设置下一次触发（抢占式调度）
    trap::enable_timer_interrupt();
    timer::set_next_trigger();
    
    // 5. 启动第一个任务（此函数不返回）
    task::run_first_task();
    
    panic!("Unreachable in rust_main!");
}