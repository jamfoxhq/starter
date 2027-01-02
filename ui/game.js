// The page draws the view the table sends it and sends the player's throws. It knows no rules:
// the actor checks every throw, and its refusal says why one was not taken.

const flash = document.getElementById("flash");

// Join the world once, then open the world's one actor, `table.main`, giving every handler at once.
const world = jamfox.join({
  // This page's player and their profile. It can come again, with a new profile when the player
  // reconnects after changing their handle, so it only shows what it is given.
  joined: ({ profile }) => {
    document.getElementById("me").textContent = `You are ${profile.handle}.`;
  },
  ended: ({ message }) => say(message), // the game is over for this page, for good
});
const table = world.open("table", "main", {
  on: { View: draw }, // the actor's messages, by kind; a kind with no handler here is dropped
  // While the stub is down: `why` comes with it when the actor's code cannot run just now.
  connection: (state, why) =>
    say(state === "reconnecting" ? (why?.message ?? "Reconnecting…") : ""),
  ended: ({ message }) => say(message), // this actor is gone for good
});

// The buttons are never disabled: the actor enforces the rules, and its refusal is shown.
for (const button of document.querySelectorAll("[data-hand]")) {
  button.addEventListener("click", () => send("Throw", { hand: button.dataset.hand }));
}

// Sends a command. It settles once the actor has taken it, and what came of it arrives as a View.
// It fails when the actor refused it, with a jamfox.Refused whose message is the actor's reason, a
// sentence; or with a sentence when the command did not run, such as one over a limit, one the
// game failed on, or one sent after the game ended.
async function send(kind, payload) {
  say("");
  try {
    await table.send(kind, payload);
  } catch (failed) {
    say(failed.message);
  }
}

// The whole of what this page shows, as the actor sent it to this player alone: `you` is this
// player's seat, or null while they watch, each seat carries its player's `handle`, and only
// their own seat carries a `hand`.
function draw({ you, seats, last }) {
  say(""); // whatever the last refusal said is out of date now
  for (const index of [0, 1]) {
    const seat = seats[index]; // undefined while the seat is empty
    const name = !seat ? "Empty seat" : seat.handle + (index === you ? " (you)" : "");
    const doing = !seat ? "" : seat.thrown ? ": thrown" : ": thinking";
    document.getElementById(`name-${index}`).textContent = name + doing;
    document.getElementById(`score-${index}`).textContent = seat ? seat.score : 0;
  }

  const status = document.getElementById("status");
  if (you === null) status.textContent = "Both seats are taken: you are watching.";
  else if (seats.length < 2) status.textContent = "Waiting for a second player.";
  else if (seats[you].hand) status.textContent = `You threw ${seats[you].hand.toLowerCase()}.`;
  else status.textContent = "Throw a hand.";

  document.getElementById("last").textContent = last ? describe(last, you, seats) : "";
}

// The last round, by the handles of the seats that played it: a leaving resets it, so the seats
// are still the round's players.
function describe({ hands, winner }, you, seats) {
  const named = hands.map((hand, index) => (index === you ? "your " : "") + hand.toLowerCase());
  const shown = named.join(" against ");
  if (winner === null) return `Last round: ${shown}, a draw.`;
  if (winner === you) return `Last round: ${shown}, you won.`;
  return `Last round: ${shown}, won by ${seats[winner].handle}.`;
}

function say(message) {
  flash.textContent = message;
}
