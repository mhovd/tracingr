# Tracing Example with Custom R Formatter
# This example demonstrates how to use the tracing library with a custom
# formatter that prints log messages to the R console using rprintln

library(tracingr)

# Initialize the tracing subscriber
cat("=== Initializing Tracing System ===\n")
init_tracing()

cat("\n=== Example 1: Basic Tracing at Different Levels ===\n")
example_with_tracing(5L)

cat("\n=== Example 2: Warning with Negative Value ===\n")
example_with_tracing(-10L)

cat("\n=== Example 3: Error with High Value ===\n")
example_with_tracing(150L)

cat("\n=== Example 4: Tracing with Nested Spans ===\n")
example_with_spans(5L)

cat("\n=== Example 5: Error Handling with Tracing ===\n")
# This should succeed
result1 <- example_error_handling(42L)
cat("Result 1:", result1, "\n")

# This should fail and generate error logs
cat("\nTrying with invalid input:\n")
tryCatch({
  result2 <- example_error_handling("not a number")
  cat("Result 2:", result2, "\n")
}, error = function(e) {
  cat("Caught R error:", e$message, "\n")
})

cat("\n=== Example 6: Multiple Calls ===\n")
for (i in 1:3) {
  cat("\nIteration", i, ":\n")
  example_with_tracing(i * 10L)
}

cat("\n=== Done ===\n")
