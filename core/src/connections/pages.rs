//! A result's rows, a page at a time (RULES.md R-SAFE-1, D25): each batch
//! a cursor's fetch gives is a page, spooled as it comes, the latest few
//! kept in memory; rows asked for past those read are fetched first.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use serde::Serialize;
use turborel::storage::Row;
use turborel::value::Value;
use turborel::value::lob::Lob;

use crate::connections::cells::{Cell, cells};
use crate::connections::spool::Spool;
use crate::error::{Result, StudioError};

/// The rows a cursor's fetch asks for, one page (CONFORMANCE.md S-IMPL-1).
pub const PAGE_ROWS: u32 = 500;
/// The pages a result keeps in memory; the rest are read from its spool
/// (S-LIMIT-1).
pub const CACHED_PAGES: usize = 8;
/// The most rows one request for rows may ask for (R-SEC-6).
pub const MAX_ROWS_ASKED: u32 = 10_000;

/// Rows of a result, from a place in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    /// The place of its first row in the result, from 0.
    pub from: u64,
    /// Its rows' cells.
    pub rows: Vec<Vec<Cell>>,
    /// The rows read of the result so far.
    pub rows_read: u64,
    /// Whether every row has been read, so `rows_read` is the result's.
    pub complete: bool,
    /// Whether the cursor was closed by its transaction's end before every
    /// row was read, so `rows_read` are all there will be (RULES.md D90).
    pub ended: bool,
    /// The cells of these rows that are large objects that came by their
    /// locators, each its row in the result and its column: each such
    /// cell's text says what it is, and a viewer reads it whole.
    pub lobs: Vec<(u64, usize)>,
}

/// The SQLSTATE of a cursor not open, as one its transaction's end closed
/// is ([DOC client/05-protocol.md Fetch 'F']).
pub const CURSOR_CLOSED: &str = "24000";

/// What gives a result's next batch: its rows, and whether more follow.
pub type Next<'a> = &'a mut dyn FnMut() -> Result<(Vec<Row>, bool)>;

/// A result's pages.
#[derive(Debug)]
pub struct Pages {
    spool: Spool,
    /// Where each page begins, by row.
    starts: Vec<u64>,
    /// The latest pages read, by number, newest last.
    cache: VecDeque<(usize, Arc<Vec<Vec<Cell>>>)>,
    rows_read: u64,
    complete: bool,
    ended: bool,
    /// The large objects of the rows read that came by their locators and
    /// are not yet given by `new_lobs`.
    fresh: Vec<Lob>,
    /// The large objects of the rows read that came by their locators, not
    /// whole, by row and column, so a viewer reads them whole.
    lobs: BTreeMap<(u64, usize), Lob>,
}

impl Pages {
    /// The pages of a result whose first batch is `first`, `more` if the
    /// cursor has more, spooled in `dir`.
    ///
    /// # Errors
    ///
    /// The spool's.
    pub fn new(dir: &std::path::Path, first: &[Row], more: bool) -> Result<Pages> {
        let mut pages = Pages {
            spool: Spool::new(dir)?,
            starts: Vec::new(),
            cache: VecDeque::new(),
            rows_read: 0,
            complete: !more,
            ended: false,
            fresh: Vec::new(),
            lobs: BTreeMap::new(),
        };
        pages.add(first, more)?;
        Ok(pages)
    }

    /// Adds a batch of rows as the next page.
    fn add(&mut self, rows: &[Row], more: bool) -> Result<()> {
        let page: Vec<Vec<Cell>> = rows.iter().map(cells).collect();
        for (i, row) in rows.iter().enumerate() {
            let at = self.rows_read.saturating_add(u64::try_from(i).unwrap_or(u64::MAX));
            for (column, value) in row.iter().enumerate() {
                if let Value::Lob(lob) = value
                    && lob.locator().is_some()
                {
                    self.lobs.insert((at, column), lob.clone());
                    self.fresh.push(lob.clone());
                }
            }
        }
        let bytes = serde_json::to_vec(&page).map_err(|e| StudioError::misuse(format!("[DESIGN] a page cannot be kept: {e}")))?;
        let number = self.spool.append(&bytes)?;
        self.starts.push(self.rows_read);
        self.rows_read = self.rows_read.saturating_add(u64::try_from(page.len()).unwrap_or(u64::MAX));
        self.complete = !more;
        self.remember(number, Arc::new(page));
        Ok(())
    }

