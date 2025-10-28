use extendr_api::prelude::*;
use tracing::{debug, error, info, trace, warn, Level};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::Layer;

use std::fmt;
use std::sync::Mutex;

/// Custom formatter layer that prints tracing events using rprintln
struct RFormatLayer;

impl<S> Layer<S> for RFormatLayer
where
    S: tracing::Subscriber,
{
    fn on_event(
        &self,
        event: &tracing::Event<'_>,
        _ctx: tracing_subscriber::layer::Context<'_, S>,
    ) {
        // Format the event
        let metadata = event.metadata();
        let level = metadata.level();
        let target = metadata.target();

        // Create a visitor to extract field values
        let mut visitor = FieldVisitor::default();
        event.record(&mut visitor);

        // Format the log message with color codes based on level
        let level_str = match *level {
            Level::ERROR => "\x1b[31mERROR\x1b[0m", // Red
            Level::WARN => "\x1b[33mWARN\x1b[0m",   // Yellow
            Level::INFO => "\x1b[32mINFO\x1b[0m",   // Green
            Level::DEBUG => "\x1b[36mDEBUG\x1b[0m", // Cyan
            Level::TRACE => "\x1b[35mTRACE\x1b[0m", // Magenta
        };

        let message = if visitor.fields.is_empty() {
            format!("[{}] {}: (no fields)", level_str, target)
        } else {
            format!("[{}] {}: {}", level_str, target, visitor.fields)
        };

        // Use rprintln to print to R console
        rprintln!("{}", message);
    }
}

/// Visitor to extract field values from tracing events
#[derive(Default)]
struct FieldVisitor {
    fields: String,
}

impl tracing::field::Visit for FieldVisitor {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn fmt::Debug) {
        if !self.fields.is_empty() {
            self.fields.push_str(", ");
        }
        self.fields
            .push_str(&format!("{}={:?}", field.name(), value));
    }
}

/// Initialize the tracing subscriber with the custom R formatter
/// @export
#[extendr]
fn init_tracing() {
    // Create a subscriber with our custom layer
    let subscriber = tracing_subscriber::registry().with(RFormatLayer);

    // Set as global default
    let _ = tracing::subscriber::set_global_default(subscriber);

    rprintln!("Tracing initialized with R formatter");
}

/// Example function that demonstrates tracing at different levels
/// @export
#[extendr]
fn example_with_tracing(value: i32) {
    trace!(value, "This is a trace message");
    debug!(value, computation = value * 2, "Processing value");
    info!(value, "Processing item");

    if value < 0 {
        warn!(value, "Negative value detected");
    }

    if value > 100 {
        error!(value, "Value exceeds maximum threshold");
    }

    info!(result = value * value, "Computation complete");
}

/// Example function with nested tracing spans
/// @export
#[extendr]
fn example_with_spans(n: i32) {
    let span = tracing::span!(Level::INFO, "outer_operation", n);
    let _enter = span.enter();

    info!("Starting outer operation");

    for i in 0..n {
        let inner_span = tracing::span!(Level::DEBUG, "inner_loop", iteration = i);
        let _inner_enter = inner_span.enter();

        debug!(i, "Processing iteration");

        if i % 2 == 0 {
            trace!(i, "Even number");
        }
    }

    info!("Outer operation complete");
}

/// Example that simulates error handling with tracing
/// @export
#[extendr]
fn example_error_handling(x: Robj) -> Result<String> {
    info!("Starting error handling example");

    let value: Result<i32> = x.try_into();

    match value {
        Ok(v) => {
            debug!(value = v, "Successfully parsed integer");
            info!(result = v * 2, "Calculation successful");
            Ok(format!("Result: {}", v * 2))
        }
        Err(e) => {
            error!(error = ?e, "Failed to parse input as integer");
            warn!("Returning error to R");
            Err(Error::Other("Input must be an integer".to_string()))
        }
    }
}

/// Return string `"Hello world!"` to R.
/// @export
#[extendr]
fn hello_world() -> &'static str {
    "Hello world!"
}

// Macro to generate exports.
// This ensures exported functions are registered with R.
// See corresponding C code in `entrypoint.c`.
extendr_module! {
    mod tracingr;
    fn hello_world;
    fn init_tracing;
    fn example_with_tracing;
    fn example_with_spans;
    fn example_error_handling;
}
