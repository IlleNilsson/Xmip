//! One linked transport's far end, and the Send Port that reaches it, as
//! `far_ends.rs`'s `standing!` writes each: its address and settings, what
//! it is sent, the secret its Send Port names, and whether its far end is
//! held to the name it took the document under (`named`).

use xmip_transport::FarEnd;

use super::DOCUMENT;

/// One linked transport's far end, and the Send Port that reaches it.
pub(crate) struct Standing {
    /// The Send Port's name, the transport's own.
    pub(crate) name: &'static str,
    pub(crate) far: Box<dyn FarEnd>,
    /// The Send Location's address.
    pub(crate) address: String,
    /// Its settings, each a name and its value as TOML writes it.
    pub(crate) settings: Vec<(&'static str, String)>,
    /// Whether the far end hands what it took only once its connection is
    /// let go, which a node keeps in its pool until it stops.
    pub(crate) at_close: bool,
    /// What it is sent, and its far end takes: [`DOCUMENT`], or what its
    /// protocol carries whole where it carries a shape of its own.
    pub(crate) document: &'static str,
    /// The secret its Send Port names, and the value it holds, which its
    /// far end checks, where it checks one (`secured.rs`).
    pub(crate) secret: Option<(String, String)>,
    /// Whether its far end's origin names what it took, and so must name
    /// it as the file its document was dropped as ([`Standing::file`]): a
    /// technology that names what it writes, `named` closing its
    /// `standing!` list.
    pub(crate) named: bool,
}

impl Standing {
    /// `far`, reached at `address` with `settings`, each `{far}` in them its
    /// address.
    pub(crate) fn new(
        name: &'static str,
        far: Box<dyn FarEnd>,
        address: &str,
        settings: &[(&'static str, &str)],
        at_close: bool,
    ) -> Self {
        let reached = |text: &str| text.replace("{far}", far.address());
        let address = reached(address);
        let settings = settings
            .iter()
            .map(|(key, value)| (*key, reached(value)))
            .collect();
        Self {
            name,
            far,
            address,
            settings,
            at_close,
            document: DOCUMENT,
            secret: None,
            named: false,
        }
    }

    /// Sent `document` in place of [`DOCUMENT`].
    pub(super) const fn sent(mut self, document: &'static str) -> Self {
        self.document = document;
        self
    }

    /// Its far end checking `value`, which its Send Port presents as the
    /// secret `linked.<name>`.
    pub(super) fn secured(mut self, value: &str) -> Self {
        self.secret = Some((format!("linked.{}", self.name), value.to_string()));
        self
    }

    /// The file its document is dropped into the node as, which its
    /// Subscription takes by name: `probe.xml` for [`DOCUMENT`], which
    /// every far end taking it shares, and its own name else.
    pub(crate) fn file(&self) -> String {
        if self.document == DOCUMENT {
            "probe.xml".to_string()
        } else {
            format!("{}.probe", self.name)
        }
    }
}
