use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use soul_lib::compiler::tokens::lexer::Lexer;
extern crate soul_lib;
use std::{hint::black_box, time::Duration};

// Generate test source code of various sizes
fn generate_test_code(size: usize) -> String {
    let base_code = r#"
func fibonacci(n: int) -> int {
    if (n <= 1) {
        return n;
    }
    return fibonacci(n - 1) + fibonacci(n - 2);
}

struct Point {
    x: f64,
    y: f64,
}

enum Result<T, E> {
    Ok(T),
    Err(E)
}

func process_data(data: Vec<int>, threshold: int) -> Result<Vec<int>, String> {
    let mut filtered = Vec::new();
    for item in data {
        if (item > threshold) {
            filtered.push(item * 2);
        }
    }
    return Ok(filtered);
}

func main() -> int {
    let numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let result = process_data(numbers, 5);
    
    match result {
        Ok(values) => {
            println("Processed values:");
            for val in values {
                println(val);
            }
        },
        Err(error) => {
            println("Error: " + error);
            return 1;
        }
    }
    
    let fib_result = fibonacci(10);
    println("Fibonacci(10) = " + fib_result);
    
    return 0;
}
"#;

    // Repeat the base code to reach the desired size
    let target_chars = size;
    let base_len = base_code.len();
    let repeat_count = (target_chars / base_len).max(1);

    let mut result = String::with_capacity(target_chars);
    for i in 0..repeat_count {
        result.push_str(&format!("// Copy {} of base code\n", i + 1));
        result.push_str(base_code);
        result.push('\n');
    }

    // Truncate to exact size if needed
    if result.len() > target_chars {
        result.truncate(target_chars);
    }

    result
}

fn bench_lexer(c: &mut Criterion) {
    let mut group = c.benchmark_group("lexer_scaling");

    for size in [10_000].iter() {
        let source = generate_test_code(*size);
        group.throughput(Throughput::Bytes(*size as u64));

        group.bench_with_input(
            BenchmarkId::new("lexer", format!("{}kb", size / 1000)),
            size,
            |b, _| {
                b.iter(|| {
                    let mut lexer = Lexer::new(black_box(&source));
                    let tokens = lexer.collect_results();
                    black_box(tokens);
                })
            },
        );
    }
    group.finish();
}

criterion_group!(
    name = benches;
    config = Criterion::default()
        .measurement_time(Duration::from_secs(10))
        .sample_size(100);
    targets =
        bench_lexer,
);

criterion_main!(benches);
