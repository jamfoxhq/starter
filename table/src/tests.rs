//! The game played in a test world, as Jamfox plays it, with the test acting as the players.
//! `jamfox test` runs these in the sandbox the actor runs in.

use jamfox::test::{Connection, World, WorldActor, profile};

use super::*;

/// The world's one table.
fn table(world: &World) -> WorldActor {
    world.actor("table", "main")
}

/// Throws `hand` over the player's connection `at`, which the game must take.
fn throw(at: &Connection, hand: Hand) {
    let replies = at
        .send(&Command::Throw { hand })
        .expect("the throw got through");
    assert_eq!(replies.refusal::<String>(), None, "{hand:?} was refused");
}

/// The last view sent over the player's connection `at` since the last read.
fn view(at: &Connection) -> View {
    let views = at.received().into_iter().rev();
    let mut views = views.filter(|m| m.kind() == "View");
    views.next().expect("a view was sent").read()
}

#[test]
fn a_hand_stays_secret_until_both_have_thrown_then_the_winner_scores() {
    let world = World::new();
    let table = table(&world);
    let (alice, bob) = (
        world.player("alice").connect(&table),
        world.player("bob").connect(&table),
    );

    throw(&alice, Hand::Rock);
    // Alice sees her own hand. Bob sees only that she has thrown.
    assert_eq!(view(&alice).seats[0].hand, Some(Hand::Rock));
    let bobs = view(&bob);
    assert!(bobs.seats[0].thrown);
    assert_eq!(bobs.seats[0].hand, None);

    throw(&bob, Hand::Scissors);
    for player in [&alice, &bob] {
        let view = view(player);
        let round = Round {
            hands: [Hand::Rock, Hand::Scissors],
            winner: Some(0),
        };
        assert_eq!(view.last, Some(round));
        assert_eq!((view.seats[0].score, view.seats[1].score), (1, 0));
    }
}

#[test]
fn a_second_throw_and_a_watchers_throw_are_refused() {
    let world = World::new();
    let table = table(&world);
    let (alice, _bob) = (
        world.player("alice").connect(&table),
        world.player("bob").connect(&table),
    );
    let carol = world.player("carol").connect(&table);
    assert_eq!(view(&carol).you, None);

    throw(&alice, Hand::Paper);
    let replies = alice
        .send(&Command::Throw { hand: Hand::Rock })
        .expect("sent");
    let refusal = replies.refusal::<String>();
    assert_eq!(
        refusal.as_deref(),
        Some("you have thrown already: wait for the other player")
    );
    // The refused throw changed nothing: Alice's hand is still paper.
    assert_eq!(view(&alice).seats[0].hand, Some(Hand::Paper));

    let replies = carol
        .send(&Command::Throw { hand: Hand::Rock })
        .expect("sent");
    let refusal = replies.refusal::<String>();
    assert_eq!(
        refusal.as_deref(),
        Some("both seats are taken: you are watching")
    );
}

#[test]
fn a_leaving_player_gives_their_seat_to_a_watcher() {
    let world = World::new();
    let table = table(&world);
    let (alice, bob) = (
        world.player("alice").connect(&table),
        world.player("bob").connect(&table),
    );
    let carol = world.player("carol").connect(&table);

    bob.disconnect();
    assert_eq!(view(&carol).you, Some(1));
    assert_eq!(view(&alice).you, Some(0));
}

#[test]
fn the_game_carries_on_after_the_actor_restarts() {
    let world = World::new();
    let table = table(&world);
    let (alice, bob) = (
        world.player("alice").connect(&table),
        world.player("bob").connect(&table),
    );

    throw(&alice, Hand::Paper);
    // The next event starts the actor again from what it saved, so state kept only in memory
    // would be lost here.
    table.evict();
    throw(&bob, Hand::Scissors);

    let round = Round {
        hands: [Hand::Paper, Hand::Scissors],
        winner: Some(1),
    };
    assert_eq!(view(&alice).last, Some(round));
}

#[test]
fn every_view_names_each_seat_by_its_players_handle() {
    let world = World::new();
    let table = table(&world);
    let alice = world.player("alice").connect(&table);
    let bob = world.player_as("bob", &profile("bobby")).connect(&table);
    let carol = world
        .player_as("carol", &profile("carol-c"))
        .connect(&table);

    // Bob's handle is not his id, so the view shows what his profile says. A watcher is shown
    // the seats' handles too, and her own appears in no seat.
    for at in [&alice, &bob, &carol] {
        let handles: Vec<String> = view(at).seats.into_iter().map(|s| s.handle).collect();
        assert_eq!(handles, ["alice", "bobby"]);
    }
}
