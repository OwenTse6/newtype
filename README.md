# newtype

newtype is an HTTP latency CLI tool written in the Rust language.

## The mission

newtype is a tool that tracks and returns the time it takes for a web server to respond to a request. It sends this request multiple times, and reports back each response time, along with the shortest, longest, and average time. This tool is useful to check how fast and consistent a web server is.

## How to run it

Type 'cargo run.'

```bash
cargo run
```

## Discoveries

The initial version used a setup where a new connection was created with every request. This resulted in longer response times, with an average of 141 ms. This has been swapped out with a reusable client model, where it reuses a connection rather than using a new one each request. This has significantly bumped the response times down, averaging around 68 ms. Reusing the connection skips having to set up TCP and TLS handshakes following the initial request.

## Example outputs:

| Method               | Min   | Max    | Average |
|----------------------|-------|--------|---------|
| New connection each  | 99 ms | 258 ms | 141 ms  |
| Reused client        | 29 ms | 273 ms | 68 ms   |

<details>

<summary>Full outputs:</summary>

Initial method:

200 OK in 232 ms								
200 OK in 130 ms
200 OK in 113 ms
200 OK in 99 ms
200 OK in 126 ms
200 OK in 101 ms
200 OK in 106 ms
200 OK in 114 ms
200 OK in 131 ms
200 OK in 120 ms
200 OK in 121 ms
200 OK in 137 ms
200 OK in 173 ms
200 OK in 149 ms
200 OK in 140 ms
200 OK in 258 ms
200 OK in 150 ms
200 OK in 134 ms
200 OK in 142 ms
200 OK in 153 ms
Min time taken: 99 ms
Most time taken: 258 ms
Average time taken: 141 ms

Reusable client method:

200 OK in 273 ms
200 OK in 51 ms
200 OK in 147 ms
200 OK in 56 ms
200 OK in 46 ms
200 OK in 68 ms
200 OK in 61 ms
200 OK in 52 ms
200 OK in 33 ms
200 OK in 37 ms
200 OK in 56 ms
200 OK in 31 ms
200 OK in 35 ms
200 OK in 31 ms
200 OK in 40 ms
200 OK in 29 ms
200 OK in 158 ms
200 OK in 66 ms
200 OK in 62 ms
200 OK in 37 ms
Min time taken: 29 ms
Most time taken: 273 ms
Average time taken: 68 ms
<details>

##Roadmap

- [x] Time multiple requests and report min, max, and average.
- [x] Reuse connections (keep-alive) for more realistic and efficient results.
- [ ] Command-line options (URL, number of requests).
- [ ] Handle failed requests and timeouts without crashing.
- [ ] Percentiles (p50, p95).
- [ ] Send requests concurrently.