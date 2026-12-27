// spec: guard-kit/SPEC.md §Testing — `ask` over 0..n on a pool, its answers in index order. Indices
// are claimed in order and none after a fault, so every answer ahead of the first fault is present
// and a fault ends the list.
// spec: gate-sdk/SPEC.md §projection-witness — `ask` reads the stop flag, so a job of several steps
// ends early on another's fault
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

pub fn pooled<T: Send, E: Send>(
    workers: usize,
    n: usize,
    ask: impl Fn(usize, usize, &AtomicBool) -> Result<T, E> + Sync,
) -> Vec<Result<T, E>> {
    let next = AtomicUsize::new(0);
    let faulted = AtomicBool::new(false);
    let slots: Vec<Mutex<Option<Result<T, E>>>> = (0..n).map(|_| Mutex::new(None)).collect();
    std::thread::scope(|s| {
        for worker in 0..workers.min(n) {
            let (next, faulted, slots, ask) = (&next, &faulted, &slots, &ask);
            s.spawn(move || {
                while !faulted.load(Ordering::SeqCst) {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    let Some(slot) = slots.get(i) else { return };
                    let answer = ask(worker, i, faulted);
                    if answer.is_err() {
                        faulted.store(true, Ordering::SeqCst);
                    }
                    *slot.lock().expect("a pool slot is poisoned") = Some(answer);
                }
            });
        }
    });
    slots
        .into_iter()
        .map_while(|m| m.into_inner().expect("a pool slot is poisoned"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: guard-kit/SPEC.md §Testing — the pool's answers come back in table order whichever
    // finishes first, no two rows share a worker's logs at once, and a fault ends the list with
    // every row ahead of it answered
    #[test]
    fn the_pool_answers_in_order_and_stops_at_a_fault() {
        let busy: Vec<AtomicBool> = (0..4).map(|_| AtomicBool::new(false)).collect();
        let got = pooled(4, 40, |worker, i, _| {
            assert!(!busy[worker].swap(true, Ordering::SeqCst), "worker {} took two rows at once", worker);
            std::thread::sleep(std::time::Duration::from_millis(if i % 4 == 0 { 5 } else { 0 }));
            busy[worker].store(false, Ordering::SeqCst);
            Ok::<_, String>(i)
        });
        let got: Vec<usize> = got.into_iter().map(|r| r.unwrap_or(usize::MAX)).collect();
        assert_eq!(got, (0..40).collect::<Vec<_>>());

        let asked = AtomicUsize::new(0);
        let got = pooled(4, 4000, |_, i, _| {
            asked.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(1));
            if i == 9 { Err("no spawn") } else { Ok(i) }
        });
        assert!(got.iter().take(9).all(Result::is_ok), "a row ahead of the fault went unanswered");
        assert!(got.get(9).is_some_and(Result::is_err), "the fault is not at its own row");
        assert!(asked.load(Ordering::SeqCst) < 4000, "the pool asked every row past a fault");

        assert!(pooled(4, 0, |_, i, _| Ok::<_, String>(i)).is_empty());
        assert_eq!(pooled(8, 1, |_, i, _| Ok::<_, String>(i)).len(), 1);
    }
}
