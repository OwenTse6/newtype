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

Upon the implementation of a timeout system, setting it to 100 ms and running it against example.com causes the following results.

<details>

<summary>Full outputs:</summary>

```

Output 1:
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
Succeeded: 0, Failed: 20
No successful results, no stats will be displayed.

```

```

Output 2:
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
200 OK in 45 ms
200 OK in 43 ms
200 OK in 81 ms
newtype error: error sending request for url (https://example.com/).
newtype error: error sending request for url (https://example.com/).
Succeeded: 3, Failed: 17
Min time taken: 43 ms
Most time taken: 81 ms
Average time taken: 56 ms

```

NOTE: As of 12/30/2026, the print format for min, max, and average has been changed.
</details>

This correlates with the idea of reusing connection needs an initial TCP and TLS handshakes. With timeout, the handshake will be thrown away, and the next iteration has to make it again from scratch. However, initial TCP and TLS handshake will usually take more than 100 ms to make, meaning the next iteration will most likely fail too. In output 2, there were actually times where it did not timeout, which meant an initial TCP and TLS handshake was made fast enough before the timeout. However, as seen in the last two lines, there was a connection that took too long, meaning the connection was thrown away and the chain started again.

This means if you want to set a timeout, it is recommended that you set the timeout comfortably above the setup time.

## Example outputs:

| Method               | Min   | Max    | Average |
|----------------------|-------|--------|---------|
| New connection each  | 99 ms | 258 ms | 141 ms  |
| Reused client        | 29 ms | 273 ms | 68 ms   |

<details>

<summary>Full outputs:</summary>

```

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

```

```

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

```

</details>

## Roadmap

- [x] Time multiple requests and report min, max, and average.
- [x] Reuse connections (keep-alive) for more realistic and efficient results.
- [x] Command-line options (URL, number of requests).
- [x] Handle failed requests and timeouts without crashing.
- [x] Percentiles (p50, p95).
- [ ] Send requests concurrently.