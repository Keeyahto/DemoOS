use core::cell::UnsafeCell;
use core::mem::MaybeUninit;
use core::sync::atomic::{AtomicBool, Ordering};
use spin::Mutex;
use lazy_static::lazy_static;
use crate::{println};
use crate::demo_tasks::concurrency_demo::{despawn_demo1_tasks, spawn_demo1_tasks};
use crate::demo_tasks::fun_demo::{despawn_demo3_task, spawn_demo3_task};
use crate::demo_tasks::memory_demo::demo2_run_once;
use crate::task::executor::Executor;

//---------------------------------------------------------------------
/// Обёртка для глобального Executor, обеспечивающая ручную реализацию Sync.
pub struct GlobalExecutor(UnsafeCell<MaybeUninit<Executor>>);

// Гарантируем, что GlobalExecutor можно использовать из нескольких потоков
// (в одноядерном bare-metal проекте это приемлемо).
unsafe impl Sync for GlobalExecutor {}

impl GlobalExecutor {
    /// Конструктор обёртки.
    pub const fn new() -> Self {
        GlobalExecutor(UnsafeCell::new(MaybeUninit::uninit()))
    }

    /// Инициализация Executor.
    pub unsafe fn init(&self) {
        // Записываем Executor напрямую без создания временной mutable ссылки.
        (*self.0.get()).write(Executor::new());
    }

    /// Возвращает сырой указатель на Executor.
    pub unsafe fn get(&self) -> *mut Executor {
        (*self.0.get()).as_mut_ptr()
    }
}

static INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Глобальная переменная, хранящая Executor.
pub static GLOBAL_EXECUTOR: GlobalExecutor = GlobalExecutor::new();

/// Инициализация глобального Executor – вызывается один раз (например, в kernel_main).
pub unsafe fn init_executor() {
    GLOBAL_EXECUTOR.init();
    INITIALIZED.store(true, Ordering::SeqCst);
}

/// Возвращает сырой указатель на Executor.
/// Используйте внутри unsafe-блока.
pub unsafe fn executor_mut_ptr() -> *mut Executor {
    if !INITIALIZED.load(Ordering::SeqCst) {
        panic!("Executor not initialized");
    }
    GLOBAL_EXECUTOR.get()
}

//---------------------------------------------------------------------
// Состояние приложения и логика меню

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    MainMenu,
    Demo1,
    Demo2,
    Demo3,
}

lazy_static! {
    static ref CURRENT_STATE: Mutex<AppState> = Mutex::new(AppState::MainMenu);
}

/// Установить новое состояние приложения
pub fn set_state(new_state: AppState) {
    let mut st = CURRENT_STATE.lock();
    *st = new_state;
}

/// Прочитать текущее состояние приложения
pub fn get_state() -> AppState {
    *CURRENT_STATE.lock()
}

/// Вывод главного меню
pub fn print_main_menu() {
    println!("\n========== DEMO OS MAIN MENU ==========");
    println!("1) Demo #1 (concurrency example)");
    println!("2) Demo #2 (memory test)");
    println!("3) Demo #3 (placeholder)");
    println!("ESC) Return here from any demo");
    println!("=======================================\n");
}

/// Обработка нажатых символов
/// При нажатии '1', '2', '3' из состояния MainMenu запускаются соответствующие демо,
/// а при нажатии Esc (код 27) из демо возвращаемся в главное меню.
pub fn handle_char(ch: char) {
    let current = get_state();
    match current {
        AppState::MainMenu => {
            match ch {
                '1' => unsafe {
                    println!("\n--- Launching Demo1 (concurrency) ---");
                    set_state(AppState::Demo1);
                    spawn_demo1_tasks();
                }
                '2' => {
                    println!("\n--- Launching Demo2 (memory test) ---");
                    set_state(AppState::Demo2);
                    demo2_run_once();
                }
                '3' => {
                    println!("\n--- Launching Demo3 (animated bar) ---");
                    set_state(AppState::Demo3);
                    spawn_demo3_task();
                }
                _ => {
                    // Другие клавиши можно игнорировать или дополнять по необходимости
                }
            }
        }
        AppState::Demo1 => {
            // Нажали ESC -> завершаем задачи и выходим в меню
            if ch as u8 == 27 {
                println!("\nStop concurrency tasks & returning to main menu...");
                despawn_demo1_tasks(); // <-- убиваем задачи
                set_state(AppState::MainMenu);
                print_main_menu();
            }
        }

        AppState::Demo2 => {
            if ch as u8 == 27 {
                println!("\nReturning to main menu...");
                set_state(AppState::MainMenu);
                print_main_menu();
            }
        }
        AppState::Demo3 => {
            if ch as u8 == 27 {
                println!("\nStop bar animation & returning to main menu...");
                despawn_demo3_task();
                set_state(AppState::MainMenu);
                print_main_menu();
            }
        }


    }
}

