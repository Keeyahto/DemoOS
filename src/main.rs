//main.rs

#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(DemoOS::test_runner)]
#![reexport_test_harness_main = "test_main"]
extern crate alloc;

use core::panic::PanicInfo;
use bootloader::{entry_point, BootInfo};
use DemoOS::{allocator, hlt_loop, memory, println, serial_print, serial_println};
use x86_64::{VirtAddr};
use DemoOS::memory::BootInfoFrameAllocator;
use DemoOS::task::{keyboard, Task};
use DemoOS::task::executor::Executor;
// new import

entry_point!(kernel_main);


async fn async_number() -> u32 {
    42
}

async fn example_task() {
    let number = async_number().await;
    println!("async number: {}", number);
}


fn kernel_main(boot_info: &'static BootInfo) -> ! {
    println!("Hello World{}", "!");
    DemoOS::init(); // new


    let phys_mem_offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mut mapper = unsafe { memory::init(phys_mem_offset) };
    let mut frame_allocator = unsafe {
        BootInfoFrameAllocator::init(&boot_info.memory_map)
    };

    // new
    allocator::init_heap(&mut mapper, &mut frame_allocator)
        .expect("heap initialization failed");


    #[cfg(test)]
    test_main();



    let mut executor = Executor::new(); // new
    executor.spawn(Task::new(example_task()));
    executor.spawn(Task::new(keyboard::print_keypresses()));
    executor.run();



    hlt_loop();
}

/// This function is called on panic.
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    serial_println!("Error: {}\n", info);
    hlt_loop();
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    DemoOS::test_panic_handler(info)

}
