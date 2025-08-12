# Rust TLS Handshake Analyzer

Lightweight TLS handshake detector for offline PCAP triage.

## Build
```bash
cargo build --release
```

## Use
```bash
./target/release/tls-handshake-analyzer capture.pcap
```

## Output
Lines indicating detected TLS handshake records.
