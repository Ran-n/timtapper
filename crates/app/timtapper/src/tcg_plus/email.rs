/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:45:55.805289
+ Revised: 	2026/12/22 19:45:55.805289
*/

//! The remembered TCG+ e-mail: the address the person typed on TCG+'s login page, which the next sign-in fills in when
//! the person chose to remember it. It is kept in the secret store (never in the settings). The address a sign-in saw
//! is also held here until the person turns the choice on, so turning it on right after a sign-in keeps it at once.

use std::cell::RefCell;
use std::rc::Rc;

use timtapper_ui_tcg_plus::RememberEmail;

use super::vault::Secrets;

/// The remembered e-mail, and the address the last sign-in saw.
#[derive(Clone)]
pub struct RememberedEmail {
    store: Rc<dyn Secrets>,
    seen: Rc<RefCell<Option<String>>>,
}

impl RememberedEmail {
    /// The remembered e-mail kept in `store`.
    #[must_use]
    pub fn new(store: Rc<dyn Secrets>) -> Self {
        Self {
            store,
            seen: Rc::new(RefCell::new(None)),
        }
    }

    /// The remembered address, `None` when none is kept (a store that can't be read says so, and logs it).
    #[must_use]
    pub fn remembered(&self) -> Option<String> {
        match self.store.load() {
            Ok(address) => address,
            Err(why) => {
                tracing::error!(target: "timtapper::tcg_plus", %why, "the remembered TCG+ e-mail couldn't be read");
                None
            }
        }
    }

    /// Keeps `address` as the remembered one.
    ///
    /// # Errors
    /// The store refused it; the text says why (for the log).
    pub fn keep(&self, address: &str) -> Result<(), String> {
        self.store.save(address)
    }

    /// Applies the person's choice: on keeps the address the last sign-in saw (if any); off forgets it.
    pub fn apply(&self, choice: RememberEmail) {
        match choice {
            RememberEmail::On => {
                if let Some(address) = self.seen() {
                    self.keep_logged(&address);
                }
            }
            RememberEmail::Off => self.forget(),
        }
    }

    /// After a sign-in: the address it saw is noted, and kept when the person remembers.
    pub fn after_sign_in(&self, seen: Option<String>, choice: RememberEmail) {
        self.note_seen(seen.clone());
        if let (RememberEmail::On, Some(address)) = (choice, seen) {
            self.keep_logged(&address);
        }
    }

    /// Keeps `address`, logging a refusal (the sign-in itself is not failed by it).
    fn keep_logged(&self, address: &str) {
        if let Err(why) = self.keep(address) {
            tracing::error!(target: "timtapper::tcg_plus", %why, "the TCG+ e-mail could not be remembered");
        }
    }

    /// Forgets the remembered address and the one the last sign-in saw.
    pub fn forget(&self) {
        self.seen.borrow_mut().take();
        if let Err(why) = self.store.forget() {
            tracing::error!(target: "timtapper::tcg_plus", %why, "the remembered TCG+ e-mail could not be forgotten");
        }
    }

    /// Notes the address a sign-in saw (none keeps what was noted before).
    pub fn note_seen(&self, address: Option<String>) {
        if address.is_some() {
            *self.seen.borrow_mut() = address;
        }
    }

    /// The address the last sign-in saw, if any.
    #[must_use]
    pub fn seen(&self) -> Option<String> {
        self.seen.borrow().clone()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// A secret store in memory: one value, as the platform's store holds one name.
    #[derive(Default)]
    struct Memory(RefCell<Option<String>>);

    impl Secrets for Memory {
        fn load(&self) -> Result<Option<String>, String> {
            Ok(self.0.borrow().clone())
        }

        fn save(&self, value: &str) -> Result<(), String> {
            *self.0.borrow_mut() = Some(value.to_owned());
            Ok(())
        }

        fn forget(&self) -> Result<(), String> {
            self.0.borrow_mut().take();
            Ok(())
        }
    }

    fn fixture() -> (RememberedEmail, Rc<Memory>) {
        let memory = Rc::new(Memory::default());
        (RememberedEmail::new(memory.clone()), memory)
    }

    #[test]
    fn a_sign_in_that_is_not_remembered_keeps_nothing_but_the_seen_address() {
        let (email, memory) = fixture();
        email.after_sign_in(Some("fan@example.test".into()), RememberEmail::Off);
        assert_eq!(memory.0.borrow().as_deref(), None, "the store keeps nothing");
        assert_eq!(email.seen().as_deref(), Some("fan@example.test"));
    }

    #[test]
    fn a_remembered_sign_in_keeps_the_address_and_the_next_one_fills_it() {
        let (email, _) = fixture();
        email.after_sign_in(Some("fan@example.test".into()), RememberEmail::On);
        assert_eq!(email.remembered().as_deref(), Some("fan@example.test"));
    }

    #[test]
    fn turning_it_on_after_a_sign_in_keeps_the_address_that_sign_in_saw() {
        let (email, _) = fixture();
        email.after_sign_in(Some("fan@example.test".into()), RememberEmail::Off);
        assert_eq!(email.remembered(), None);
        email.apply(RememberEmail::On);
        assert_eq!(email.remembered().as_deref(), Some("fan@example.test"));
    }

    #[test]
    fn turning_it_off_forgets_both_the_kept_and_the_seen_address() {
        let (email, memory) = fixture();
        email.after_sign_in(Some("fan@example.test".into()), RememberEmail::On);
        email.apply(RememberEmail::Off);
        assert_eq!(*memory.0.borrow(), None);
        assert_eq!(email.seen(), None);
    }

    #[test]
    fn a_sign_in_that_sees_no_address_keeps_the_earlier_one() {
        let (email, _) = fixture();
        email.after_sign_in(Some("fan@example.test".into()), RememberEmail::Off);
        email.after_sign_in(None, RememberEmail::Off);
        assert_eq!(email.seen().as_deref(), Some("fan@example.test"));
    }
}
