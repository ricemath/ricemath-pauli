# Input that the library rejects gives an R error, and the session goes on.
caught <- function(expr) tryCatch(expr, pauli_error = function(e) e)

test_that("rejected input raises pauli_error with its kind", {
  e <- caught(parse_pauli("XQ"))
  expect_identical(e$kind_name, "parse")
  expect_identical(caught(product("X", "XX"))$kind_name, "size_mismatch")
  expect_identical(caught(apply_h("+X,+Z", 1))$kind_name, "invalid_input")
  expect_identical(caught(apply_cx(tableau_identity(2), 0, 0))$kind_name, "invalid_input")
  expect_identical(caught(parse_tableau("+X,+X"))$kind_name, "not_symplectic")
  expect_identical(caught(tableau_identity(0))$kind_name, "invalid_input")
  expect_identical(caught(pauli_identity(16385))$kind_name, "invalid_input")
  expect_identical(caught(random_clifford(0))$kind_name, "invalid_input")
  expect_identical(caught(random_pauli(20000))$kind_name, "invalid_input")
  expect_identical(caught(synthesis_bound(0))$kind_name, "invalid_input")
  expect_identical(caught(set_letter("X", 0, "Q"))$kind_name, "invalid_input")
})

test_that("every function survives bad arguments", {
  names <- getNamespaceExports("ricemathpauli")
  bad <- list(NULL, NA, -1, 1.5, 1e30, "", "?", c("X", "Z"), strrep("X", 20000), strrep(",", 5000), 5L)
  for (name in names) {
    f <- get(name, asNamespace("ricemathpauli"))
    count <- length(formals(f))
    for (value in bad) {
      tryCatch(do.call(f, rep(list(value), count)), error = function(e) NULL, warning = function(w) NULL)
    }
  }
  expect_identical(weight("XZ"), 2L)
})
