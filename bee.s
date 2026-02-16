.name "bee"
.description "I multiply to survive"

loop:
    live %2          # Tell the VM Player 2 is alive
    fork %0          # Create a clone of this process at the same PC
    zjmp %:loop      # Jump back to the start of the loop
