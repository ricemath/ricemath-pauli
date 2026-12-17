\name{tableaux}
\alias{tableau_identity}
\alias{tableau_row}
\alias{conjugate}
\alias{conjugate_inverse}
\alias{compose}
\alias{inverse}
\alias{random_clifford}
\alias{is_symplectic}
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
}
\arguments{
\item{n}{See the description and r/README.md.}
\item{t}{See the description and r/README.md.}
\item{r}{See the description and r/README.md.}
\item{p}{See the description and r/README.md.}
\item{first}{See the description and r/README.md.}
\item{second}{See the description and r/README.md.}
\item{bits}{See the description and r/README.md.}
}
\value{The result described for each function in r/README.md.}
