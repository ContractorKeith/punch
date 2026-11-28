use super::project::{find_project, now};
use crate::{
    error::*,
    github::{Gh, Item},
    model::*,
    store::Store,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Serialize)]
pub struct SyncResult {
    pub project: String,
    pub status: &'static str,
    pub changed: bool,
    pub cards: usize,
    pub refusals: Vec<Refusal>,
}
pub fn sync(
    store: &mut Store,
    _actor: &Actor,
    gh: &dyn Gh,
    project: Option<&str>,
) -> Result<Outcome<Vec<SyncResult>>, PunchError> {
    let projects = store.read_transaction(|repo| {
        if let Some(p) = project {
            find_project(repo, p)?;
        }
        Ok(repo
            .projects()?
            .into_iter()
            .filter(|p| {
                project.is_none_or(|s| p.slug == s) && !p.archived && p.github_repo.is_some()
            })
            .collect::<Vec<_>>())
    })?;
    let mut results = vec![];
    for p in projects {
        let result = (|| {
            let existing = store.read_transaction(|repo| repo.github_identities(p.id))?;
            let fetched = fetch_project(gh, &p, &existing)?;
            store.transaction(|repo| {
                let timestamp = now()?;
                let mut changed = false;
                let mut position = repo.next_position(p.id)?;
                for (item, linked) in &fetched {
                    changed |= repo.upsert_github(
                        &p,
                        item,
                        &item.cache(linked.as_ref(), &timestamp),
                        &timestamp,
                        position,
                    )?;
                    position += 1.0;
                }
                Ok((changed, fetched.len()))
            })
        })();
        results.push(match result {
            Ok((changed, cards)) => SyncResult {
                project: p.slug,
                status: "synced",
                changed,
                cards,
                refusals: vec![],
            },
            Err(e) => SyncResult {
                project: p.slug,
                status: "failed",
                changed: false,
                cards: 0,
                refusals: vec![e.detail()],
            },
        });
    }
    let (mirror_changed, warnings) = super::bc::reconcile(store, project)?;
    let mut outcome = Outcome::new(mirror_changed || results.iter().any(|r| r.changed), results);
    outcome.warnings = warnings;
    Ok(outcome)
}
fn fetch_project(
    gh: &dyn Gh,
    p: &Project,
    existing: &[(Kind, i64)],
) -> Result<Vec<(Item, Option<Item>)>, PunchError> {
    let github = p
        .github_repo
        .as_deref()
        .ok_or_else(|| PunchError::storage("missing GitHub repo"))?;
    let mut merged = Keyed::default();
    for item in gh.list(github, p.sync_scope)? {
        item.validate(item.kind, None)?;
        merged.upsert((item.kind.to_string(), item.number), item);
    }
    let stored: BTreeSet<_> = existing
        .iter()
        .map(|(kind, n)| (kind.to_string(), *n))
        .collect();
    for &(kind, number) in existing {
        let fresh = gh.get(github, kind, number)?;
        fresh.validate(kind, Some(number))?;
        merged.upsert((kind.to_string(), number), fresh);
    }
    let items = merged.items;
    let issues: BTreeSet<_> = items
        .iter()
        .filter(|i| i.kind == Kind::Issue)
        .map(|i| i.number)
        .collect();
    let mut fetched = vec![];
    for item in &items {
        let stored = stored.contains(&(item.kind.to_string(), item.number));
        if item.kind == Kind::Pr && !stored && item.closes.iter().any(|n| issues.contains(n)) {
            continue;
        }
        let linked = if item.kind == Kind::Issue {
            linked_pr(gh, github, item.number)?
        } else {
            None
        };
        fetched.push((item.clone(), linked));
    }
    Ok(fetched)
}

struct Keyed<K, T> {
    items: Vec<T>,
    indices: BTreeMap<K, usize>,
}
impl<K, T> Default for Keyed<K, T> {
    fn default() -> Self {
        Self {
            items: vec![],
            indices: BTreeMap::new(),
        }
    }
}
impl<K: Ord, T> Keyed<K, T> {
    fn upsert(&mut self, key: K, item: T) {
        if let Some(&index) = self.indices.get(&key) {
            self.items[index] = item;
        } else {
            self.indices.insert(key, self.items.len());
            self.items.push(item);
        }
    }
}

pub(super) fn linked_pr(gh: &dyn Gh, repo: &str, issue: i64) -> Result<Option<Item>, PunchError> {
    let linked = gh.linked(repo, issue)?;
    for item in &linked {
        item.validate(Kind::Pr, None)?;
    }
    Ok(linked
        .into_iter()
        .filter(|p| {
            p.kind == Kind::Pr
                && (p.state == "OPEN" || p.state == "MERGED")
                && p.closes.contains(&issue)
        })
        .max_by(|a, b| {
            a.updated_at
                .cmp(&b.updated_at)
                .then(a.number.cmp(&b.number))
        }))
}

#[cfg(test)]
mod tests {
    use super::Keyed;
    use std::{cell::Cell, cmp::Ordering, rc::Rc};

    struct Counted(usize, Rc<Cell<usize>>);
    impl PartialEq for Counted {
        fn eq(&self, other: &Self) -> bool {
            self.cmp(other) == Ordering::Equal
        }
    }
    impl Eq for Counted {}
    impl PartialOrd for Counted {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }
    impl Ord for Counted {
        fn cmp(&self, other: &Self) -> Ordering {
            self.1.set(self.1.get() + 1);
            self.0.cmp(&other.0)
        }
    }

    #[test]
    fn keyed_refresh_replaces_in_place_with_logarithmic_comparisons() {
        const CARDS: usize = 4096;
        const PER_UPSERT_BUDGET: usize = 128;
        let comparisons = Rc::new(Cell::new(0));
        let mut keyed = Keyed::default();
        let mut upsert = |number, label| {
            keyed.upsert(Counted(number, comparisons.clone()), (number, label));
        };
        (0..CARDS).for_each(|n| upsert(n, "listed"));
        (0..CARDS).rev().for_each(|n| upsert(n, "refreshed"));
        upsert(CARDS, "new");
        let expected: Vec<_> = (0..CARDS)
            .map(|n| (n, "refreshed"))
            .chain([(CARDS, "new")])
            .collect();
        assert_eq!(keyed.items, expected);
        let upserts = 2 * CARDS + 1;
        assert!(
            comparisons.get() <= upserts * PER_UPSERT_BUDGET,
            "{} key comparisons for {upserts} upserts; a per-card scan needs about {}",
            comparisons.get(),
            CARDS * CARDS / 2
        );
    }
}
