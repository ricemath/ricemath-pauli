# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### apply_sqrt_x

**In plain words:** Adds a partial flip of a chosen quantum bit to your stored operation. Use it when building a circuit that turns a bit partway rather than flipping it outright.

### apply_sqrt_x_dag

**In plain words:** Undoes the partial bit flip on a chosen quantum bit in your stored operation. Use it when retracing that step in a circuit calculation.

### apply_sqrt_y

**In plain words:** Adds a partial turn towards a flip with a sign change on a chosen quantum bit. Use it when your circuit needs a different turn from a plain partial bit flip.

### apply_sqrt_y_dag

**In plain words:** Reverses the partial turn towards a flip with a sign change on a chosen quantum bit. Use it to undo that turn while checking a circuit calculation.

### parse_pauli_sparse

**In plain words:** Reads a short list of quantum operations and their positions, treating unlisted positions as unchanged. Use it when a file describes changes at only a few places in a much larger register of quantum bits.

### write_pauli_sparse

**In plain words:** Writes a compact list of quantum operations with their positions, leaving out places where nothing happens. Use it to save a readable result without a long run of entries that mean do nothing.

### parse_pauli_reversed

**In plain words:** Reads a quantum operation label whose rightmost letter belongs to the first quantum bit. Use it when importing text from a program that lists the bits in that order.

### write_pauli_reversed

**In plain words:** Writes a quantum operation label with the first quantum bit at the right end. Use it when sending a result to a program that expects this order of letters.

### apply_cy

**In plain words:** Adds a step where a control quantum bit governs a flip with a sign change on another quantum bit. Use it when building a circuit in which the action on a bit depends on another bit.

### apply_iswap

**In plain words:** Adds an exchange of quantum bits with an extra change in how their states line up. Use it when your circuit needs this exchange rather than a plain swap.

### apply_iswap_dag

**In plain words:** Undoes the exchange of quantum bits and the extra change in how their states line up. Use it when retracing this kind of exchange in a circuit calculation.

### apply_sqrt_xx

**In plain words:** Adds a linked partial turn towards flipping both chosen quantum bits. Use it when building a circuit with a joint step rather than separate partial flips of each bit.

### apply_sqrt_xx_dag

**In plain words:** Reverses the linked partial turn towards flipping both chosen quantum bits. Use it when checking that a circuit can undo this joint step.

### apply_sqrt_yy

**In plain words:** Adds a linked partial turn towards flipping both chosen quantum bits with sign changes. Use it when a circuit needs this joint turn rather than the joint turn for plain flips.

### apply_sqrt_yy_dag

**In plain words:** Undoes the linked partial turn towards flipping both chosen quantum bits with sign changes. Use it when retracing that joint turn in a circuit calculation.

### apply_sqrt_zz

**In plain words:** Adds a linked partial turn towards changing the signs of both chosen quantum bits without flipping their values. Use it when building a circuit with a joint sign change step.

### apply_sqrt_zz_dag

**In plain words:** Reverses the linked partial turn towards changing the signs of both chosen quantum bits without flipping their values. Use it to undo that joint step when checking a circuit.
