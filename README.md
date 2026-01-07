# Metrics API (High-Performance Telemetry Service)

A high-performance telemetry & metrics ingestion API built with **Rust + Axum**.
This project focuses on **throughput, low latency, and efficient async processing**,
designed as an internal service for collecting metrics from multiple systems.

---

## Project Goals

- Learn **high-performance API development** with Rust
- Understand **async concurrency** using Tokio
- Implement **buffered ingestion & backpressure**
- Build a production-oriented Axum service
- Practice Rust ownership & memory-efficient patterns

---

## Use Case

This API acts as a **metrics ingestion service** for internal systems such as:
- microservices
- background workers
- CLI tools
- monitoring agents

Clients send metrics data to this service, which processes them asynchronously
and prepares them for aggregation or storage.

---

## Tech Stack

- **Rust (Edition 2021)**
- **Axum** – web framework
- **Tokio** – async runtime
- **Serde** – serialization
- **Tracing** – async logging
- **MPSC Channels** – buffering & concurrency

---

## Project Structure

```
src/
├─ main.rs # App bootstrap
├─ routes/ # Route definitions
├─ handlers/ # Request handlers
├─ models/ # Data models
├─ state/ # Shared application state
└─ error/ # Error handling (planned)
```

---

## Implemented Features

### Core
- Axum-based HTTP API
- Async runtime with Tokio
- Structured logging using `tracing`
- Shared application state
- Buffered metric ingestion using bounded channels

### Endpoints
- `POST /metrics` – ingest a single metric

---

## Planned Features (Roadmap)

### Phase 1 – Ingestion
- [ ] Batch metrics ingestion (`POST /metrics/batch`)
- [ ] Input validation
- [ ] Proper error handling & HTTP status codes

### Phase 2 – Performance & Reliability
- [ ] Backpressure handling
- [ ] Rate limiting
- [ ] Request size limits
- [ ] Graceful shutdown

### Phase 3 – Aggregation
- [ ] In-memory metric aggregation
- [ ] Time-windowed summaries
- [ ] Basic statistics (avg, min, max)

### Phase 4 – Observability
- [ ] Internal metrics (queue size, ingestion rate)
- [ ] Health check endpoint
- [ ] Structured error logs

### Phase 5 – Persistence (Optional)
- [ ] Database integration (PostgreSQL / ClickHouse)
- [ ] Async storage workers

### Phase 6 – Benchmarking
- [ ] Load testing (`wrk`, `hey`)
- [ ] Latency & throughput profiling
- [ ] Memory usage analysis

---

## Example Request

```bash
curl -X POST http://localhost:3000/metrics \
  -H "Content-Type: application/json" \
  -d '{
    "service": "auth-service",
    "name": "request_latency",
    "value": 12.5
  }'
```

## Learning Focus

This project intentionally avoids:

- ORMs
- heavy abstractions
- unnecessary frameworks

The goal is to learn Rust async and performance fundamentals, not just CRUD APIs.

---

## License

[MIT Licensed](https://github.com/catc0de1/axum-metrics-api?tab=MIT-1-ov-file)
