//! The website's directory. Only the rename of index.json publishes a build.
//! A cut connection can leave an unlisted archive or a temporary file.
use super::{Host, Steps, pipe};
use anyhow::{Context, Result, ensure};
use baylee_update::{
    sign,
    staging::{Index, Package, Pin, build},
};
use sha2::{Digest as _, Sha256};
use std::collections::BTreeSet;

pub(super) const SITE: &str = "/var/lib/baylee-staging/desktop";

pub(super) struct Folder<'a> {
    pub host: &'a Host,
    pub path: &'a str,
}

impl Folder<'_> {
    fn at(&self, name: &str) -> String {
        format!("{}/{name}", self.path)
    }

    pub fn read(&self, name: &str) -> Result<Option<String>> {
        let path = self.at(name);
        if self.host.ask(&["test", "!", "-e", &path])?.is_some() {
            return Ok(None);
        }
        let text = self
            .host
            .must("reading staging metadata", &["head", "-c", "16385", &path])?;
        ensure!(text.len() <= 16384, "oversize staging record");
        Ok(Some(text))
    }

    fn digest(&self, name: &str, expected: &str) -> Result<()> {
        let hash = self.host.must(
            "checking the transfer",
            &["sha256sum", "--", &self.at(name)],
        )?;
        ensure!(
            hash.split_whitespace().next() == Some(expected),
            "incomplete transfer of {name}"
        );
        Ok(())
    }

    fn finish(&self, temp: &str, name: &str, sha256: &str) -> Result<()> {
        self.digest(temp, sha256)?;
        let from = self.at(temp);
        self.host
            .must("setting download permissions", &["chmod", "644", &from])?;
        self.host
            .must("publishing", &["mv", "-fT", "--", &from, &self.at(name)])?;
        Ok(())
    }

    pub fn write(&self, name: &str, text: &str) -> Result<()> {
        let temp = format!(".{name}.part");
        self.host
            .feed("writing staging metadata", &["tee", &self.at(&temp)], text)?;
        self.finish(&temp, name, &sign::hex_of(&Sha256::digest(text.as_bytes())))
    }

    pub fn receive(&self, from: std::process::Command, name: &str, digest: &str) -> Result<()> {
        let temp = format!(".{name}.part");
        pipe(
            "sending desktop package",
            from,
            self.host.command(&["tee", &self.at(&temp)]),
        )?;
        self.finish(&temp, name, digest)
    }

    pub fn present(&self, package: &Package) -> Result<bool> {
        let size = self
            .host
            .ask(&["stat", "-c", "%s", "--", &self.at(&package.file)])?;
        if size.and_then(|s| s.parse().ok()) != Some(package.size) {
            return Ok(false);
        }
        let hash = self.host.must(
            "checking the existing package",
            &["sha256sum", "--", &self.at(&package.file)],
        )?;
        Ok(hash.split_whitespace().next() == Some(&package.sha256))
    }

    /// Keep the previous two inventories privately for cleanup. Never use
    /// directory entries as paths to remove without checking their shape.
    fn prune(&self, pin: Pin, newest: &Index) -> Result<()> {
        let list = self
            .host
            .must("listing builds", &["ls", "-1A", "--", self.path])?;
        let mut history: Vec<_> = list
            .lines()
            .filter_map(|name| {
                let number = name
                    .strip_prefix(".index-")?
                    .strip_suffix(".json")?
                    .parse::<u64>()
                    .ok()?;
                Some((number, name))
            })
            .collect();
        history.sort_unstable_by(|a, b| b.cmp(a));
        let mut keep = BTreeSet::new();
        let mut add = |index: &Index| keep.extend(index.packages.iter().map(|p| p.file.clone()));
        add(newest);
        let mut remove = Vec::new();
        for (i, (_, name)) in history.iter().enumerate() {
            if i < 2 {
                let text = self.read(name)?.context("missing staging history")?;
                add(&pin.verify(text.as_bytes())?);
            } else {
                remove.push(self.at(name));
            }
        }
        for name in list.lines() {
            let abandoned = name
                .strip_prefix('.')
                .and_then(|n| n.strip_suffix(".part"))
                .is_some_and(archive);
            if abandoned || (archive(name) && !keep.contains(name)) {
                remove.push(self.at(name));
            }
        }
        if !remove.is_empty() {
            let mut words = vec!["rm", "-f", "--"];
            words.extend(remove.iter().map(String::as_str));
            self.host.must("retiring old builds", &words)?;
        }
        Ok(())
    }

    pub fn publish(
        &self,
        source: &Self,
        pin: Pin,
        previous: Option<&str>,
        text: &str,
        steps: &mut Steps,
    ) -> Result<()> {
        let index = pin.verify(text.as_bytes())?;
        let old = previous.map(|s| pin.verify(s.as_bytes())).transpose()?;
        ensure!(
            self.read("index.json")?.as_deref() == previous,
            "a different push published first"
        );
        if let (Some(old), Some(text)) = (&old, previous) {
            let (last, _) = build(&old.version).context("old build")?;
            ensure!(
                build(&index.version).is_some_and(|(n, _)| n > last),
                "stale staging build"
            );
            self.write(&format!(".index-{last}.json"), text)?;
        }
        for p in &index.packages {
            if old.as_ref().and_then(|i| i.package(&p.target)) == Some(p) {
                self.digest(&p.file, &p.sha256)?;
                continue;
            }
            steps.run(&format!("send {}", p.target), || {
                self.receive(
                    source.host.command(&["cat", "--", &source.at(&p.file)]),
                    &p.file,
                    &p.sha256,
                )
            })?;
        }
        steps.run("publish desktop index", || self.write("index.json", text))?;
        steps.run("keep three desktop builds", || self.prune(pin, &index))
    }
}

fn archive(name: &str) -> bool {
    use baylee_update::staging::{LINUX, MAC};
    let Some(rest) = name.strip_prefix("baylee-staging-") else {
        return false;
    };
    [(LINUX, "tar.gz"), (MAC, "zip")]
        .iter()
        .any(|(target, suffix)| {
            rest.strip_suffix(&format!("-{target}.{suffix}"))
                .and_then(build)
                .is_some()
        })
}
