//! Rock, paper, scissors at a table of two seats. The first two players to arrive sit down, and
//! anyone after them watches until a seat frees. Each seated player throws a hand in secret; once
//! both have, the hands are shown to everyone and the winner scores a point.
//!
//! The actor is the game's authority: it keeps each hand secret until both are thrown, refuses a
//! throw that breaks the rules, and sends every player their own view after every change.

use jamfox::{Actor, Ctx, Error, Main, Pending, Player, PlayerId, Refusal, Setup, Snapshot};
use serde::{Deserialize, Serialize};

// The world's one table, `table.main`, which the page opens. Other actors send it nothing.
jamfox::actor_types! { Table = "table": jamfox::Nothing, key Main; }

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
enum Hand {
    Rock,
    Paper,
    Scissors,
}

impl Hand {
    fn beats(self, other: Hand) -> bool {
        use Hand::*;
        matches!(
            (self, other),
            (Rock, Scissors) | (Scissors, Paper) | (Paper, Rock)
        )
    }
}

/// What a page may send: `table.send("Throw", { hand: "Rock" })`.
// Serialize too, so that the tests can send it as a page would.
#[derive(Serialize, Deserialize)]
enum Command {
    Throw { hand: Hand },
}

#[derive(Serialize, Deserialize)]
struct Seat {
    player: PlayerId,
    score: u32,
    /// This round's hand, until the other player has thrown too. Never sent to anyone else.
    hand: Option<Hand>,
}

/// A finished round, which everyone may see.
#[derive(Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Debug, PartialEq))]
struct Round {
    hands: [Hand; 2],
    /// The winning seat, or none for a draw.
    winner: Option<usize>,
}

/// The game's whole state. A Snapshot actor's state is saved by the SDK after every change and
/// restored whenever the actor starts again, so nothing here is lost when Jamfox restarts it. It
/// is saved as one row of at most 4 KiB, so it must stay small: two seats and a round.
#[derive(Default, Serialize, Deserialize)]
struct Game {
    /// At most two, in the order the players sat down.
    seats: Vec<Seat>,
    last: Option<Round>,
}

/// What one player's page is shown. Each player is sent their own, so that a hand reaches only its
/// own player's page before the round ends.
#[derive(Serialize)]
#[cfg_attr(test, derive(Deserialize, Debug))]
struct View {
    /// The viewer's seat, 0 or 1, or none while they watch.
    you: Option<usize>,
    seats: Vec<SeatView>,
    last: Option<Round>,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(Deserialize, Debug))]
struct SeatView {
    /// The seated player's handle, the name the page shows for them.
    handle: String,
    score: u32,
    thrown: bool,
    /// The seat's hand this round, in its own player's view alone.
    hand: Option<Hand>,
}

impl Actor for Game {
    type Command = Command;
    type Type = Table;
    type Persistence = Snapshot;

    fn start(_setup: &mut Setup, _key: Main) -> Result<Self, Error> {
        Ok(Game::default())
    }

    /// A player arrives, or comes back having missed messages or with a new handle: seat them if a
    /// seat is free, and send everyone their view, which also brings the newcomer's page up to
    /// date.
    fn on_connect(&mut self, ctx: &mut Ctx, _player: &Player) {
        self.fill_seats(ctx);
        self.send_views(ctx);
    }

    /// A seated player leaving frees their seat for whoever watches, and the scores start again.
    fn on_disconnect(&mut self, ctx: &mut Ctx, player: PlayerId) {
        let Some(seat) = self.seat_of(&player) else {
            return; // a watcher leaving changes nothing anyone is shown
        };
        self.seats.remove(seat);
        for seat in &mut self.seats {
            (seat.score, seat.hand) = (0, None);
        }
        self.last = None;
        self.fill_seats(ctx);
        self.send_views(ctx);
    }

    /// Each rule is checked before `accept()`, so a refused command changes nothing, and the
    /// reason goes back to the page that sent it.
    fn on_command(
        state: Pending<'_, Self>,
        player: PlayerId,
        command: Command,
    ) -> Result<(), Refusal> {
        let Some(seat) = state.seat_of(&player) else {
            return Err(state.refuse("both seats are taken: you are watching"));
        };
        match command {
            Command::Throw { hand } => {
                if state.seats[seat].hand.is_some() {
                    return Err(state.refuse("you have thrown already: wait for the other player"));
                }
                let (game, ctx) = state.accept();
                game.seats[seat].hand = Some(hand);
                game.finish_round();
                game.send_views(ctx);
            }
        }
        Ok(())
    }
}

impl Game {
    fn seat_of(&self, player: &PlayerId) -> Option<usize> {
        self.seats.iter().position(|seat| &seat.player == player)
    }

    /// Seats whoever is here and not seated yet, while a seat is free.
    fn fill_seats(&mut self, ctx: &Ctx) {
        for Player { id, .. } in ctx.players() {
            if self.seats.len() < 2 && self.seat_of(&id).is_none() {
                self.seats.push(Seat {
                    player: id,
                    score: 0,
                    hand: None,
                });
            }
        }
    }

    /// Ends the round once both seats have thrown: the hands become public and the winner scores.
    fn finish_round(&mut self) {
        let [a, b] = &mut self.seats[..] else { return };
        let (Some(hand_a), Some(hand_b)) = (a.hand, b.hand) else {
            return;
        };
        let winner = if hand_a.beats(hand_b) {
            a.score += 1;
            Some(0)
        } else if hand_b.beats(hand_a) {
            b.score += 1;
            Some(1)
        } else {
            None
        };
        (a.hand, b.hand) = (None, None);
        self.last = Some(Round {
            hands: [hand_a, hand_b],
            winner,
        });
    }

    fn view_for(&self, ctx: &Ctx, player: &PlayerId) -> View {
        let you = self.seat_of(player);
        let seats = self.seats.iter().enumerate().map(|(index, seat)| SeatView {
            // Looked up at each view, not kept in the seat, so that a player who comes back with
            // a new handle is shown by it.
            handle: ctx
                .player(&seat.player)
                .expect("a seated player is here: their seat is freed as they leave")
                .profile
                .handle
                .clone(),
            score: seat.score,
            thrown: seat.hand.is_some(),
            hand: seat.hand.filter(|_| you == Some(index)),
        });
        View {
            you,
            seats: seats.collect(),
            last: self.last.clone(),
        }
    }

    /// Sends every connected player their own view: the whole of what their page shows.
    fn send_views(&self, ctx: &mut Ctx) {
        for Player { id, .. } in ctx.players() {
            let view = self.view_for(ctx, &id);
            ctx.send(&id, view)
                .expect("a view is a few dozen bytes, well within a message's limit");
        }
    }
}

fn main() {
    jamfox::run::<Game>()
}

#[cfg(test)]
mod tests;
