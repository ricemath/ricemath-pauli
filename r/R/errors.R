error_kind <- function(code) .Call(r_error_kind, code)
error_kind_name <- function(code) .Call(r_error_kind_name, code)
version <- function() .Call(r_version)
