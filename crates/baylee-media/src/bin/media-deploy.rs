//! Read-only preflight for the public media branch. The signing key and
//! publication token are both absent. Only the exact reviewed parent and a
//! yes/no decision are passed to the later jobs.
#![forbid(unsafe_code)]

use baylee_media::{Catalog, MAX_SIGNED_BYTES, PLANE_CATALOG, baseline, hex, verify_release};
use std::{error::Error, process::Command, str};

const BRANCH: &str = "refs/heads/media-v1";
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    if std::env::args_os().count() != 1 {
        return Err("usage: media-deploy".into());
    }
    let remote = Command::new("git")
        .args(["ls-remote", "--refs", "--exit-code", "origin", BRANCH])
        .output()?;
    let parent = match remote.status.code() {
        Some(0) => Some(parse_ref(str::from_utf8(&remote.stdout)?)?),
        // ls-remote --exit-code reserves 2 for a successful lookup without
        // a matching ref. A transport failure never authorizes a first push.
        Some(2) if remote.stdout.is_empty() => None,
        _ => return Err("cannot determine previous media branch".into()),
    };
    let previous = parent.map(read_previous).transpose()?;
    let publish = should_publish(previous.as_ref(), baseline())?;
    println!("parent={}", parent.unwrap_or_default());
    println!("publish={publish}");
    Ok(())
}

fn parse_ref(line: &str) -> Result<&str> {
    let (oid, reference) = line.split_once('\t').ok_or("missing media branch")?;
    if reference.strip_suffix('\n') != Some(BRANCH)
        || oid.len() != 40
        || !oid.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err("unexpected media branch response".into());
    }
    Ok(oid)
}

fn git(args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("git").args(args).output()?;
    if !output.status.success() {
        return Err("cannot inspect existing media branch".into());
    }
    Ok(output.stdout)
}

fn read_previous(parent: &str) -> Result<Catalog> {
    // Fetch the tree and catalog at the pinned commit, without fetching a
    // growing archive of old video blobs or checking out any remote files.
    let filter = format!("--filter=blob:limit={}", MAX_SIGNED_BYTES + 1);
    git(&["fetch", "--depth=1", "--no-tags", &filter, "origin", parent])?;
    let tree = git(&["ls-tree", parent])?;
    let tree = str::from_utf8(&tree)?;
    let legacy = read_catalog(parent, "catalog.bin")?;
    let planes = tree
        .lines()
        .any(|line| {
            line.split_once('\t')
                .is_some_and(|(_, name)| name == PLANE_CATALOG)
        })
        .then(|| read_catalog(parent, PLANE_CATALOG))
        .transpose()?;
    let catalog = pair(legacy, planes)?;
    let catalog = if tree.lines().any(|line| {
        line.split_once('\t')
            .is_some_and(|(_, name)| name == baylee_media::STICKER_CATALOG)
    }) {
        let full = read_catalog(parent, baylee_media::STICKER_CATALOG)?;
        if full.without_stickers() != catalog {
            return Err("inconsistent signed sticker catalog".into());
        }
        full
    } else {
        catalog
    };
    check_tree(tree, &catalog)?;
    Ok(catalog)
}

fn read_catalog(parent: &str, name: &str) -> Result<Catalog> {
    let blob = format!("{parent}:{name}");
    let size = git(&["cat-file", "-s", &blob])?;
    if str::from_utf8(&size)?.trim().parse::<usize>()? > MAX_SIGNED_BYTES {
        return Err("oversized previous media catalog".into());
    }
    Ok(verify_release(&git(&["cat-file", "blob", &blob])?)?)
}

fn pair(legacy: Catalog, planes: Option<Catalog>) -> Result<Catalog> {
    match planes {
        Some(full)
            if full.stickers.is_empty() && !full.planes.is_empty() && full.legacy() == legacy =>
        {
            Ok(full)
        }
        None if legacy.planes.is_empty() => Ok(legacy),
        _ => Err("inconsistent signed media catalogs".into()),
    }
}

fn check_tree(tree: &str, catalog: &Catalog) -> Result<()> {
    let mut names = std::collections::BTreeSet::new();
    for line in tree.lines() {
        let (mode, name) = line.split_once('\t').ok_or("invalid media tree")?;
        if !mode.starts_with("100644 blob ") || !names.insert(name) {
            return Err("unexpected media branch entry".into());
        }
        if name != "catalog.bin" && name != PLANE_CATALOG && name != baylee_media::STICKER_CATALOG {
            let (digest, ext) = name.split_once('.').ok_or("invalid public file")?;
            if !matches!(ext, "avif" | "mp4")
                || digest.len() != 64
                || !digest
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            {
                return Err("unexpected public file".into());
            }
        }
    }
    if !names.contains("catalog.bin") || names.contains(PLANE_CATALOG) == catalog.planes.is_empty()
    {
        return Err("missing previous catalog".into());
    }
    for (i, scene) in catalog.scenes.iter().enumerate() {
        let ext = if i.is_multiple_of(2) { "avif" } else { "mp4" };
        let filename = format!("{}.{ext}", hex(&scene.digest));
        if !names.contains(filename.as_str()) {
            return Err("incomplete previous media branch".into());
        }
    }
    Ok(())
}

