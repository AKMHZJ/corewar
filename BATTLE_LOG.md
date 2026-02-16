# Corewar: The Battle of Ameba vs. Bee

This log explains exactly what happened when you ran the command:
`cargo run --bin corewar -- ameba.cor bee.cor`

---

## Phase 1: Preparation (The "Loading" Stage)
Before the game clock starts, the Virtual Machine (VM) does three things:

1.  **Reading the DNA**: It opens `ameba.cor` and `bee.cor`. It checks their "Magic Number" to make sure they aren't fake files and reads their names and descriptions.
2.  **Mapping the Arena**: The memory (the "Arena") is a circular loop of 4096 bytes.
3.  **Spacing**: To be fair, the VM spaces players out equally. 
    *   **Ameba** was placed at the very start (**Index 0**).
    *   **Bee** was placed exactly halfway across the circle (**Index 2048**).
4.  **Birth**: The VM creates one "Process" (a robot pointer) for each player at their starting position.

---

## Phase 2: The Arena (How the Battle Flowed)

Once the cycles started ticking, the two players began their different strategies:

### Ameba's Strategy: "The Simple Life"
Ameba is very predictable. Its robot does this:
1.  Changes a number in its own code (using `sti`).
2.  Sets a "Carry" flag to true.
3.  Shouts **"Player 1 is alive!"** (`live`).
4.  Jumps back to start.
*Ameba only ever has **one** robot.*

### Bee's Strategy: "The Swarm"
Bee is much more aggressive. Its robot does this:
1.  Shouts **"Player 2 is alive!"** (`live`).
2.  Uses the `fork` instruction. This creates a **new robot** (a clone) at the same spot.
3.  Jumps back to start.
*Every few hundred cycles, the number of Bee robots doubles. 1 became 2, 2 became 4, 4 became 8...*

---

## Phase 3: The Victory (Why Bee Won)

The VM has a "Grim Reaper" called the **Cycle to Die**. Every 1536 cycles, it stops the game and checks: *"Who has spoken to me?"*

1.  **Early Game**: Both Ameba and Bee are reporting in. The VM is happy.
2.  **The Acceleration**: Because so many `live` signals were being sent (mostly by the Bee swarm), the VM decided to make the game harder. It decreased the `Cycle to Die` timer.
3.  **The Crunch**: The timer got shorter and shorter. A player now had to say `live` much more frequently to survive.
4.  **The Death of Ameba**: Ameba only had one robot. If that single robot was busy waiting for an instruction to finish when the "Grim Reaper" checked, and it hadn't sent a `live` signal in time... **POOF**. The robot is killed. Ameba now has 0 robots.
5.  **The Bee Survival**: Bee had dozens of robots. Even if the VM killed 5 of them for being too slow, there were 20 others that had successfully shouted `live`.
6.  **The End**: Once Ameba's last robot died, the VM checked its records: *"Who was the last person to shout they were alive?"*
7.  **The Result**: It was a **Bee** robot. 

**Winner: Player 2 (Bee) at Cycle 33061.**

---

## Summary of the "Physics"
*   **Ameba** lost because it was **too small** (only 1 process).
*   **Bee** won because it used **numbers** (forking) to ensure that at least one of its clones would always survive the check.
