\name{gates}
\alias{apply_h}
\alias{apply_s}
\alias{apply_s_dag}
\alias{apply_x}
\alias{apply_y}
\alias{apply_z}
\alias{apply_sqrt_x}
\alias{apply_sqrt_x_dag}
\alias{apply_sqrt_y}
\alias{apply_sqrt_y_dag}
\alias{apply_cx}
\alias{apply_cy}
\alias{apply_cz}
\alias{apply_swap}
\alias{apply_iswap}
\alias{apply_iswap_dag}
\alias{apply_sqrt_xx}
\alias{apply_sqrt_xx_dag}
\alias{apply_sqrt_yy}
\alias{apply_sqrt_yy_dag}
\alias{apply_sqrt_zz}
\alias{apply_sqrt_zz_dag}
\title{Gates}
\description{t is a tableau as text. Qubits are numbered from 0. The result is the new tableau.}
\usage{
apply_h(t, q)
apply_s(t, q)
apply_s_dag(t, q)
apply_x(t, q)
apply_y(t, q)
apply_z(t, q)
apply_sqrt_x(t, q)
apply_sqrt_x_dag(t, q)
apply_sqrt_y(t, q)
apply_sqrt_y_dag(t, q)
apply_cx(t, control, target)
apply_cy(t, control, target)
apply_cz(t, a, b)
apply_swap(t, a, b)
apply_iswap(t, a, b)
apply_iswap_dag(t, a, b)
apply_sqrt_xx(t, a, b)
apply_sqrt_xx_dag(t, a, b)
apply_sqrt_yy(t, a, b)
apply_sqrt_yy_dag(t, a, b)
apply_sqrt_zz(t, a, b)
apply_sqrt_zz_dag(t, a, b)
}
\arguments{
\item{t}{See the description and r/README.md.}
\item{q}{See the description and r/README.md.}
\item{control}{See the description and r/README.md.}
\item{target}{See the description and r/README.md.}
\item{a}{See the description and r/README.md.}
\item{b}{See the description and r/README.md.}
}
\value{The result described for each function in r/README.md.}