fn should_publish(previous: Option<&Catalog>, approved: &Catalog) -> Result<bool> {
    let Some(previous) = previous else {
        return Ok(true);
    };
    if previous == approved {
        return Ok(false);
    }
    if approved.revision <= previous.revision {
        return Err("refusing media rollback or changed content without a revision bump".into());
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;

    #[test]
    fn workflow_isolates_the_seed_from_builds_and_writes() {
        let workflow = include_str!("../../../../.github/workflows/media.yml");
        let (build, rest) = workflow.split_once("\n  sign:\n").unwrap();
        let (sign, deploy) = rest.split_once("\n  deploy:\n").unwrap();
        assert!(build.contains("github.repository == 'AceVik/baylee'"));
        assert!(build.contains("branches: [main]") && build.contains("paths:"));
        assert!(!build.contains("inputs:") && !build.contains("pull_request"));
        assert!(build.contains("target/tools/media-deploy"));
        assert!(build.contains("media/planes.tsv") && build.contains("cargo tools planes online"));
        assert!(build.contains("media/stickers.tsv"));
        assert!(build.contains("cargo tools stickers online"));
        assert!(deploy.contains("catalog.bin catalog-v2.bin"));
        assert!(sign.contains("environment: media"));
        assert!(sign.contains("secrets.BAYLEE_MEDIA_SIGNING_KEY"));
        assert!(sign.contains("run: tools/media-publish sign prepared"));
        assert!(deploy.contains("contents: write"));
        assert!(deploy.contains("push origin HEAD:refs/heads/media-v1"));
        assert!(!deploy.contains("--force") && !deploy.contains("media-publish"));
        assert_eq!(workflow.matches("contents: write").count(), 1);
        assert_eq!(workflow.matches("secrets.").count(), 1);
        for job in [build, sign, deploy] {
            assert!(job.contains("github.ref == 'refs/heads/main'"));
            assert!(job.contains("runs-on: ubuntu-24.04"));
        }
        for job in [sign, deploy] {
            assert!(!job.contains("actions/checkout") && !job.contains("cargo "));
        }
    }

    #[test]
    fn no_replacement_at_or_below_the_current_revision() {
        let mut old = baseline().clone();
        old.revision = 2;
        let mut next = old.clone();
        assert!(should_publish(None, &next).unwrap());
        assert!(!should_publish(Some(&old), &next).unwrap());
        next.scenes.swap(0, 2);
        assert!(should_publish(Some(&old), &next).is_err());
        next.revision = 1;
        assert!(should_publish(Some(&old), &next).is_err());
        next.revision = 3;
        assert!(should_publish(Some(&old), &next).unwrap());
    }

    #[test]
    fn outputs_accept_one_exact_commit_only() {
        let hash = "a".repeat(40);
        let valid = format!("{hash}\t{BRANCH}\n");
        assert_eq!(parse_ref(&valid).unwrap(), hash);
        assert!(parse_ref(&(valid.clone() + "publish=true\n")).is_err());
        assert!(parse_ref(&valid.replace("media-v1", "main")).is_err());
        assert!(parse_ref(&valid.replacen('a', "-", 1)).is_err());
        assert!(parse_ref("").is_err());
    }

    #[test]
    fn both_signed_catalogs_must_cover_the_same_revision() {
        let current = baseline().clone();
        let legacy = current.legacy();
        assert_eq!(pair(legacy.clone(), None).unwrap(), legacy);
        assert_eq!(
            pair(legacy.clone(), Some(current.clone())).unwrap(),
            current
        );
        assert!(pair(current.clone(), None).is_err());
        assert!(pair(legacy.clone(), Some(legacy.clone())).is_err());
        let mut changed = current;
        changed.revision += 1;
        assert!(pair(legacy, Some(changed)).is_err());
    }

    #[test]
    fn retain_old_movies_but_never_inherit_links_or_other_files() {
        let catalog = baseline();
        let mut tree = String::new();
        for (i, scene) in catalog.scenes.iter().enumerate() {
            let ext = if i.is_multiple_of(2) { "avif" } else { "mp4" };
            writeln!(tree, "100644 blob oid\t{}.{ext}", hex(&scene.digest)).unwrap();
        }
        assert!(check_tree(&tree, catalog).is_err());
        tree.push_str("100644 blob oid\tcatalog.bin\n");
        check_tree(&tree, &catalog.legacy()).unwrap();
        assert!(check_tree(&tree, catalog).is_err());
        writeln!(tree, "100644 blob oid\t{PLANE_CATALOG}").unwrap();
        check_tree(&tree, catalog).unwrap();
        writeln!(tree, "100644 blob oid\t{}.mp4", "0".repeat(64)).unwrap();
        check_tree(&tree, catalog).unwrap();
        assert!(check_tree(&tree.replacen("100644", "120000", 1), catalog).is_err());
        assert!(check_tree(&tree.replace(".mp4", ".bin"), catalog).is_err());
        assert!(check_tree(&tree.replace(".avif", ".mp4"), catalog).is_err());
    }
}
