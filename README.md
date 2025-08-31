# parallel_log_analyzer
Parallel Log Analyzer using Rayon

### Create example.log in the project root:
```text
INFO User login successful
WARN Disk space low
ERROR Database connection failed
INFO Request handled
ERROR Timeout occurred
WARN CPU temperature high
```

### Run the analyzer
```bash
cargo run
```

### ✅ You’ll see categorized counts like:
```bash
Log analysis completed in: 1.23ms
Summary:
  INFO: 2
  WARN: 2
  ERROR: 2
```
