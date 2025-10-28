# Tracing Example

This example demonstrates how to use the Rust `tracing` library with a custom formatter that integrates with R through `extendr`'s `rprintln!` macro.

## Features

### Custom Tracing Layer
The implementation includes a custom `RFormatLayer` that:
- Intercepts tracing events from the Rust code
- Formats them with colored output based on log level
- Prints them to the R console using `rprintln!`
- Extracts and displays field values from structured logging

### Log Levels
The example supports all standard tracing levels:
- **TRACE** (Magenta): Most verbose, detailed execution flow
- **DEBUG** (Cyan): Debugging information
- **INFO** (Green): General informational messages
- **WARN** (Yellow): Warning messages
- **ERROR** (Red): Error messages

### Example Functions

#### `init_tracing()`
Initializes the tracing subscriber with the custom R formatter. Must be called before using any tracing features.

#### `example_with_tracing(value)`
Demonstrates basic tracing at different levels:
- Trace-level logging for detailed flow
- Debug-level logging with computed values
- Info-level logging for general progress
- Conditional warnings for negative values
- Conditional errors for values over 100

#### `example_with_spans(n)`
Demonstrates nested tracing spans:
- Creates an outer span for the main operation
- Creates inner spans for each iteration
- Shows how spans provide context for logs

#### `example_error_handling(x)`
Demonstrates error handling with tracing:
- Logs the attempt to parse input
- Logs success or failure
- Uses structured logging with error details

## Usage

```r
library(tracingr)

# Initialize tracing
init_tracing()

# Run examples
example_with_tracing(50L)
example_with_spans(3L)
result <- example_error_handling(42L)
```

## Running the Example

From the package directory:

```r
source("examples/tracing_example.R")
```

## How It Works

1. **Custom Layer**: The `RFormatLayer` implements the `tracing_subscriber::Layer` trait
2. **Event Handling**: The `on_event` method intercepts all tracing events
3. **Field Extraction**: A custom `FieldVisitor` extracts structured fields from events
4. **R Integration**: `rprintln!` sends formatted output directly to the R console
5. **Color Coding**: ANSI color codes make different log levels visually distinct

## Implementation Details

### Rust Side
- Uses `tracing` for instrumentation
- Uses `tracing-subscriber` for the subscriber infrastructure
- Custom `Layer` implementation for R-specific formatting
- `rprintln!` macro from `extendr-api` for console output

### R Side
- Standard R package structure
- Functions are automatically wrapped by `extendr`
- No special R dependencies needed

## Benefits

- **Native Integration**: Logs appear directly in the R console
- **Structured Logging**: Can attach arbitrary fields to log events
- **Performance**: Tracing has minimal overhead when disabled
- **Flexibility**: Easy to customize the formatter for different needs
- **Rust Ecosystem**: Can use any Rust library that uses `tracing`