    /// Keeps page `number` among the latest, the oldest let go.
    fn remember(&mut self, number: usize, page: Arc<Vec<Vec<Cell>>>) {
        self.cache.retain(|(n, _)| *n != number);
        self.cache.push_back((number, page));
        while self.cache.len() > CACHED_PAGES {
            self.cache.pop_front();
        }
    }

    /// Page `number`'s rows, from memory or the spool.
    fn page(&mut self, number: usize) -> Result<Arc<Vec<Vec<Cell>>>> {
        if let Some((_, page)) = self.cache.iter().find(|(n, _)| *n == number) {
            return Ok(Arc::clone(page));
        }
        let bytes = self.spool.read(number)?;
        let page: Vec<Vec<Cell>> =
            serde_json::from_slice(&bytes).map_err(|e| StudioError::misuse(format!("[DESIGN] a page cannot be read: {e}")))?;
        let page = Arc::new(page);
        self.remember(number, Arc::clone(&page));
        Ok(page)
    }

    /// At most `count` rows from row `from`, fetching by `next` while the
    /// rows asked for are not yet read.
    ///
    /// # Errors
    ///
    /// SQLCODE -910 for more than `MAX_ROWS_ASKED`; the fetch's failure;
    /// the spool's.
    pub fn rows(&mut self, from: u64, count: u32, next: Next<'_>) -> Result<Page> {
        if count > MAX_ROWS_ASKED {
            return Err(StudioError::misuse(format!("[DESIGN] at most {MAX_ROWS_ASKED} rows are asked for at once")));
        }
        let until = from.saturating_add(u64::from(count));
        while self.rows_read < until && !self.complete {
            match next() {
                Ok((rows, more)) => self.add(&rows, more)?,
                // A transaction's end closed the cursor: the rows read are
                // all it gives ([DOC client/05-protocol.md Fetch 'F']).
                Err(e) if e.sqlstate == CURSOR_CLOSED => {
                    self.complete = true;
                    self.ended = true;
                }
                Err(e) => return Err(e),
            }
        }
        let mut found = Vec::new();
        let first = self.starts.partition_point(|start| *start <= from).saturating_sub(1);
        for number in first..self.starts.len() {
            let start = self.starts.get(number).copied().unwrap_or(u64::MAX);
            if start >= until {
                break;
            }
            let page = self.page(number)?;
            let skip = usize::try_from(from.saturating_sub(start)).unwrap_or(usize::MAX);
            let wanted = usize::try_from(until.saturating_sub(start.max(from))).unwrap_or(usize::MAX);
            found.extend(page.iter().skip(skip).take(wanted).cloned());
        }
        let lobs = self.lobs.range((from, 0)..(until, 0)).map(|(at, _)| *at).collect();
        Ok(Page { from, rows: found, rows_read: self.rows_read, complete: self.complete, ended: self.ended, lobs })
    }

    /// The large object of row `row`, column `column`, if it came by its
    /// locator.
    pub fn lob(&self, row: u64, column: usize) -> Option<&Lob> {
        self.lobs.get(&(row, column))
    }

    /// The rows read so far, and whether they are all.
    pub fn read(&self) -> (u64, bool) {
        (self.rows_read, self.complete)
    }

    /// The large objects that came by their locators since this was last
    /// asked, so each may be held past its transaction's commit.
    pub fn new_lobs(&mut self) -> Vec<Lob> {
        std::mem::take(&mut self.fresh)
    }

    /// Every large object of the rows read that came by its locator.
    pub fn all_lobs(&self) -> impl Iterator<Item = &Lob> {
        self.lobs.values()
    }

    /// Whether the cursor was closed by its transaction's end.
    pub fn ended(&self) -> bool {
        self.ended
    }
}

#[cfg(test)]
mod tests;
