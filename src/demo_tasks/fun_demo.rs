// src/demo_tasks/fun_demo3.rs

use core::pin::Pin;
use core::task::{Context, Poll};
use core::future::Future;
use crate::println;
use crate::task::{Task, TaskId};
use crate::menu::executor_mut_ptr;
use crate::task::executor::Executor;

//------------------------------------------------------------------------------
// 1) Delay Future – можно взять тот же, что и в concurrency_demo
//    или продублировать, чтобы быть автономным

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

//------------------------------------------------------------------------------
// 2) Собственно задача анимации

/// Задача, которая печатает «полоску» из звездочек, меняя её длину
/// туда-сюда (от 1 до 20). Выглядит как «дышащая пружинка».
pub async fn bar_animation_task() {
    let mut length = 1;
    let mut direction = 1;

    loop {
        // Собираем строку из `length` звездочек
        let line = "*".repeat(length);
        println!("[{}]", line);

        // Чем больше delay, тем медленнее анимация.
        delay(8_000).await;

        // Когда длина достигает 20, идём в обратную сторону
        if direction > 0 && length >= 20 {
            direction = -1;
        } else if direction < 0 && length <= 1 {
            direction = 1;
        }
        length = (length as isize + direction) as usize;
    }
}

//------------------------------------------------------------------------------
// 3) Храним единственный TaskId для этой анимации (как в Demo1, но только 1 задача)
use core::cell::UnsafeCell;

/// Обёртка, хранящая один TaskId
pub struct Demo3TaskId(UnsafeCell<Option<TaskId>>);
unsafe impl Sync for Demo3TaskId {}

impl Demo3TaskId {
    pub const fn new() -> Self {
        Demo3TaskId(UnsafeCell::new(None))
    }

    pub unsafe fn store_id(&self, id: TaskId) {
        let slot = &mut *self.0.get();
        *slot = Some(id);
    }

    /// Возвращает значение по замыканию, чтобы можно было `take()` и т.д.
    pub unsafe fn with_id<F: FnOnce(&mut Option<TaskId>)>(&self, f: F) {
        let slot = &mut *self.0.get();
        f(slot);
    }
}

// Глобальная статическая переменная
pub static DEMO3_TASK_ID: Demo3TaskId = Demo3TaskId::new();

//------------------------------------------------------------------------------
// 4) Функции spawn и despawn

pub fn spawn_demo3_task() {
    unsafe {
        let executor = &mut *executor_mut_ptr();

        let bar_task = Task::new(bar_animation_task());
        // сохраняем его TaskId
        DEMO3_TASK_ID.store_id(bar_task.id());

        // Запускаем
        executor.spawn(bar_task);
    }
}

pub fn despawn_demo3_task() {
    unsafe {
        let executor = &mut *executor_mut_ptr();

        DEMO3_TASK_ID.with_id(|id_opt| {
            if let Some(id) = id_opt.take() {
                executor.despawn(id);
            }
        });
    }
}
