\name{tableaux}
\alias{tableau_identity}
\alias{tableau_row}
\alias{conjugate}
\alias{conjugate_inverse}
\alias{compose}
\alias{inverse}
\alias{random_clifford}
\alias{is_symplectic}
\alias{measure_z}
\alias{reset_z}
\alias{measure_pauli}
\alias{expectation}
\alias{stabilizer_canonical_form}
\alias{states_equal}
\title{Tableaux}
\description{A tableau is text such as "+Z,+X". bits is a 2n by 2n matrix of 0 and 1.}
\usage{
tableau_identity(n)
tableau_row(t, r)
conjugate(t, p)
conjugate_inverse(t, p)
compose(first, second)
inverse(t)
random_clifford(n)
is_symplectic(bits)
states_equal(a, b)
stabilizer_canonical_form(t)
expectation(t, p)
measure_pauli(t, p, random_bit = 0)
reset_z(t, qubit, random_bit = 0)
measure_z(t, qubit, random_bit = 0)
}
\arguments{
\item{n}{See the description and r/README.md.}
\item{t}{See the description and r/README.md.}
\item{r}{See the description and r/README.md.}
\item{p}{See the description and r/README.md.}
\item{first}{See the description and r/README.md.}
\item{second}{See the description and r/README.md.}
\item{qubit}{See the description and r/README.md.}
\item{random_bit}{See the description and r/README.md.}
\item{a}{See the description and r/README.md.}
\item{b}{See the description and r/README.md.}
\item{bits}{See the description and r/README.md.}
}
\value{The result described for each function in r/README.md.}
