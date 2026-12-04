# Project 3: Tic Tac Toe

**Author:** Janmejay Bhatt

**GitHub username:** JanmejayBhatt18

**Agent name for the tournament:** Bob 
Set `AGENT_NAME` in `src/minimax.rs` to match_



### Getting started

You will write a Tic Tac Toe board, an agent that plays it by searching ahead, and a tournament that plays agents against each other. Run everything from this top folder:

```bash
cargo run -- human random                   # play against a random agent, 3x3
cargo run -- human minimax                  # play against your agent, once it exists
cargo run -- minimax greedy --board walls   # your agent against Greedy, 5x5 with walls
cargo run -- tournament --board walls       # everyone against everyone
cargo run --bin arena                       # your heuristics against each other
cargo run -- --help                         # the full list of options
```

Until you write the board, every one of these stops with `not yet implemented`.

### The files

```
src/board.rs        checkpoint 1. The board: moves, apply and undo, score, game over
src/minimax.rs      checkpoint 2, then 3. Your agent
src/tournament.rs   checkpoint 3. The round robin
tests/my_tests.rs   checkpoint 1. Your tests of the board
src/bin/arena.rs    checkpoint 3. A playground for pitting heuristics against each other

src/agent.rs        the Agent trait, and FirstMove, Random, Greedy, and Human
src/game.rs         plays one game between two agents, with a clock
src/layout.rs       starting boards: bigger, with or without walls
src/player.rs       X and O
src/main.rs         the command line
tests/cp1.rs, cp2.rs, cp3.rs   the checkpoint tests
```

**Change only those five files**, plus the writeup at the bottom of this one. Your agent has to compile against our copy of everything else when it enters the tournament, so anything you change outside `minimax.rs` won't come with it. The arena is a scratch pad and isn't graded.


### Running your tests

There is one test file per checkpoint, plus your own. Run them from this top folder:

```bash
cargo test --test cp1        # the board
cargo test --test my_tests   # your tests of the board
cargo test --test cp2        # Minimax on 3x3
cargo test --test cp3        # 5x5, the heuristic, and the round robin
cargo test                   # all of them
```

Add part of a test's name to run just the matching ones: `cargo test --test cp1 undo`.

**If a test hangs**, your search is looking too far ahead. Full minimax on a 5x5 board never finishes, which is what checkpoint 3's depth limit is for. Press Ctrl-C and run the one test on its own.

## Your writeup

Answer the questions from the project handout here, under the headings below. Leave the headings where they are, and leave everything above this line alone. Answers should be about 2-3 sentences per question unless the handout says otherwise.

**Write the answers yourself.** AI can help you understand a question, but the words here have to be yours. The AI citation at the end is required: what you used, for what, and how. If you used none, say so.

### 1. Clone or undo
My code uses the undo method. The apply_move() makes the move, which is then evaluated and undo reverts the board back to the original position. Clone would make a copy of the board for each branch, making it more memory and time intensive.

### 2. One trait, many agents
With each struct, an agent can implement the Agent trait independently. Adding a classmate's agent would require changing the shared enum and the match function. However, all agent types would be in one place, and selecting between them could be easier.

### 3. Why `Vec<Box<dyn Agent>>`
Vec<Agent> would not work since Agent is not a type, while a vector needs a type in it and cannot accept a trait. Since an Agent is a trait it does not have a fixed size. Vec<dyn Agent> would not work because the compiler does not know the size of Agent when it compiles. Vec<Box<dyn Agent>> is fine because Box is a type which can fit in Vec while it also stores each agent on the heap and putting a fixed-size pointer in the vector.

### 4. How big is the tree
(Depth, Board)	Slowest X time	Slowest O time
2,5	                0.001s	        0s
3,5	                0.015s	        0s
4,5	                0.230s	        0s
2,7	                0.005s	        0s
3,7	                0.151s	        0s
4,7                	6.62s	        0s
The number of leaves grows approximately as O(n^(2d)). Since my heuristic examines the board in a fixed number of directions, each evaluation takes O(n^2). The 7×7 depth-4 result (6.62 seconds for X) demonstrates how quickly the search becomes expensive. Also while the display shows 0s, it means that it was not instantaneous but the time was below the displayed precision.

### 5. Your heuristic
My heuristic rewards completed runs, since it multiplies the board score by 3, open sequences containing two X marks and one empty cell, by adding 1, and open sequences containing two O marks and one empty cell, by subtracting 1. This is because an unfinished sequence of two marks has the potential to become a scoring run of three, so the agent should consider it before it is completed.

Agent	Points	Wins	Draws	Losses
BOB / heuristic (depth 4)	137	45	2	1
BOB / heuristic (depth 2)	100	31	7	10
Score only (depth 4)	57	15	12	21
Score only (depth 2)	42	11	9	28
Greedy	7	1	4	43

In this experiment, the heuristic made the larger difference, although increasing search depth helped too. One interesting observation is how much better the heuristic performed even at depth 2 than score-only did at depth 4.

### 6. Process
When I first implemented the recursive search function, I had difficulty getting the algorithm to correctly evaluate moves for both X and O. I had to debug how the best score was selected for each player and make sure that every move was undone before evaluating the next possibility. I worked through these issues in commits dcdf41e and 048cf32, eventually getting the recursive search to work correctly.
If I had more time I would love to work on a more effiicient function that could have more depth and maybe try out every single probability of board. 

### AI citation
I used ChatGPT to better understand the logic behind certain functions, clarify concepts, and check that my implementation addressed the project requirements. However, I wrote the code by myself. 
