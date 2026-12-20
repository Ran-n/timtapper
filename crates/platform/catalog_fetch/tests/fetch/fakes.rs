/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:21.263643
+ Revised: 	2026/12/20 17:15:18.780541
*/

//! A source and a store in memory, counting what they're asked.

use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet},
    io::Cursor,
};

use image::{ImageFormat, RgbImage};
use timtapper_catalog::{CatalogError, Leader, LeaderRecord, LeaderStore, Upserted};
use timtapper_catalog_fetch::CatalogSource;

pub fn record(code: &str) -> LeaderRecord {
    LeaderRecord {
        code: code.into(),
        name: format!("Leader {code}"),
        set_code: timtapper_catalog::set_code_of(code).expect("code").into(),
        set_name: None,
        colors: vec!["Red".into()],
    }
}

/// A card image the cropper reads.
pub fn card_png() -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    RgbImage::new(60, 84).write_to(&mut out, ImageFormat::Png).expect("png");
    out.into_inner()
}

/// A source answering from fields; `None` fails that call.
pub struct FakeSource {
    pub leaders: Option<Vec<LeaderRecord>>,
    pub sources: Option<BTreeSet<String>>,
    pub releases: Option<BTreeMap<String, String>>,
    /// Timtapper's own list.
    pub official: Option<Vec<LeaderRecord>>,
    /// The portraits of that list that were asked for.
    pub official_asked: RefCell<Vec<String>>,
    /// Card codes whose image fails.
    pub broken_images: Vec<String>,
    pub images_asked: RefCell<Vec<String>>,
    pub in_flight: Cell<usize>,
    pub most_in_flight: Cell<usize>,
    pub release_calls: Cell<usize>,
}

impl FakeSource {
    pub fn new(codes: &[&str]) -> Self {
        Self {
            leaders: Some(codes.iter().map(|c| record(c)).collect()),
            sources: Some(["OP-01".to_owned()].into()),
            releases: Some([("OP01".to_owned(), "2022-12-02".to_owned())].into()),
            official: Some(Vec::new()),
            official_asked: RefCell::new(Vec::new()),
            broken_images: Vec::new(),
            images_asked: RefCell::new(Vec::new()),
            in_flight: Cell::new(0),
            most_in_flight: Cell::new(0),
            release_calls: Cell::new(0),
        }
    }
}

fn answer<T: Clone>(value: Option<&T>) -> Result<T, CatalogError> {
    value.cloned().ok_or_else(|| CatalogError::Network("offline".into()))
}

impl CatalogSource for FakeSource {
    async fn leaders(&self) -> Result<Vec<LeaderRecord>, CatalogError> {
        answer(self.leaders.as_ref())
    }

    async fn sources(&self) -> Result<BTreeSet<String>, CatalogError> {
        answer(self.sources.as_ref())
    }

    async fn release_dates(&self) -> Result<BTreeMap<String, String>, CatalogError> {
        self.release_calls.set(self.release_calls.get() + 1);
        answer(self.releases.as_ref())
    }

    async fn official(&self) -> Result<Vec<LeaderRecord>, CatalogError> {
        answer(self.official.as_ref())
    }

    async fn official_portrait(&self, code: &str) -> Result<Vec<u8>, CatalogError> {
        self.official_asked.borrow_mut().push(code.to_owned());
        if self.broken_images.iter().any(|c| c == code) {
            return Err(CatalogError::Network(format!("{code}: 404")));
        }
        Ok(card_png())
    }

    async fn card_image(&self, code: &str) -> Result<Vec<u8>, CatalogError> {
        self.images_asked.borrow_mut().push(code.to_owned());
        self.in_flight.set(self.in_flight.get() + 1);
        self.most_in_flight
            .set(self.most_in_flight.get().max(self.in_flight.get()));
        tokio::task::yield_now().await;
        tokio::task::yield_now().await;
        self.in_flight.set(self.in_flight.get() - 1);
        if self.broken_images.iter().any(|c| c == code) {
            return Err(CatalogError::Network(format!("{code}: 404")));
        }
        Ok(card_png())
    }
}

/// A catalogue in memory.
#[derive(Default)]
pub struct FakeStore {
    pub leaders: BTreeMap<String, LeaderRecord>,
    pub releases: BTreeMap<String, String>,
    pub refuse: bool,
}

impl LeaderStore for FakeStore {
    type Error = String;

    fn upsert_leaders(&mut self, records: &[LeaderRecord]) -> Result<Upserted, String> {
        if self.refuse {
            return Err("disk full".into());
        }
        let mut upserted = Upserted::default();
        for rec in records {
            match self.leaders.insert(rec.code.clone(), rec.clone()) {
                None => upserted.added += 1,
                Some(old) if old != *rec => upserted.updated += 1,
                Some(_) => {}
            }
        }
        Ok(upserted)
    }

    fn set_releases(&mut self, releases: &BTreeMap<String, String>) -> Result<usize, String> {
        let before = self.releases.clone();
        self.releases.extend(releases.clone());
        Ok(self.releases.iter().filter(|(c, d)| before.get(*c) != Some(*d)).count())
    }

    fn release_dates(&self) -> Result<BTreeMap<String, String>, String> {
        Ok(self.releases.clone())
    }

    fn leaders(&self) -> Result<Vec<Leader>, String> {
        Ok(self
            .leaders
            .values()
            .zip(1..)
            .map(|(r, id)| Leader {
                id,
                code: r.code.clone(),
                name: r.name.clone(),
                set_code: Some(r.set_code.clone()),
                colors: r.colors.clone(),
            })
            .collect())
    }
}
