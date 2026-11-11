**1. Dynamic Dungeon Generation:**

*   **Room Templates:** Instead of hardcoding rooms, use a set of room templates (e.g., "Corridor," "Chamber," "Trap Room," "Monster Lair").
*   **Random Room Selection:** At each level (room), the game randomly chooses a room template.
*   **Room Connections:**  Connections between rooms are also randomized, creating a branching dungeon layout.
*   **Level Design:**  Each level will be a set of connected rooms.  The game will have a limited number of levels.


**2. Character Mechanics:**

*   **Player Stats:** Health, Attack, Defense.
*   **Inventory:** Basic items (sword, shield, potion, key).
*   **Combat:** A simple turn-based combat system with attack and defense rolls.

**3. Monster Implementation:**

*   **Monster Types:**  Different monster types with varying stats (health, attack, defense).
*   **AI (Basic):**  Monsters will follow simple rules (e.g., chase the player, attack if in range).

**4. Loot and Rewards:**

*   **Monster Drops:** Monsters will drop items upon defeat.
*   **Treasure Rooms:** Some rooms will contain treasure chests.

**5. Dynamic Events (Advanced - Optional for a starting point):**

*   **Traps:** Triggered by stepping into a trap room.
*   **Environmental Hazards:** (e.g., collapsing floors, rising water - potentially affecting player movement).



**Data Structures Needed:**

*   **Room:**  A dictionary representing a room with attributes like: `name`, `description`, `connections` (list of adjacent room names), `monster`, `items`.
*   **Player:** A dictionary holding the player's stats and inventory.
*   **Monster:** A dictionary holding monster’s stats and attack/defense.

**Example Level Flow:**

1.  The player starts in the Foyer (Room 1).
2.  The game randomly selects a room template for Room 2 (e.g., "Corridor").
3.  The game generates connections from Room 1 to Room 2.
4.  Room 2 contains a goblin (Monster 1).
5.  The player fights the goblin.
6.  If the player wins, they receive a small amount of gold.
7.  The game randomly selects a room template for Room 3.
8.  ...and so on.


TODO: Start with

1. **Interface**
2. **Basic Player Stats:**  Setting up the player's health and attack.
3. **Defining the Room Templates:** Let’s start by listing out a few room templates 
we want to include (e.g., Corridor, Chamber, Trap Room). 
4. **A Simple Combat Function:**  A rudimentary way to simulate combat (attack roll 
vs. defense roll).


