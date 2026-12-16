cd /home/runner/work/runpool/runpool
cargo test --locked 2>&1 | grep -E "test result|FAILED|^error" > /tmp/atomaton-workspace/v1.log
cargo test --locked --features gui 2>&1 | grep -E "test result|FAILED|^error|^warning" > /tmp/atomaton-workspace/v2.log
cargo clippy --locked --all-targets -- -D warnings > /tmp/atomaton-workspace/v3.log 2>&1
cargo clippy --locked --all-targets --features gui -- -D warnings > /tmp/atomaton-workspace/v4.log 2>&1
cargo fmt --check > /tmp/atomaton-workspace/v5.log 2>&1; echo "fmt=$?" >> /tmp/atomaton-workspace/v5.log
echo done > /tmp/atomaton-workspace/vdone
