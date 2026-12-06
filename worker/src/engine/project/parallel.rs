use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::engine::{EngineError, STACK_SIZE};

pub const DEFAULT_FILE_CONCURRENCY: usize = 4;
pub const MAX_FILE_CONCURRENCY: usize = 64;

static FILE_CONCURRENCY: AtomicUsize = AtomicUsize::new(DEFAULT_FILE_CONCURRENCY);

pub fn set_file_concurrency(value: usize) {
    FILE_CONCURRENCY.store(value.clamp(1, MAX_FILE_CONCURRENCY), Ordering::Relaxed);
}

pub fn file_concurrency() -> usize {
    FILE_CONCURRENCY.load(Ordering::Relaxed)
}

pub(crate) fn map<T, R, F>(items: &[T], limit: usize, work: F) -> Result<Vec<R>, EngineError>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> Result<R, EngineError> + Sync,
{
    let threads = limit.clamp(1, MAX_FILE_CONCURRENCY).min(items.len());
    if threads <= 1 {
        return items.iter().map(&work).collect();
    }
    let next = AtomicUsize::new(0);
    let stop = AtomicBool::new(false);
    let slots: Vec<Mutex<Option<Result<R, EngineError>>>> =
        items.iter().map(|_| Mutex::new(None)).collect();
    let run = || {
        while !stop.load(Ordering::Relaxed) {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(index) else {
                break;
            };
            let outcome = work(item);
            if outcome.is_err() {
                stop.store(true, Ordering::Relaxed);
            }
            if let Ok(mut slot) = slots[index].lock() {
                *slot = Some(outcome);
            }
        }
    };
    std::thread::scope(|scope| {
        for _ in 1..threads {
            let _ = std::thread::Builder::new()
                .name("migrador-archivo".into())
                .stack_size(STACK_SIZE)
                .spawn_scoped(scope, run);
        }
        run();
    });
    let mut results = Vec::with_capacity(items.len());
    let mut first_error = None;
    for slot in slots {
        match slot.into_inner().ok().flatten() {
            Some(Ok(value)) if first_error.is_none() => results.push(value),
            Some(Err(error)) if first_error.is_none() => first_error = Some(error),
            Some(_) => {}
            None if first_error.is_none() => {
                first_error = Some(EngineError::syntax(
                    1,
                    1,
                    "el motor no pudo procesar el proyecto",
                ));
            }
            None => {}
        }
    }
    match first_error {
        Some(error) => Err(error),
        None => Ok(results),
    }
}
