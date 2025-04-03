use core::cell::UnsafeCell;
use core::pin::Pin;
use core::task::{Context, Poll};
use core::future::Future;
use crate::println;
use crate::task::{Task, TaskId};
use crate::menu::executor_mut_ptr;
// Импортируем модуль для доступа к глобальному Executor

/// Примитивная задержка на основе Future.
/// При каждом вызове poll уменьшает счётчик и вызывает waker,
/// отдавая возможность переключиться другим задачам.
pub struct Delay {
    remaining: u64,
}

impl Future for Delay {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.remaining == 0 {
            Poll::Ready(())
        } else {
            self.remaining -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

pub fn delay(count: u64) -> Delay {
    Delay { remaining: count }
}

/// Задача-спиннер: циклически выводит символы, имитируя анимацию.
pub async fn spinner_task() {
    let spinner_chars = ['|', '/', '-', '\\'];
    let mut i = 0;
    loop {
        println!("Spinner: {}", spinner_chars[i]);
        i = (i + 1) % spinner_chars.len();
        delay(10_000).await;
        // вместо 1000 (быстро) теперь 10000 (медленнее)
    }
}

/// Задача-счётчик: выводит возрастающее значение.
pub async fn counter_task() {
    let mut count = 0;
    loop {
        println!("Counter: {}", count);
        count += 1;
        delay(20_000).await;
        // вместо 2000 – 20000
    }
}

/// Функция для запуска демонстрационных задач (Demo1).
pub struct Demo1TaskIds(UnsafeCell<[Option<TaskId>; 2]>);

unsafe impl Sync for Demo1TaskIds {}

impl Demo1TaskIds {
    /// Конструктор «по умолчанию», заполняет массив None.
    pub const fn new() -> Self {
        Demo1TaskIds(UnsafeCell::new([None, None]))
    }

    /// Сохранить (записать) два TaskId (например, для spinner и counter).
    /// Вызывается внутри unsafe-блока, где мы гарантируем корректность.
    pub unsafe fn store_ids(&self, id1: TaskId, id2: TaskId) {
        let array_ref = &mut *self.0.get();
        array_ref[0] = Some(id1);
        array_ref[1] = Some(id2);
    }

    /// Применить замыкание к каждому Option<TaskId> в массиве,
    /// что позволяет нам безопасно «изменять» содержимое (take() и т.д.).
    pub unsafe fn for_each_id<F: FnMut(&mut Option<TaskId>)>(&self, mut f: F) {
        let array_ref = &mut *self.0.get();
        for id_opt in array_ref.iter_mut() {
            f(id_opt);
        }
    }
}

pub static DEMO1_TASK_IDS: Demo1TaskIds = Demo1TaskIds::new();


pub fn spawn_demo1_tasks() {
    unsafe {
        let exec_ptr = executor_mut_ptr();

        // Создаём задачи
        let spinner = Task::new(spinner_task());
        let counter = Task::new(counter_task());

        // Сохраняем их TaskId
        let spinner_id = spinner.id();
        let counter_id = counter.id();
        DEMO1_TASK_IDS.store_ids(spinner.id(), counter.id());

        // Запускаем (spawn) в Executor
        (*exec_ptr).spawn(spinner);
        (*exec_ptr).spawn(counter);
    }
}

// когда нужно «убить» эти задачи, вызовем этот метод
pub fn despawn_demo1_tasks() {
    unsafe {
        let exec_ptr = executor_mut_ptr();
        let executor = &mut *exec_ptr;

        // смотрим, нет ли сохранённых айди
        DEMO1_TASK_IDS.for_each_id(|id_opt| {
            if let Some(task_id) = id_opt.take() {
                executor.despawn(task_id);
            }
        });
    }
}
