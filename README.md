# Rust Job Queue

A simple job queue system built with Rust. The goal of this project is to learn and build a reliable backend system that can accept jobs, store them, and process them in the background.

## Tech Stack

- **Rust** — Main programming language
- **Tokio** — Async runtime
- **Axum** — HTTP API
- **PostgreSQL** — Store users and job information
- **Redis** — Job queue

## Planned Features

- User signup and login
- Create and manage jobs through an API
- Store job information in PostgreSQL
- Process jobs in the background using workers
- Retry failed jobs
- Track job status and errors
- Add tests for important parts of the system

## Project Structure

The code is organized into separate modules to keep things simple and easy to maintain.

- `api` — HTTP routes and request handling
- `services` — Application logic
- `store` — Database operations
- `queue` — Redis queue operations
- `worker` — Background job processing
- `models` — Shared data structures
- `config.rs` — Application configuration
- `startup.rs` — Application setup
- `telemetry.rs` — Logging and diagnostics

## Getting Started

### Prerequisites

Make sure you have the following installed:

- Rust and Cargo
- PostgreSQL
- Redis

### Run the Project

Clone the repository:

```bash
git clone <repository-url>
cd <project-directory>
```

Configure the required environment variables, such as the database connection URL and Redis URL.

Then run the application:

```bash
cargo run
```

Run the tests:

```bash
cargo test
```

## Project Status

This project is a work in progress. I'm building it step by step, starting with the API and database setup, followed by job creation, queue processing, and failure handling.

The main goal is to understand how to build a practical async backend in Rust with clear module boundaries, proper error handling, and reliable job processing.
