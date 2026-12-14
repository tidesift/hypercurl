//! Sans-I/O incremental L2 order book state applier for Hyperliquid's `"l2"` channel.

use core::cmp::{Ordering, Reverse};

use hypercurl_types::{
  Decimal,
  info::{L2Book, L2Level, MarketIdentifier},
  ws::{WsL2Diff, WsL2LevelUpdate},
};
use jiff::Timestamp;
use vitrina::View;

/// Book side referenced by [`L2IndexOutOfBounds`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
pub enum BookSide {
  /// Bid side (sorted descending by price).
  #[view(str = "bids")]
  Bid,
  /// Ask side (sorted ascending by price).
  #[view(str = "asks")]
  Ask,
}

/// Market mismatch details carried by [`L2BookError::CoinMismatch`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[error("L2 diff coin mismatch: expected `{expected}`, got `{got}`")]
pub struct L2CoinMismatch {
  /// The market identifier tracked by the book state.
  expected: MarketIdentifier,
  /// The market identifier carried in the incoming diff.
  got: MarketIdentifier,
}

/// Out-of-bounds removal details carried by [`L2BookError::RemovedIndexOutOfBounds`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[error("L2 diff removed {side} index {index} out of bounds for length {len}")]
pub struct L2IndexOutOfBounds {
  /// The side of the book where the invalid index occurred.
  side: BookSide,
  /// The out-of-bounds removal index.
  index: usize,
  /// The number of levels present on that side prior to applying the diff.
  len: usize,
}

impl L2IndexOutOfBounds {
  /// Returns `true` if the side had zero levels prior to applying the diff.
  #[inline(always)]
  pub const fn is_empty(&self) -> bool {
    self.len == 0
  }
}

/// Error returned when applying a [`WsL2Diff`] to [`L2BookState`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum L2BookError {
  /// The diff targets a different market than this book state.
  #[error(transparent)]
  CoinMismatch(#[from] L2CoinMismatch),

  /// A removal index in `r` was out of bounds for the pre-diff book side.
  #[error(transparent)]
  RemovedIndexOutOfBounds(#[from] L2IndexOutOfBounds),
}

/// Single price level maintained inside [`L2BookState`].
///
/// Snapshot levels carry the exact resting order count (`num_orders == Some(n)`). Levels added
/// or updated by an incremental [`WsL2Diff`] have `num_orders == None` because Hyperliquid's
/// `"l2"` diffs omit order counts.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct L2BookLevel {
  /// The price of this level.
  px: Decimal,
  /// The total resting size at this price level.
  sz: Decimal,
  /// The number of resting orders if known (present from snapshot, `None` after diff update).
  num_orders: Option<u64>,
}

impl L2BookLevel {
  /// Creates a level from an initial snapshot [`L2Level`].
  #[inline(always)]
  pub const fn from_snapshot_level(level: &L2Level) -> Self {
    Self {
      px: *level.px(),
      sz: *level.sz(),
      num_orders: Some(level.n()),
    }
  }

  /// Creates a level from an incremental [`WsL2LevelUpdate`] (`num_orders == None`).
  #[inline(always)]
  pub const fn from_diff_update(update: &WsL2LevelUpdate) -> Self {
    Self {
      px: *update.px(),
      sz: *update.sz(),
      num_orders: None,
    }
  }
}

/// Transport-blind, in-memory L2 order book reconstructed from an initial [`L2Book`] snapshot
/// and subsequent incremental [`WsL2Diff`] updates from Hyperliquid's `"l2"` channel.
///
/// Maintains `bids` sorted descending by price (highest bid at index `0`) and `asks` sorted
/// ascending by price (lowest ask at index `0`), matching Hyperliquid's wire ordering.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
pub struct L2BookState {
  /// The market identifier tracked by this book.
  coin: MarketIdentifier,
  /// The UTC block timestamp of the latest applied snapshot or diff.
  #[view(get(by = copy))]
  time: Timestamp,
  /// Bid levels sorted descending by price (`bids()[0]` is best bid).
  bids: Vec<L2BookLevel>,
  /// Ask levels sorted ascending by price (`asks()[0]` is best ask).
  asks: Vec<L2BookLevel>,
}

impl L2BookState {
  /// Initializes an [`L2BookState`] from a `"l2"` or `"l2Book"` [`L2Book`] snapshot.
  #[must_use]
  pub fn from_snapshot(snapshot: &L2Book) -> Self {
    let mut bids: Vec<L2BookLevel> = snapshot
      .bids()
      .iter()
      .map(L2BookLevel::from_snapshot_level)
      .collect();
    let mut asks: Vec<L2BookLevel> = snapshot
      .asks()
      .iter()
      .map(L2BookLevel::from_snapshot_level)
      .collect();
    bids.sort_by_key(|a| Reverse(a.px));
    asks.sort_by_key(|a| a.px);
    Self {
      coin: snapshot.coin().clone(),
      time: snapshot.time(),
      bids,
      asks,
    }
  }

