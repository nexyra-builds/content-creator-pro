//! CC-08 / CC-50. Deliver Finder documents to the editor's guarded Open path.
//!
//! Winit reserves no NSApplicationDelegate. This narrow AppKit bridge follows
//! its documented custom-delegate integration and leaves lifecycle events to
//! winit. No document I/O or editor mutation takes place in the callback.
#![allow(unsafe_code)]

use std::{
    collections::VecDeque, ffi::CStr, os::unix::ffi::OsStrExt, path::PathBuf, sync::Mutex,
    task::Poll,
};

use iced_futures::futures::{future::poll_fn, task::AtomicWaker};
use objc2::{
    declare_class, msg_send_id, mutability, rc::Retained, runtime::ProtocolObject, ClassType,
    DeclaredClass,
};
use objc2_app_kit::{NSApplication, NSApplicationDelegate};
use objc2_foundation::{MainThreadMarker, NSArray, NSObject, NSObjectProtocol, NSURL};

static PENDING: Mutex<VecDeque<PathBuf>> = Mutex::new(VecDeque::new());
static WAITER: AtomicWaker = AtomicWaker::new();

declare_class!(
    struct DocumentDelegate;

    // SAFETY: This NSObject subclass is created and invoked only on AppKit's
    // main thread. It owns no Objective-C instance state or borrowed objects.
    unsafe impl ClassType for DocumentDelegate {
        type Super = NSObject;
        type Mutability = mutability::MainThreadOnly;
        const NAME: &'static str = "CCProDocumentActivationDelegate";
    }
    impl DeclaredClass for DocumentDelegate {}
    unsafe impl NSObjectProtocol for DocumentDelegate {}
    unsafe impl NSApplicationDelegate for DocumentDelegate {
        #[method(application:openURLs:)]
        fn open_urls(&self, _application: &NSApplication, urls: &NSArray<NSURL>) {
            let mut pending = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            for url in urls {
                // SAFETY: AppKit supplies live NSURL instances. File-system
                // bytes are copied while each URL and its representation live;
                // remote URL schemes never reach the local project opener.
                if unsafe { url.isFileURL() } {
                    let bytes = unsafe { CStr::from_ptr(url.fileSystemRepresentation().as_ptr()) };
                    let path = PathBuf::from(std::ffi::OsStr::from_bytes(bytes.to_bytes()));
                    if !pending.contains(&path) {
                        pending.push_back(path);
                    }
                }
            }
            drop(pending);
            WAITER.wake();
        }
    }
);

/// Retains the main-thread document delegate through the event loop lifetime.
pub(crate) struct Delegate {
    _retained: Retained<DocumentDelegate>,
}

impl std::fmt::Debug for Delegate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Delegate").finish_non_exhaustive()
    }
}

/// Attach only after winit creates its event loop; preserve an existing delegate.
pub(crate) fn install() -> Option<Delegate> {
    let mtm = MainThreadMarker::new()?;
    let app = NSApplication::sharedApplication(mtm);
    // SAFETY: The application is main-thread confined and initialized by winit.
    if unsafe { app.delegate() }.is_some() {
        log::warn!("An existing application delegate owns native document activation");
        return None;
    }
    // SAFETY: NSObject's designated initializer creates our stateless subclass.
    let delegate: Retained<DocumentDelegate> =
        unsafe { msg_send_id![super(mtm.alloc::<DocumentDelegate>().set_ivars(())), init] };
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    Some(Delegate {
        _retained: delegate,
    })
}

/// Wait for one local Finder document. Keep a single consumer armed; queued
/// paths survive initial startup, a busy editor and cancelled subscriptions.
pub async fn next_path() -> PathBuf {
    poll_fn(|cx| {
        // Register before inspecting the queue so an arrival cannot be lost
        // between an empty check and installing the wake-up target.
        WAITER.register(cx.waker());
        let mut pending = PENDING
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        pending.pop_front().map_or(Poll::Pending, Poll::Ready)
    })
    .await
}
