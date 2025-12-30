// src/demo_tasks/demo4_pi.rs

use core::pin::Pin;
use core::task::{Context, Poll};
use core::future::Future;
use crate::println;
use crate::task::{Task, TaskId};
use crate::task::executor::Executor;
use crate::menu::executor_mut_ptr;
use core::cell::UnsafeCell;

/// Простейшая задержка, чтобы не спамить экран слишком часто.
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

/// Задача, вычисляющая π по ряду Лейбница.
/// Каждые 3000 итераций выводит текущее приближение.
pub async fn pi_computation_task() {
    let mut sum = 0.0_f64;    // Частичная сумма ряда (без умножения на 4)
    let mut n = 0_u64;        // Номер текущей итерации
    let mut sign = 1.0_f64;   // Знак текущего слагаемого: +1 или -1

    loop {
        // Выполняем 3000 итераций за один "подцикл"
        for _ in 0..20000 {
            let denominator = (2.0 * n as f64) + 1.0;
            sum += sign * (1.0 / denominator);
            sign = -sign;
            n += 1;
        }
        let pi_approx = 4.0 * sum;
        println!("Pi approx after {} iterations: {}", n, pi_approx);

        // Задержка, чтобы вывод не происходил слишком часто
        delay(5_000).await;
    }
}

//-----------------------------------------------------------------------
// Обёртка для хранения идентификатора задачи
pub struct Demo4TaskId(UnsafeCell<Option<TaskId>>);
unsafe impl Sync for Demo4TaskId {}

impl Demo4TaskId {
    pub const fn new() -> Self {
        Demo4TaskId(UnsafeCell::new(None))
    }

    pub unsafe fn store_id(&self, tid: TaskId) {
        let slot = &mut *self.0.get();
        *slot = Some(tid);
    }

    pub unsafe fn with_id<F: FnOnce(&mut Option<TaskId>)>(&self, f: F) {
        let slot = &mut *self.0.get();
        f(slot);
    }
}

// Глобальная переменная для хранения идентификатора задачи
pub static DEMO4_TASK_ID: Demo4TaskId = Demo4TaskId::new();

//-----------------------------------------------------------------------
// Функции spawn / despawn для задачи вычисления π

/// Создать и запустить задачу, вычисляющую π.
pub fn spawn_demo4_task() {
    unsafe {
        let exec = &mut *executor_mut_ptr();
        let pi_task = Task::new(pi_computation_task());
        // Сохраняем TaskId
        DEMO4_TASK_ID.store_id(pi_task.id());
        exec.spawn(pi_task);
    }
}

/// Завершить задачу, если она активна.
pub fn despawn_demo4_task() {
    unsafe {
        let exec = &mut *executor_mut_ptr();
        DEMO4_TASK_ID.with_id(|opt_id| {
            if let Some(task_id) = opt_id.take() {
                exec.despawn(task_id);
            }
        });
    }
}
