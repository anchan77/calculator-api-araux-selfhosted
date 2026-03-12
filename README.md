# Calculator API

A REST API for basic arithmetic operations, built with Rust and Actix-web.

## Endpoints

- `POST /add` — Add two numbers
- `POST /subtract` — Subtract two numbers
- `POST /multiply` — Multiply two numbers
- `POST /divide` — Divide two numbers

Request body: `{"a": <number>, "b": <number>}`

Response body: `{"result": <number>}`

## Running

```bash
cargo run
```

The server listens on `0.0.0.0:8000` by default. Set the `PORT` environment variable to use a different port.

## Tests

```bash
cargo test
```
