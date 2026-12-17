# The examples of r/README.md print the output that the page shows.
repo <- Sys.getenv("RICEMATH_PAULI_REPO")

test_that("the README examples give the printed output", {
  skip_if(!nzchar(repo), "RICEMATH_PAULI_REPO is not set")
  lines <- readLines(file.path(repo, "r", "README.md"))
  block <- function(start) {
    end <- start + which(lines[-seq_len(start)] == "```")[1]
    lines[seq_len(end - start - 1) + start]
  }
  code <- which(lines == "```r")
  output <- which(lines == "```text")
  expect_identical(length(code), length(output))
  env <- new.env()
  for (i in seq_along(code)) {
    printed <- capture.output(eval(parse(text = block(code[i])), env))
    expect_identical(printed, block(output[i]))
  }
})
