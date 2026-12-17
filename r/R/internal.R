# Gate names in the order of the C gate kinds 0 to 8.
.gate_names <- c("H", "S", "SDG", "X", "Y", "Z", "CX", "CZ", "SWAP")

# Raise the condition of a failed library call.
.pauli_stop <- function(code, kind_name, field, reason) {
  position <- code %/% 256L - 1L
  text <- paste0("ricemath-pauli: ", kind_name,
    if (nzchar(field)) paste0(" (", field, ")"),
    if (nzchar(reason)) paste0(": ", reason))
  stop(structure(class = c("pauli_error", "error", "condition"),
    list(message = text, call = NULL, code = code, kind = code %% 256L,
      kind_name = kind_name, position = position, field = field, reason = reason)))
}

# Text gates to list(kind, a, b) of integers.
.gates <- function(gates) {
  gates <- as.character(gates)
  parts <- strsplit(gates, " +")
  one <- function(p) {
    kind <- match(p[1], .gate_names) - 1L
    want <- if (isTRUE(kind >= 6L)) 3L else 2L
    q <- suppressWarnings(as.integer(p[-1]))
    if (is.na(kind) || length(p) != want || !all(grepl("^[0-9]+$", p[-1])) || anyNA(q)) {
      stop("bad gate: write a gate as \"H 0\" or \"CX 0 1\"", call. = FALSE)
    }
    c(kind, q, if (want == 2L) 0L)
  }
  m <- vapply(parts, one, integer(3))
  list(as.integer(m[1, ]), as.integer(m[2, ]), as.integer(m[3, ]))
}

# list(kind, a, b) to text gates.
.gate_text <- function(g) {
  kind <- g[[1]]
  out <- paste(.gate_names[kind + 1L], g[[2]])
  two <- kind >= 6L
  out[two] <- paste(out[two], g[[3]][two])
  if (length(kind)) out else character(0)
}

.is_symplectic <- function(bits) {
  d <- dim(bits)
  if (length(d) != 2L || d[1] != d[2] || d[1] < 2L || d[1] %% 2L != 0L || !all(bits %in% c(0, 1))) {
    stop("bits must be a 2n by 2n matrix of 0 and 1", call. = FALSE)
  }
  storage.mode(bits) <- "integer"
  .Call(r_is_symplectic, d[1] %/% 2L, bits)
}
