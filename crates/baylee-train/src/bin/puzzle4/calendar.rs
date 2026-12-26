//! Offline Daily/Weekly evaluation from trusted local evidence. The public
//! catalogue binds IDs to content but carries no playable position. The
//! operator's report supplies the Mana-AI identity absent from the package.

use anyhow::{Context as _, Result, ensure};
use baylee_challenges::Package;
use baylee_gamehost::Session;
use baylee_train::challenges::mana;
use baylee_train_ops::files::hex;
use central_api::challenges::{Challenge, Kind, Period, Publication, Response};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Source {
    Catalogue,
    Local,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    source: Source,
    at: i64,
    catalogue: Option<PathBuf>,
    daily: Option<Slot>,
    weekly: Option<Slot>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Slot {
    id: String,
    publication: PathBuf,
    report: PathBuf,
}

// Older reports lack a publication digest. Check the private deal identifier
// and proof count in memory only. The sidecar still needs a trusted source.
#[derive(Deserialize)]
struct Report {
    executor: String,
    kind: Kind,
    period: Period,
    seed: u64,
    proofs: usize,
    #[serde(default, deserialize_with = "present_digest")]
    publication_digest: Option<String>,
    mana_ai: Value,
    fresh_execution: bool,
    exact_replay: bool,
    policy_resumption: bool,
}

// Only an absent field denotes a legacy report. Reject an explicit null.
fn present_digest<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Option<String>, D::Error> {
    String::deserialize(input).map(Some)
}

pub(super) struct Task {
    source: Source,
    id: String,
    digest: String,
    period: Period,
    package: Package,
    mana: mana::Identity,
}

impl Task {
    pub(super) fn launch(&self) -> Result<Session> {
        self.mana.ensure_running()?;
        let mut game = Session::new(&self.package.preset).context("invalid challenge position")?;
        if let Some(payment) = self.mana.payment {
            game.set_mana_payment(payment);
        }
        Ok(game)
    }

    pub(super) fn details(&self) -> (String, Value) {
        (
            format!("{}-{}", self.period.kind.name(), self.id),
            json!({
                "source": self.source, "id": self.id, "digest": self.digest,
                "period": self.period, "target_turn": self.package.target_turn,
                "executor": self.package.executor, "mana_ai": self.mana.report(),
            }),
        )
    }
}

fn load<T: DeserializeOwned>(path: &Path) -> Result<T> {
    ensure!(path.is_file(), "expected a local calendar file");
    let mut bytes = Vec::new();
    File::open(path)?
        .take(central_api::MAX_WIRE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    // The Central decoder bounds the message and never echoes private JSON in errors.
    Ok(central_api::decode(&bytes)?)
}

struct Catalogue {
    now: i64,
    entries: Vec<Challenge>,
}

impl Catalogue {
    fn read(path: &Path) -> Result<Self> {
        let Response::Catalogue {
            now, challenges, ..
        } = load(path)?
        else {
            anyhow::bail!("expected a saved public catalogue");
        };
        Ok(Self {
            now,
            entries: challenges,
        })
    }

    fn check(&self, id: &str, publication: &Publication) -> Result<()> {
        let uuid = Uuid::parse_str(id).context("invalid challenge ID")?;
        ensure!(
            uuid.get_version_num() == 7
                && uuid.get_variant() == uuid::Variant::RFC4122
                && uuid.to_string() == id,
            "expected a canonical UUIDv7"
        );
        let period = publication.description.period;
        let mut matches = self
            .entries
            .iter()
            .filter(|entry| entry.id == *uuid.as_bytes() || entry.description.period == period);
        let entry = matches.next().context("missing catalogue entry")?;
        ensure!(
            matches.next().is_none()
                && entry.id == *uuid.as_bytes()
                && entry.description == publication.description
                && entry.digest == publication.digest
                && !entry.withdrawn
                && period.starts_at <= self.now,
            "calendar entry unavailable or inconsistent"
        );
        Ok(())
    }
}

impl Slot {
    fn task(&self, base: &Path, period: Period, catalogue: Option<&Catalogue>) -> Result<Task> {
        let publication: Publication =
            load(&base.join(&self.publication)).context("publication")?;
        ensure!(publication.description.period == period, "wrong UTC slot");
        let digest = hex(&publication.digest);
        let source = if let Some(index) = catalogue {
            index.check(&self.id, &publication)?;
            Source::Catalogue
        } else {
            ensure!(self.id == digest, "wrong local publication digest");
            Source::Local
        };
        // Verify the canonical digest, certificate, schema, frozen house and
        // exact local executor. Never substitute the executor from the input.
        let package = Package::from_publication(&publication)?;
        let report: Report = load(&base.join(&self.report)).context("certification report")?;
        let mana = mana::Identity::of(mana::payment());
        ensure!(
            report
                .publication_digest
                .as_ref()
                .is_none_or(|value| *value == digest),
            "certification report refers to a different publication"
        );
        ensure!(
            report.executor == package.executor
                && report.period == period
                && report.kind == period.kind
                && report.seed == package.preset.seed
                && report.proofs == publication.certificate.witnesses.len()
                && report.fresh_execution
                && report.exact_replay
                && report.policy_resumption,
            "inconsistent challenge certification report"
        );
        ensure!(
            report.mana_ai == mana.report(),
            "incompatible certified Mana-AI"
        );
        Ok(Task {
            source,
            id: self.id.clone(),
            digest,
            period,
            package,
            mana,
        })
    }
}

pub(super) fn read(path: &Path) -> Result<Vec<Task>> {
    let base = path
        .parent()
        .context("missing calendar manifest directory")?;
    let manifest: Manifest = load(path).context("calendar manifest")?;
    let catalogue = match (manifest.source, manifest.catalogue) {
        (Source::Catalogue, Some(file)) => Some(Catalogue::read(&base.join(file))?),
        (Source::Local, None) => None,
        _ => anyhow::bail!("calendar source and catalogue disagree"),
    };
    let mut tasks = Vec::new();
    for (kind, slot) in [
        (Kind::Daily, manifest.daily),
        (Kind::Weekly, manifest.weekly),
    ] {
        if let Some(slot) = slot {
            let period = Period::containing(kind, manifest.at)?;
            tasks.push(
                slot.task(base, period, catalogue.as_ref())
                    .context(kind.name())?,
            );
        }
    }
    ensure!(!tasks.is_empty(), "expected at least one Daily or Weekly");
    Ok(tasks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_cards::decks::{DeckCard, LoadedDeck, by_name, preset_for};
    use baylee_core::preset::{AIProfile, HouseRules, SeatController};
    use central_api::challenges::{Certificate, Description, SolutionFamily, Witness, Words};
    use std::fs;

    const AT: i64 = 1_798_243_200;

    #[test]
    fn calendar_cannot_export_traces_or_mix_in_authored_positions() {
        use clap::Parser as _;
        let args = ["puzzle4", "--model=net", "--out=new", "--calendar=manifest"];
        assert!(crate::Args::try_parse_from(args).is_ok());
        for flag in ["--traces", "--authored", "--timing-pairs=pairs"] {
            assert!(crate::Args::try_parse_from(args.into_iter().chain([flag])).is_err());
        }
    }

    // Wire fixture only. No generator, witness records, trained player or Central access.
    fn fixture(period: Period) -> Result<Publication> {
        let deck = LoadedDeck {
            name: "fixture".into(),
            main: vec![DeckCard::plain(by_name("Plains").unwrap()); 20],
            commanders: Vec::new(),
            sideboard: Vec::new(),
        };
        let mut preset = preset_for(1, &deck, &deck);
        preset.seats[0].controller = SeatController::Open;
        preset.seats[1].controller = SeatController::Ai(AIProfile {
            foresight: 0,
            ..AIProfile::STEADY
        });
        preset.house_rules = HouseRules {
            challenge_policy_seed: Some(2),
            decision_timeout_secs: 0,
            reconnect_window_secs: 0,
            time_extension_votes: false,
            ..HouseRules::default()
        };
        let package = Package {
            schema: 1,
            executor: baylee_challenges::executor().into(),
            preset,
            target_turn: 1,
        };
        let words = Words {
            en: "fixture".into(),
            de: "fixture".into(),
        };
        let mut publication = Publication {
            description: Description {
                period,
                title: words.clone(),
                instructions: words.clone(),
                deck: "20 Plains".into(),
                executor: package.executor.clone(),
                target_turn: package.target_turn,
                expected_minutes: 10,
            },
            hints: [words.clone(), words],
            package: package.encode()?,
            certificate: Certificate {
                validator: "test".into(),
                witnesses: [
                    SolutionFamily::Combat,
                    SolutionFamily::DirectDamage,
                    SolutionFamily::Combat,
                ]
                .into_iter()
                .zip(1..)
                .map(|(family, n)| Witness {
                    family,
                    record_digest: [n; 32],
                    strategy_digest: [n; 32],
                })
                .collect(),
            },
            digest: [0; 32],
        };
        publication.digest = publication.calculated_digest()?;
        Ok(publication)
    }

    #[test]
    fn local_execution_requires_exact_slot_digest_and_certified_mana() -> Result<()> {
        let root = tempfile::tempdir()?;
        let save = |name: &str, data: &Value| fs::write(root.path().join(name), data.to_string());
        let path = root.path().join("manifest.json");
        let period = Period::containing(Kind::Weekly, AT)?;
        let mut publication = fixture(period)?;
        let mut report = json!({
            "executor": publication.description.executor, "kind": "weekly", "period": period,
            "seed": 1, "proofs": 3,
            "mana_ai": mana::Identity::of(mana::payment()).report(), "fresh_execution": true,
            "exact_replay": true, "policy_resumption": true,
        });
        let mut manifest = json!({
            "at": AT, "source":"local", "weekly": {
                "id":hex(&publication.digest), "publication":"publication.json", "report":"report.json",
            }
        });
        save("manifest.json", &manifest)?;
        save("report.json", &report)?;
        save("publication.json", &serde_json::to_value(&publication)?)?;
        let tasks = read(&path)?;
        assert_eq!(tasks.len(), 1);
        assert!(tasks[0].launch()?.is_challenge());
        let (_, details) = tasks[0].details();
        assert_eq!(details["source"], "local");
        assert!(!details.to_string().contains("fixture"));
        let puzzle = crate::Puzzle::Calendar(Box::new(tasks.into_iter().next().unwrap()));
        assert!(!puzzle.verify(&[baylee_engine::choice::PlayerAction::Concede])?);
        report["publication_digest"] = json!(hex(&[0; 32]));
        save("report.json", &report)?;
        assert!(read(&path).is_err());
        report["publication_digest"] = Value::Null;
        save("report.json", &report)?;
        assert!(read(&path).is_err());
        report["publication_digest"] = json!(hex(&publication.digest));
        save("report.json", &report)?;
        assert!(read(&path).is_ok());
        manifest["at"] = json!(period.ends_at);
        save("manifest.json", &manifest)?;
        assert!(read(&path).is_err());
        manifest["at"] = json!(AT);
        save("manifest.json", &manifest)?;
        publication.package[0] ^= 1;
        save("publication.json", &serde_json::to_value(&publication)?)?;
        assert!(read(&path).is_err());
        publication.package[0] ^= 1;
        save("publication.json", &serde_json::to_value(&publication)?)?;
        report["seed"] = json!(2);
        save("report.json", &report)?;
        assert!(read(&path).is_err());
        report["seed"] = json!(1);
        report["mana_ai"]["payment"] = json!("wrong");
        save("report.json", &report)?;
        assert!(read(&path).is_err());
        Ok(())
    }

    #[test]
    fn public_slot_requires_a_matching_opened_unwithdrawn_entry() -> Result<()> {
        let period = Period::containing(Kind::Daily, AT)?;
        let publication = fixture(period)?;
        let id = Uuid::now_v7();
        let row = Challenge {
            id: *id.as_bytes(),
            description: publication.description.clone(),
            digest: publication.digest,
            withdrawn: false,
        };
        let file = tempfile::NamedTempFile::new()?;
        fs::write(
            file.path(),
            central_api::encode(&Response::Catalogue {
                now: AT,
                challenges: vec![row],
                before: None,
            })?,
        )?;
        let mut catalogue = Catalogue::read(file.path())?;
        catalogue.check(&id.to_string(), &publication)?;
        assert!(
            catalogue
                .check(&Uuid::now_v7().to_string(), &publication)
                .is_err()
        );
        catalogue.now = period.starts_at - 1;
        assert!(catalogue.check(&id.to_string(), &publication).is_err());
        catalogue.now = AT;
        catalogue.entries[0].withdrawn = true;
        assert!(catalogue.check(&id.to_string(), &publication).is_err());
        catalogue.entries[0].withdrawn = false;
        catalogue.entries[0].digest[0] ^= 1;
        assert!(catalogue.check(&id.to_string(), &publication).is_err());
        Ok(())
    }
}
