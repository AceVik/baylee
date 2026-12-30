//! How far the import of a gateway's decks has come.
use crate::{Endpoint, Error, clerk::wire::Crosses, decks::ImportedVersion};
use uuid::Uuid;

/// Private cursor. Drop it on logout, cancellation or change of gateway.
/// Restarting skips already published source generations.
#[derive(Default)]
pub struct GatewayDeckImport {
    pub(crate) binding: Option<(Endpoint, Uuid, String, u64)>,
    #[cfg(feature = "client")]
    pub(crate) connection: Option<crate::GatewayHttp>,
    pub(crate) local: Option<Uuid>,
    pub(crate) after: Option<Uuid>,
    pub(crate) current: Option<Reading>,
    pub(crate) scanned: usize,
    pub(crate) imported: usize,
    pub(crate) done: bool,
}

pub(crate) struct Reading {
    pub(crate) id: Uuid,
    pub(crate) generation: [u8; 32],
    pub(crate) head: u64,
    pub(crate) marker: [u8; 32],
    pub(crate) versions: Vec<ImportedVersion>,
}

crate::clerk::wire::record!(Reading {
    id: Uuid,
    generation: [u8; 32],
    head: u64,
    marker: [u8; 32],
    versions: Vec<ImportedVersion>,
});

/// The connection is left behind: the next step makes one for the gateway the
/// cursor is bound to.
impl Crosses for GatewayDeckImport {
    type Wire = ImportWire;
    fn out(self) -> ImportWire {
        let Self {
            binding,
            #[cfg(feature = "client")]
                connection: _,
            local,
            after,
            current,
            scanned,
            imported,
            done,
        } = self;
        let binding = binding
            .map(|(central, own, gateway, epoch)| (Crosses::out(central), own, gateway, epoch));
        let current = current.map(Crosses::out);
        (binding, local, after, current, scanned, imported, done)
    }
    fn back(wire: ImportWire) -> Result<Self, Error> {
        let (binding, local, after, current, scanned, imported, done) = wire;
        let binding = binding
            .map(|(central, own, gateway, epoch)| {
                Ok::<_, Error>((Crosses::back(central)?, own, gateway, epoch))
            })
            .transpose()?;
        Ok(Self {
            binding,
            #[cfg(feature = "client")]
            connection: None,
            local,
            after,
            current: current.map(Crosses::back).transpose()?,
            scanned,
            imported,
            done,
        })
    }
}

pub(crate) type ImportWire = (
    Option<(<Endpoint as Crosses>::Wire, Uuid, String, u64)>,
    Option<Uuid>,
    Option<Uuid>,
    Option<<Reading as Crosses>::Wire>,
    usize,
    usize,
    bool,
);

impl GatewayDeckImport {
    /// Complete source decks inspected, including previously migrated ones.
    #[must_use]
    pub const fn scanned_decks(&self) -> usize {
        self.scanned
    }
    /// Decks created or advanced in the Central library.
    #[must_use]
    pub const fn imported_decks(&self) -> usize {
        self.imported
    }
}
