# Each function of the C header is in the package, or has a reason below.
repo <- Sys.getenv("RICEMATH_PAULI_REPO")

# C name without the prefix: the name that the package has, and why.
exceptions <- c(
  identity = "pauli_identity",
  zero_state = "tableau_identity: a state is a tableau text",
  state_apply_gate = "apply_gate: a state is a tableau text",
  state_apply_circuit = "apply_circuit: a state is a tableau text",
  state_work_len = "none: the package makes the work memory",
  canonical_rows_len = "none: the package makes the row memory"
)

missing_functions <- function(header_names, available) {
  setdiff(header_names, c(available, names(exceptions)))
}

header_functions <- function(path) {
  text <- readLines(path)
  hits <- regmatches(text, regexpr("rm_pauli_[a-z0-9_]+\\(", text))
  sort(unique(sub("\\($", "", sub("^rm_pauli_", "", hits))))
}

test_that("each function of the C header is in the package", {
  skip_if(!nzchar(repo), "RICEMATH_PAULI_REPO is not set")
  header <- header_functions(file.path(repo, "capi", "include", "ricemath_pauli.h"))
  expect_gt(length(header), 70)
  expect_identical(missing_functions(header, getNamespaceExports("ricemathpauli")), character(0))
})

test_that("the coverage check fails and names a function that is not there", {
  have <- c("weight", "support")
  expect_identical(missing_functions(c("weight", "measure_z"), have), "measure_z")
})
