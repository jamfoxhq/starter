// The page draws the view the table sends it and sends the player's throws. It knows no rules:
// the actor checks every throw, and its refusal says why one was not taken.

const flash = document.getElementById("flash");

// Join the world once, then open the world's one actor, `table.main`, giving every handler at once.
const world = jamfox.join({
  ended: ({ message }) => say(message), // the game is over for this page, for good
});
const table = world.open("table", "main", {
  on: { View: draw }, // the actor's messages, by kind; a kind with no handler here is dropped
  replied: ({ kind, payload }) => {
    if (kind === "Refused") say(payload); // a command the actor refused, and why
  },
  connection: (state) => say(state === "reconnecting" ? "Reconnecting…" : ""),
  ended: ({ message }) => say(message), // this actor is gone for good
});

// The buttons are never disabled: the actor enforces the rules, and its refusal is shown.
for (const button of document.querySelectorAll("[data-hand]")) {
  button.addEventListener("click", () => send("Throw", { hand: button.dataset.hand }));
}

// Sends a command. It settles once the actor has handled it, and what came of it arrives as a
// View. It fails, with a sentence, when the command is over a limit, the game failed on it, or
// the game has ended.
async function send(kind, payload) {
  say("");
  try {
    await table.send(kind, payload);
  } catch (failed) {
    say(failed.message);
  }
}

// The whole of what this page shows, as the actor sent it to this player alone: `you` is this
// player's seat, or null while they watch, and only their own seat carries a `hand`.
function draw({ you, seats, last }) {
  say(""); // whatever the last refusal said is out of date now
  for (const index of [0, 1]) {
    const seat = seats[index]; // undefined while the seat is empty
    const name = you === null ? `Player ${index + 1}` : index === you ? "You" : "Them";
    const doing = !seat ? "empty" : seat.thrown ? "thrown" : "thinking";
    document.getElementById(`name-${index}`).textContent = `${name}: ${doing}`;
    document.getElementById(`score-${index}`).textContent = seat ? seat.score : 0;
  }

  const status = document.getElementById("status");
  if (you === null) status.textContent = "Both seats are taken: you are watching.";
  else if (seats.length < 2) status.textContent = "Waiting for a second player.";
  else if (seats[you].hand) status.textContent = `You threw ${seats[you].hand.toLowerCase()}.`;
  else status.textContent = "Throw a hand.";

  document.getElementById("last").textContent = last ? describe(last, you) : "";
}

function describe({ hands, winner }, you) {
  const named = hands.map((hand, index) => (index === you ? "your " : "") + hand.toLowerCase());
  const shown = named.join(" against ");
  if (winner === null) return `Last round: ${shown}, a draw.`;
  if (you === null) return `Last round: ${shown}, won by player ${winner + 1}.`;
  return `Last round: ${shown}, ${winner === you ? "you won" : "they won"}.`;
}

function say(message) {
  flash.textContent = message;
}
