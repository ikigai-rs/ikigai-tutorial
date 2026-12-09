//! The code taught by "A space that changes while it runs", section "A swappable space":
//! ikigai-core 0.5.11's [`Swappable`], a space with a fixed name whose doors a host builds in
//! Rust and replaces in one call.
//!
//! A [`DynamicSpace`](ikigai_core::DynamicSpace) is a swappable space whose next doors come
//! from a declaration. This module has no declaration: the host builds each set of doors
//! itself ([`titles`]) and calls [`Swappable::swap`].

use std::sync::{Arc, Mutex};

use futures::executor::block_on;
use ikigai_core::{
    Capability, EndpointSpace, Error, Exact, Fallback, FixedClock, FnEndpoint, Invocation, Kernel,
    ReprType, Representation, Request, Space, SwapStatus, Swappable,
};
use ikigai_vocab::TurtleRenderer;

/// The one name the swappable space answers: Part I's `title`.
pub use hello_camel::TITLE;

/// The fixed layer's composite, Part I's `camel-title`, which reads [`TITLE`] through the kernel.
pub const CAMEL_TITLE: &str = "urn:iki:tutorial:camel-title";

/// The instant the host's clock is stopped at, so a swap's time is the same on every run.
pub const NOW: u64 = 1_765_000_000_000;

// ANCHOR: titles
/// A set of doors built in Rust: one door, [`TITLE`], answering `text`, cacheable.
pub fn titles(text: &'static str) -> Arc<dyn Space> {
    let title = FnEndpoint::new("title", move |_: &Invocation<'_>| {
        Ok(Representation::new(
            ReprType::new("text/plain").with_param("charset", "utf-8"),
            text.as_bytes().to_vec(),
        )
        .cacheable())
    });
    Arc::new(EndpointSpace::new().bind(Exact::new(TITLE), title))
}
// ANCHOR_END: titles

/// A host with a swappable space in its root, and what its swap observer has heard.
pub struct SwapHost {
    /// The kernel every listing asks.
    pub kernel: Arc<Kernel>,
    /// The swappable space, to swap and to read the status of.
    pub space: Arc<Swappable>,
    /// Every swap the kernel's observer was told about, in the order it was told.
    pub heard: Arc<Mutex<Vec<SwapStatus>>>,
}

impl SwapHost {
    // ANCHOR: start
    /// A root of two layers: `camel-title` in a fixed space, then a swappable space called
    /// `name` holding `first`. The kernel's swap observer keeps each swap's status.
    pub fn start(name: &str, first: Arc<dyn Space>) -> SwapHost {
        let space = Arc::new(Swappable::new(name).with_initial(first));
        let fixed = EndpointSpace::new().bind(Exact::new(CAMEL_TITLE), hello_camel::camel_title());
        let root = Fallback::new(vec![Arc::new(fixed), Arc::clone(&space) as Arc<dyn Space>]);
        let kernel = Kernel::with_meta_renderer(Arc::new(root), Arc::new(TurtleRenderer))
            .with_clock(Arc::new(FixedClock::at(NOW)));

        // One observer per kernel, called after each swap, outside every lock. It must not
        // block: a real host hands the status to its log and returns.
        let heard = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&heard);
        kernel.set_swap_observer(Arc::new(move |event| {
            log.lock().expect("the log").push(event.status);
        }));
        SwapHost {
            kernel: Arc::new(kernel),
            space,
            heard,
        }
    }
    // ANCHOR_END: start

    /// `Source` of `iri` under root, its answer as text.
    pub fn read(&self, iri: &str) -> Result<String, Error> {
        let answer = block_on(
            self.kernel
                .issue(crate::source(iri, &[]), &Capability::root()),
        )?;
        Ok(String::from_utf8_lossy(&answer.bytes).into_owned())
    }

    /// Whether a `Source` of `iri`, under root, would be served from the cache now.
    pub fn is_cached(&self, iri: &str) -> bool {
        let request: Request = crate::source(iri, &[]);
        self.kernel.is_cached(&request, &Capability::root())
    }
}
