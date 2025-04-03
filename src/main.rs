#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(DemoOS::test_runner)]
#![reexport_test_harness_main = "test_main"]

extern crate alloc;

use core::panic::PanicInfo;
use bootloader::{entry_point, BootInfo};
use DemoOS::{allocator, hlt_loop, memory, menu, println, serial_println};
use x86_64::VirtAddr;
use DemoOS::memory::BootInfoFrameAllocator;
use DemoOS::menu::{executor_mut_ptr, init_executor};
use DemoOS::task::{keyboard, Task};
use DemoOS::task::executor::Executor;

entry_point!(kernel_main);

async fn async_number() -> u32 {
    42
}

async fn example_task() {
    let number = async_number().await;
    println!("async number: {}", number);
}

fn kernel_main(boot_info: &'static BootInfo) -> ! {
    unsafe {
        println!("Hello World{}!", "!");
        DemoOS::init();

        let phys_mem_offset = VirtAddr::new(boot_info.physical_memory_offset);
        let mut mapper = memory::init(phys_mem_offset);
        let mut frame_allocator = BootInfoFrameAllocator::init(&boot_info.memory_map);

        allocator::init_heap(&mut mapper, &mut frame_allocator)
            .expect("heap initialization failed");

        #[cfg(test)]
        test_main();

        // Выводим главное меню
        menu::print_main_menu();

        // Инициализируем глобальный Executor
        init_executor();

        // Спавним задачу для обработки клавиатуры
        {
            let kb_task = Task::new(keyboard::keyboard_task());
            (*executor_mut_ptr()).spawn(kb_task);
        }

        // Запускаем бесконечный цикл обработки задач
        (*executor_mut_ptr()).run();

        hlt_loop();
    }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    serial_println!("Error: {}\n", info);
    hlt_loop()
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    DemoOS::test_panic_handler(info)
}
