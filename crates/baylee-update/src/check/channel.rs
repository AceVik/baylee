//! No asset URLs, keys or alternate channels come from the network.
use super::{Checker, Context, Files, Manners, Offer, Outcome, Pin, Sink, agent};
use crate::apply::{self, Claim, Install};
use crate::download::Control;
use crate::release::Asset;
use crate::staging::{self, Index};
use std::{fs, io, sync::Arc};

const SITE: &str = "https://staging.home.baylee.app/desktop";
const MAX_INDEX: u64 = 16 * 1024;

impl Checker {
    /// A separate constructor, so neither the reply nor a gateway hint can
    /// turn a GitHub check into a staging check or the other way round.
    #[must_use]
    pub fn staging(pin: Pin, version: &str, control: Arc<Control>) -> Self {
        let mut checker = Self::with_control(SITE, version, control);
        checker.staging = Some(pin);
        checker.agent = agent(checker.tuning.stall, true);
        checker
    }

    pub(crate) fn is_staging(&self) -> bool {
        self.staging.is_some()
    }

    fn inventory(&mut self, pin: Pin, page: &str, harness: bool) -> io::Result<Index> {
        self.requests += 1;
        let mut response = self
            .agent
            .get(page)
            .config()
            .timeout_global(Some(self.tuning.list_within))
            .build()
            .header("User-Agent", &self.user_agent)
            .call()
            .map_err(io::Error::other)?;
        if response.status().as_u16() != 200 {
            return Err(io::Error::other(format!(
                "staging index: {}",
                response.status()
            )));
        }
        let bytes = response
            .body_mut()
            .with_config()
            .limit(MAX_INDEX)
            .read_to_vec()
            .map_err(io::Error::other)?;
        pin.verify_for(&bytes, harness)
    }

    pub(super) fn check_staging(
        &mut self,
        context: &Context,
        pin: Pin,
        report: Sink<'_>,
    ) -> Outcome {
        let unknown = |why: &str| Outcome::Unknown(why.into());
        if self.control.manners() != Manners::Free {
            return unknown("waiting for the lobby");
        }
        let Some((current, harness)) = staging::build(&context.current.to_string()) else {
            return unknown("no staging version");
        };
        let page = format!("{}/{}", self.api, staging::index_name(harness));
        let index = match self.inventory(pin, &page, harness) {
            Ok(index) => index,
            Err(error) => return Outcome::Unknown(error.to_string()),
        };
        let _ = report(super::Stage::OldStagingIndex(
            index.old_at(super::unix_now()),
        ));
        if let Ok(install) = &context.install
            && let Err(error) = remember(install, &index, current)
        {
            return Outcome::Unknown(error.to_string());
        }
        let Some(p) = index.package(&context.target) else {
            return unknown("staging has no package for this target");
        };
        if staging::build(&p.version).is_none_or(|(n, _)| n <= current) {
            return Outcome::UpToDate;
        }
        if self.control.manners() != Manners::Free {
            return unknown("waiting for the lobby");
        }
        let Ok(version) = p.version.parse() else {
            return unknown("invalid staging version");
        };
        let offer = Offer {
            version,
            tag: p.version.clone(),
            page,
            notes: Some(index.commit.clone()),
            published: None,
            files: Some(Files {
                archive: Asset {
                    name: p.file.clone(),
                    size: p.size,
                    browser_download_url: format!("{}/{}", self.api, p.file),
                },
                signature: None,
                checksum: None,
            }),
        };
        self.offer(context, &offer, Some(p), report)
    }
}

/// Another check could have seen a newer publication before this one
/// acquired the download lock.
pub(super) fn still_listed(install: &Install, package: &staging::Package) -> io::Result<()> {
    let index: Index =
        serde_json::from_slice(&fs::read(install.stage().join("staging-index.json"))?)
            .map_err(io::Error::other)?;
    if index.package(&package.target) != Some(package) {
        return Err(io::Error::other("staging offer superseded"));
    }
    Ok(())
}

/// A release tree renamed as a staging package has no matching build stamp.
pub(super) fn check_stamp(
    tree: &std::path::Path,
    install: &Install,
    version: &str,
) -> io::Result<()> {
    let root = if install.os == crate::plan::Os::MacOs {
        tree.join(staging::BUNDLE).join("Contents/Resources")
    } else {
        tree.to_owned()
    };
    if fs::read_to_string(root.join("staging-version"))
        .as_deref()
        .ok()
        != Some(version)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "wrong staging build stamp",
        ));
    }
    Ok(())
}

/// Persist the high water mark before downloading, even when our target
/// is absent. An identical index may resume. A torn record fails closed.
fn remember(install: &Install, index: &Index, current: u64) -> io::Result<()> {
    let bad = || io::Error::other("stale or conflicting staging index");
    let number = |i: &Index| staging::build(&i.version).map(|(n, _)| n).ok_or_else(bad);
    let next = number(index)?;
    if next < current || !staging::separate(install) {
        return Err(bad());
    }
    let stage = install.stage();
    let _claim = Claim::take(&stage)?;
    let path = stage.join("staging-index.json");
    match fs::read(&path) {
        Ok(bytes) => {
            let previous: Index = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
            if previous == *index {
                return Ok(());
            }
            if next <= number(&previous)? {
                return Err(bad());
            }
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
    }
    apply::write_json(&path, index)
}
