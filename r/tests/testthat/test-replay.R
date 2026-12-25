# Replay the fixture tables of the repository. RICEMATH_PAULI_REPO names the repository.
repo <- Sys.getenv("RICEMATH_PAULI_REPO")

read_table <- function(file) {
  lines <- readLines(file.path(repo, "tests", file))
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  cells <- strsplit(lines, "\t", fixed = TRUE)
  out <- as.data.frame(do.call(rbind, cells[-1]))
  names(out) <- cells[[1]]
  out
}

circuit <- function(text) if (text == "-") character(0) else strsplit(text, ";", fixed = TRUE)[[1]]
joined <- function(gates) if (length(gates)) paste(gates, collapse = ";") else "-"

# The result of one row, in the text form of the "o" column.
actual <- function(file, r) {
  f <- r[["function"]]
  n <- as.numeric(r[["n"]])
  text <- function(v) if (is.logical(v)) tolower(as.character(v)) else as.character(v)
  switch(file,
    "fixtures/sizes.tsv" = text(match.fun(f)(n)),
    "fixtures/paulis.tsv" = switch(f,
      weight = text(weight(r$a)),
      support = if (length(support(r$a))) paste(support(r$a), collapse = ",") else "-",
      text(match.fun(f)(r$a, r$b))),
    "fixtures/ops.tsv" = switch(f,
      inverse = inverse(r$a),
      match.fun(f)(r$a, r$b)),
    "fixtures/gates.tsv" = apply_gate(r$tableau, r$gate),
    "fixtures/python.tsv" = match.fun(f)(circuit(r$circuit), r$pauli),
    "data/circuit_ops.tsv" = joined(match.fun(f)(n, circuit(r$circuit))),
    "data/conjugate_inverse.tsv" = conjugate_inverse(r$tableau, r$pauli),
    "data/pauli_to_z.tsv" = if (f == "pauli_to_z_bound") text(pauli_to_z_bound(n)) else {
      out <- pauli_to_z_circuit(r$pauli)
      paste0(joined(out$gates), "|", out$target)
    },
    "data/propagate.tsv" = match.fun(f)(circuit(r$circuit), r$pauli),
    "data/reversed_text.tsv" = sub("^i", "+i", write_pauli_reversed(parse_pauli_reversed(r$input))),
    "data/sparse_text.tsv" = if (f == "parse_pauli_sparse") parse_pauli_sparse(r$input, n) else write_pauli_sparse(r$input),
    "data/sqrt_gates.tsv" = match.fun(f)(r$tableau, as.numeric(r$q)),
    "data/sqrt_pp.tsv" = ,
    "data/two_more.tsv" = match.fun(f)(r$tableau, as.numeric(r$a), as.numeric(r$b)))
}

files <- c("fixtures/sizes.tsv", "fixtures/paulis.tsv", "fixtures/ops.tsv", "fixtures/gates.tsv",
  "fixtures/python.tsv", "data/circuit_ops.tsv", "data/conjugate_inverse.tsv", "data/pauli_to_z.tsv",
  "data/propagate.tsv", "data/reversed_text.tsv", "data/sparse_text.tsv", "data/sqrt_gates.tsv",
  "data/sqrt_pp.tsv", "data/two_more.tsv")

for (file in files) {
  test_that(paste("replay", file), {
    skip_if(!nzchar(repo), "RICEMATH_PAULI_REPO is not set")
    rows <- read_table(file)
    expect_gt(nrow(rows), 0)
    cols <- as.list(rows)
    got <- vapply(seq_len(nrow(rows)), function(i) {
      tryCatch(actual(file, lapply(cols, `[[`, i)), error = function(e) paste("ERROR", conditionMessage(e)))
    }, character(1))
    got[rows$o == "ERROR" & startsWith(got, "ERROR")] <- "ERROR"
    bad <- which(got != rows$o)
    expect_true(length(bad) == 0, info = paste("rows", toString(head(bad)), "got", toString(head(got[bad])), "want", toString(head(rows$o[bad]))))
  })
}

