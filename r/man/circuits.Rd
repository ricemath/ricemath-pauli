\name{circuits}
\alias{apply_gate}
\alias{apply_circuit}
\alias{synthesize}
\alias{invert_circuit}
\alias{cancel_inverse_pairs}
\alias{propagate_pauli}
\alias{propagate_pauli_back}
\alias{pauli_to_z_circuit}
\title{Circuits}
\description{A gate is text such as "H 0" or "CX 0 1"; a circuit is a character vector of gates.}
\usage{
apply_gate(t, gate)
apply_circuit(t, gates)
synthesize(t)
invert_circuit(n, gates)
cancel_inverse_pairs(n, gates)
propagate_pauli(gates, p)
propagate_pauli_back(gates, p)
pauli_to_z_circuit(p)
}
\arguments{
\item{t}{See the description and r/README.md.}
\item{gate}{See the description and r/README.md.}
\item{gates}{See the description and r/README.md.}
\item{n}{See the description and r/README.md.}
\item{p}{See the description and r/README.md.}
}
\value{The result described for each function in r/README.md.}
