apply_gate <- function(t, gate) {
  if (length(gate) != 1L) stop("gate must be one string")
  g <- .gates(gate)
  .Call(r_apply_gate, t, g[[1]], g[[2]], g[[3]])
}
apply_circuit <- function(t, gates) {
  g <- .gates(gates)
  .Call(r_apply_circuit, t, g[[1]], g[[2]], g[[3]])
}
synthesize <- function(t) .gate_text(.Call(r_synthesize, t))
invert_circuit <- function(n, gates) {
  g <- .gates(gates)
  .gate_text(.Call(r_invert_circuit, n, g[[1]], g[[2]], g[[3]]))
}
cancel_inverse_pairs <- function(n, gates) {
  g <- .gates(gates)
  .gate_text(.Call(r_cancel_inverse_pairs, n, g[[1]], g[[2]], g[[3]]))
}
propagate_pauli <- function(gates, p) {
  g <- .gates(gates)
  .Call(r_propagate_pauli, g[[1]], g[[2]], g[[3]], p)
}
propagate_pauli_back <- function(gates, p) {
  g <- .gates(gates)
  .Call(r_propagate_pauli_back, g[[1]], g[[2]], g[[3]], p)
}
pauli_to_z_circuit <- function(p) {
  out <- .Call(r_pauli_to_z_circuit, p)
  list(gates = .gate_text(out[[1]]), target = out[[2]])
}
