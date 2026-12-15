/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 20:00:00.000000
+ Revised: 	2026/12/15 20:07:45.945863
*/

//! Serialises the saves of the database to the browser: one save is in flight at a time, so a save never names a
//! revision another save of this page is about to replace. A write that comes meanwhile is kept by one follow-up
//! save, which reads the bytes when it starts, so it carries every write made before it.

use std::{cell::Cell, future::Future};

use futures_util::lock::Mutex;

/// The turns of the page's saves. Clones of a [`SharedStore`](crate::SharedStore) share one queue.
#[derive(Default)]
pub(crate) struct KeepQueue {
    turns: Mutex<()>,
    /// How many `keep` calls have been made so far; a call takes the next number.
    requested: Cell<u64>,
    /// Every call numbered up to this one is kept by a save that succeeded.
    saved: Cell<u64>,
}

impl KeepQueue {
    /// Runs `save` when it is this call's turn, unless a save that started after this call was made has already
    /// kept what this call is for. A failed save is the caller's error; a call it covers that finds it failed saves
    /// again itself.
    pub(crate) async fn keep<E, Fut>(&self, save: impl Fn() -> Fut) -> Result<(), E>
    where
        Fut: Future<Output = Result<(), E>>,
    {
        let mine = self.requested.get() + 1;
        self.requested.set(mine);
        let _turn = self.turns.lock().await;
        if self.saved.get() >= mine {
            return Ok(());
        }
        // every call up to `covers` made its change before this save starts, so this save carries it
        let covers = self.requested.get();
        save().await?;
        self.saved.set(covers);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, future::Future, pin::Pin, task::Poll};

    use super::KeepQueue;

    /// Pends once, so a save stays in flight while other calls queue behind it.
    struct YieldOnce(bool);

    impl Future for YieldOnce {
        type Output = ();

        fn poll(mut self: Pin<&mut Self>, _: &mut std::task::Context<'_>) -> Poll<()> {
            if self.0 {
                return Poll::Ready(());
            }
            self.0 = true;
            Poll::Pending
        }
    }

    /// Polls every future in turn until all are ready, returning their results in order.
    fn drive<T>(mut futures: Vec<Pin<Box<dyn Future<Output = T> + '_>>>) -> Vec<T> {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        let mut done: Vec<Option<T>> = futures.iter().map(|_| None).collect();
        while done.iter().any(Option::is_none) {
            for (slot, future) in done
                .iter_mut()
                .zip(futures.iter_mut())
                .filter(|(slot, _)| slot.is_none())
            {
                *slot = match future.as_mut().poll(&mut context) {
                    Poll::Ready(value) => Some(value),
                    Poll::Pending => None,
                };
            }
        }
        done.into_iter().flatten().collect()
    }

    #[test]
    fn writes_made_during_a_save_share_one_follow_up_save() {
        let queue = KeepQueue::default();
        let saves = Cell::new(0);
        let save = || async {
            saves.set(saves.get() + 1);
            YieldOnce(false).await;
            Ok::<(), String>(())
        };
        let results = drive(vec![
            Box::pin(queue.keep(save)),
            Box::pin(queue.keep(save)),
            Box::pin(queue.keep(save)),
        ]);
        assert_eq!(results, [Ok(()), Ok(()), Ok(())]);
        assert_eq!(
            saves.get(),
            2,
            "the first save, then one for the two writes made during it"
        );
    }

    #[test]
    fn a_failed_save_fails_its_caller_and_a_covered_call_saves_again() {
        let queue = KeepQueue::default();
        let saves = Cell::new(0);
        let save = || async {
            saves.set(saves.get() + 1);
            YieldOnce(false).await;
            if saves.get() == 1 {
                Err("refused".to_owned())
            } else {
                Ok(())
            }
        };
        let results = drive(vec![Box::pin(queue.keep(save)), Box::pin(queue.keep(save))]);
        assert_eq!(results, [Err("refused".to_owned()), Ok(())]);
        assert_eq!(saves.get(), 2, "the second call was not kept by the failed save");
    }

    #[test]
    fn a_later_call_after_the_queue_is_free_saves_on_its_own() {
        let queue = KeepQueue::default();
        let saves = Cell::new(0);
        let save = || async {
            saves.set(saves.get() + 1);
            Ok::<(), String>(())
        };
        let first = drive(vec![Box::pin(queue.keep(save))]);
        let second = drive(vec![Box::pin(queue.keep(save))]);
        assert_eq!((first, second), (vec![Ok(())], vec![Ok(())]));
        assert_eq!(saves.get(), 2);
    }
}