test_that("replay the tableaux of the fixtures", {
  skip_if(!nzchar(repo), "RICEMATH_PAULI_REPO is not set")
  rows <- read_table("fixtures/tableaux.tsv")
  # One expectation for each check: one for each row would make the run slow.
  check <- function(i) {
    n <- as.integer(rows$n[i])
    tableau <- rows$tableau[i]
    lines <- strsplit(tableau, ",", fixed = TRUE)[[1]]
    ch <- matrix(unlist(strsplit(sub("^[+-]", "", lines), "", fixed = TRUE)), 2 * n, n, byrow = TRUE)
    bits <- cbind(ch == "X" | ch == "Y", ch == "Z" | ch == "Y") + 0L
    ok <- rows$symplectic[i] == "true"
    if (!identical(is_symplectic(bits), ok)) return(FALSE)
    if (!ok) return(inherits(tryCatch(parse_tableau(tableau), pauli_error = identity), "pauli_error"))
    identical(parse_tableau(tableau), tableau) &&
      identical(write_tableau(tableau), tableau) &&
      # "-" with another tableau is a row with no known circuit
      (rows$circuit[i] == "-" ||
        identical(apply_circuit(tableau_identity(n), circuit(rows$circuit[i])), tableau)) &&
      identical(tableau_row(tableau, 2 * n - 1), lines[2 * n]) &&
      # synthesis gives a circuit for the same tableau
      identical(apply_circuit(tableau_identity(n), synthesize(tableau)), tableau)
  }
  good <- vapply(seq_len(nrow(rows)), check, logical(1))
  expect_identical(head(rows$id[!good]), head(rows$id[0]))
})

test_that("replay the text cases of the fixtures", {
  skip_if(!nzchar(repo), "RICEMATH_PAULI_REPO is not set")
  rows <- read_table("fixtures/text.tsv")
  for (i in seq_len(nrow(rows))) {
    f <- match.fun(rows[["function"]][i])
    want <- rows$o[i]
    if (grepl("^[+-]", want)) {
      expect_identical(f(rows$input[i]), want, info = rows$input[i])
    } else {
      expect_error(f(rows$input[i]), class = "pauli_error", info = rows$input[i])
    }
  }
})

test_that("replay the state measurements of the fixtures", {
  skip_if(!nzchar(repo), "RICEMATH_PAULI_REPO is not set")
  # This file has its column names in a comment line, so read it with fixed names.
  lines <- readLines(file.path(repo, "tests", "data", "state_measure.tsv"))
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  rows <- as.data.frame(do.call(rbind, strsplit(lines, "\t", fixed = TRUE)))
  names(rows) <- c("kind", "n", "circuit", "arg", "bit", "outcome", "random", "prob", "group")
  check <- function(i) {
    n <- as.integer(rows$n[i])
    t <- apply_circuit(tableau_identity(n), circuit(rows$circuit[i]))
    bit <- as.integer(rows$bit[i])
    arg <- rows$arg[i]
    want <- strsplit(rows$group[i], ",", fixed = TRUE)[[1]]
    in_group <- function(state) {
      length(want) == 2^n && all(vapply(want, function(g) expectation(state, g) == 1L, logical(1)))
    }
    if (rows$kind[i] == "expect") return(expectation(t, arg) == as.integer(rows$outcome[i]))
    if (rows$kind[i] == "group") return(in_group(t) && length(stabilizer_canonical_form(t)) == n)
    m <- switch(rows$kind[i],
      z = measure_z(t, regexpr("Z", substring(arg, 2), fixed = TRUE) - 1L, bit),
      pauli = measure_pauli(t, arg, bit),
      reset = reset_z(t, as.integer(arg), bit))
    m$outcome == as.integer(rows$outcome[i]) && m$random == (rows$random[i] == "1") && in_group(m$state)
  }
  good <- vapply(seq_len(nrow(rows)), check, logical(1))
  expect_identical(head(which(!good)), integer(0))
})

test_that("canonical form and states_equal follow the state", {
  bell <- apply_circuit(tableau_identity(2), c("H 0", "CX 0 1"))
  other <- apply_circuit(tableau_identity(2), c("H 1", "CX 1 0"))
  expect_identical(stabilizer_canonical_form(bell), c("+XX", "+ZZ"))
  expect_true(states_equal(bell, other))
  expect_false(states_equal(bell, tableau_identity(2)))
})

test_that("the new state functions raise pauli_error for invalid input", {
  bell <- apply_circuit(tableau_identity(2), c("H 0", "CX 0 1"))
  err <- function(expr) tryCatch(expr, pauli_error = function(e) e$kind_name)
  expect_identical(err(measure_z(bell, 2, 0)), "invalid_input")
  expect_identical(err(reset_z(bell, 5, 0)), "invalid_input")
  expect_identical(err(measure_pauli(bell, "+Z", 0)), "size_mismatch")
  expect_identical(err(expectation(bell, "+Z")), "size_mismatch")
  expect_identical(err(states_equal(bell, tableau_identity(3))), "size_mismatch")
  expect_error(measure_z(bell, 0, 2))
})