  /// Replaces the entire book state with a fresh [`L2Book`] snapshot (e.g. after reconnect).
  pub fn reset_snapshot(&mut self, snapshot: &L2Book) {
    self.coin = snapshot.coin().clone();
    self.time = snapshot.time();
    self.bids.clear();
    self
      .bids
      .extend(snapshot.bids().iter().map(L2BookLevel::from_snapshot_level));
    self.bids.sort_by_key(|a| Reverse(a.px));
    self.asks.clear();
    self
      .asks
      .extend(snapshot.asks().iter().map(L2BookLevel::from_snapshot_level));
    self.asks.sort_by_key(|a| a.px);
  }

  /// Applies an incremental [`WsL2Diff`] atomically:
  ///
  /// 1. Validates the market identifier and all removal indices before mutating state.
  /// 2. Removes levels at the previous-book positions listed in `diff.removed()`.
  /// 3. Inserts or updates levels in `diff.levels()` by price, preserving descending bid and
  ///    ascending ask order.
  /// 4. Updates [`time`](Self::time) to `diff.time()`.
  pub fn apply_diff(&mut self, diff: &WsL2Diff) -> Result<(), L2BookError> {
    if diff.coin() != &self.coin {
      return Err(L2BookError::CoinMismatch(L2CoinMismatch::new(
        self.coin.clone(),
        diff.coin().clone(),
      )));
    }

    for &idx in diff.removed_bids() {
      if idx >= self.bids.len() {
        return Err(L2BookError::RemovedIndexOutOfBounds(
          L2IndexOutOfBounds::new(BookSide::Bid, idx, self.bids.len()),
        ));
      }
    }
    for &idx in diff.removed_asks() {
      if idx >= self.asks.len() {
        return Err(L2BookError::RemovedIndexOutOfBounds(
          L2IndexOutOfBounds::new(BookSide::Ask, idx, self.asks.len()),
        ));
      }
    }

    apply_side_diff(
      &mut self.bids,
      diff.removed_bids(),
      diff.bid_updates(),
      true,
    );
    apply_side_diff(
      &mut self.asks,
      diff.removed_asks(),
      diff.ask_updates(),
      false,
    );
    self.time = diff.time();
    Ok(())
  }

  /// Returns the best (highest) bid level, if the bid side is non-empty.
  #[inline(always)]
  pub fn best_bid(&self) -> Option<&L2BookLevel> {
    self.bids.first()
  }

  /// Returns the best (lowest) ask level, if the ask side is non-empty.
  #[inline(always)]
  pub fn best_ask(&self) -> Option<&L2BookLevel> {
    self.asks.first()
  }

  /// Returns the mid price `(best_bid + best_ask) / 2` when both sides are non-empty.
  #[inline]
  pub fn mid_px(&self) -> Option<Decimal> {
    let bid = self.best_bid()?.px;
    let ask = self.best_ask()?.px;
    let two = Decimal::ONE.checked_add(Decimal::ONE)?;
    bid.checked_add(ask)?.checked_div(two)
  }

  /// Returns the top-of-book spread `best_ask - best_bid` when both sides are non-empty.
  #[inline]
  pub fn spread(&self) -> Option<Decimal> {
    let bid = self.best_bid()?.px;
    let ask = self.best_ask()?.px;
    ask.checked_sub(bid)
  }
}

fn apply_side_diff(
  levels: &mut Vec<L2BookLevel>,
  removed: &[usize],
  updates: &[WsL2LevelUpdate],
  descending: bool,
) {
  if !removed.is_empty() {
    let mut pos = 0usize;
    levels.retain(|_| {
      let keep = !removed.contains(&pos);
      pos += 1;
      keep
    });
  }

  for upd in updates {
    let px = *upd.px();
    let idx = levels.binary_search_by(|lvl| {
      if descending {
        px.cmp(&lvl.px)
      } else {
        lvl.px.cmp(&px)
      }
    });
    match idx {
      Ok(existing) => {
        levels[existing] = L2BookLevel::from_diff_update(upd);
      }
      Err(insert_at) => {
        levels.insert(insert_at, L2BookLevel::from_diff_update(upd));
      }
    }
  }

  debug_assert!(levels.windows(2).all(|w| {
    let ord = if descending {
      w[0].px.cmp(&w[1].px)
    } else {
      w[1].px.cmp(&w[0].px)
    };
    ord == Ordering::Greater
  }));
}
