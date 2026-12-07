#![no_std]
#![no_main]

use core::arch::global_asm;

#[macro_use]
mod console;
mod lang_items;
mod sbi;
mod syscall;
mod trap;
mod loader; // 新增
mod config; // 新增
mod task;   // 新增
mod timer;

global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("link_app.S"));

fn clear_bss() {
    extern "C" {
        fn sbss();
        fn ebss();
    }
    let sbss_ptr = sbss as *const () as usize;
    let ebss_ptr = ebss as *const () as usize;
    (sbss_ptr..ebss_ptr).for_each(|a| unsafe { (a as *mut u8).write_volatile(0) });
}

#[no_mangle]
pub fn rust_main() -> ! {
    clear_bss();
    println!("[kernel] Hello, world!");
    trap::init();
    
    // 1. 加载应用程序
    loader::load_apps(); 
    
    // 2. 必须先开启时钟中断并设置下一次触发，才能让抢占式调度生效
    trap::enable_timer_interrupt();
    timer::set_next_trigger();
    
    // 3. 最后启动第一个任务
    task::run_first_task();

    panic!("Unreachable in rust_main!");
}