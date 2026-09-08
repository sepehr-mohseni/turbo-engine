# REST API samples

Import `turbo-engine.postman_collection.json` into Postman. Set the collection's
`base_url` variable to your server address, without a trailing slash.

- Direct `cargo run --bin turbo-rest`: defaults to `http://localhost:8080`.
- `run.sh`: defaults to `http://localhost:8090`.
- Docker Compose: defaults to `http://localhost:8090`; `REST_PORT` changes the
  published host port. The container listens on port 8090 via `PORT=8090`.
- The REST binary reads `PORT`, not `REST_PORT`.

The current REST server requires `DATABASE_URL` and a reachable PostgreSQL
database at startup, even for requests with `use_routing: false`. For example,
with your database configured in the environment or `.env`:

```bash
PORT=8080 cargo run --release --bin turbo-rest
```

Run the **1 - Core checks** folder first, then the **2 - Constraint regression
probe** folder. Postman includes assertions in each request's post-response
script; inspect **Test Results** after sending a request. The optional routing
folder needs database road data covering the supplied Tehran coordinates.
Replace those coordinates if you imported another region. Routing health only
checks service initialization, not whether usable road data exists.

## Paste individual JSON bodies

For each POST request, choose **Body → raw → JSON**. Use the complete contents
of the corresponding file. The collection JSON itself is for Import, not for
the request body. There is no authentication middleware in this REST server.

| Body file | POST endpoint | Expected result |
| --- | --- | --- |
| `01-optimize-basic.json` | `/api/v1/optimize` | HTTP 200; one route; jobs 1, 2, 3 assigned; none unassigned |
| `02-optimize-capacity.json` | `/api/v1/optimize` | HTTP 200; two vehicles used; all three jobs assigned; each vehicle carries at most 8 units |
| `03-optimize-skills.json` | `/api/v1/optimize` | HTTP 200; jobs 1 and 2 assigned; job 3 unassigned because skill 99 is unavailable |
| `04-optimize-time-window.json` | `/api/v1/optimize` | Correct behavior: job 1 starts service within `[600, 1200]`; depot return at or after 720; suspected failure in current implementation |
| `05-validate-valid.json` | `/api/v1/validate` | HTTP 200; `is_valid: true`; empty errors |
| `06-validate-duplicate-id.json` | `/api/v1/validate` | HTTP 200; `is_valid: false`; error contains `Duplicate job ID: 1` |
| `07-routing-route.json` | `/api/v1/routing/route` | With suitable road data: HTTP 200; positive distance and duration |
| `08-routing-matrix.json` | `/api/v1/routing/matrix` | With suitable road data: HTTP 200; finite 3×3 distance and duration matrices |
| `09-routing-reverse.json` | `/api/v1/routing/reverse` | With suitable road data: HTTP 200; `snapped_location` and `distance_meters` |

The collection also tests duplicate-ID rejection by `/api/v1/optimize`: that
endpoint should return HTTP 400 with `error: "InvalidInput"`.

## Exact baseline result

The first optimization body supplies a synthetic matrix, so road data and
geographic approximations cannot change the answer. Index 0 is the depot;
indexes 1–3 are the jobs. Each adjacent pair is 600 meters and 60 seconds apart.
Each job takes 60 seconds of service and requires 4 capacity units.

For the specified `NEAREST_NEIGHBOR` algorithm, check:

| Response field | Expected value |
| --- | --- |
| `output.code` | `0` |
| `output.routes[0].vehicle` | `1` |
| Job order | `1 → 2 → 3` |
| Step types | `start, job, job, job, end` |
| Step arrival times | `[0, 60, 180, 300, 540]` |
| `output.summary.distance` | `3600` meters |
| `output.summary.duration` | `360` seconds of travel |
| `output.summary.service` | `180` seconds |
| `output.summary.cost` | `360` cost units under current default costs |
| `output.unassigned` | `[]` |

The full elapsed route time is 540 seconds. The implementation's `duration`
field counts travel only, and its default cost uses travel time only.

## Request format details

- Use `/api/v1/optimize`; `/api/v1/solve` from the root README is not registered.
- Optimization wraps the problem in `input` and requires an `algorithm`.
  Validation takes just the problem object.
- Job and vehicle IDs are integers. Coordinates are `[longitude, latitude]`.
- Use job `service` and `delivery`, and vehicle `start` / `end`. The root README's
  `duration`, `demand`, and `start_location` are not the corresponding model fields.
- Time values are seconds on one shared clock. Distances are meters.
- Matrix row/column indexes are zero-based. These examples deliberately include
  `location_index`, `start_index`, and `end_index`: nearest-neighbor requires them.
- `use_routing: false` makes these solver checks use the supplied matrices.
  `use_ml: false` avoids the optional traffic-model path.
- The server deserializes `params` but does not currently apply it to the solver,
  so these examples omit it.

## Time-window regression probe

Job 1 cannot begin service before second 600. With immediate departure, the
vehicle arrives at second 60 and must wait 540 seconds; after 60 seconds of
service and 60 seconds back to the depot, it returns at second 720. Delaying
departure is also a valid way to satisfy the window.

Source inspection shows that nearest-neighbor does not check job time windows.
The Postman assertions intentionally check the constraint, so this request may
return HTTP 200 while failing its service-time and depot-return tests. Passing
the basic checks alone does not establish that all solver constraints work.

## Results to send back

Send the request name (or JSON filename), HTTP status, complete response JSON,
and any failed Postman assertions. Start with the basic, capacity, skills, and
time-window requests. If you change an algorithm or body, include that change.

These samples were checked against the local Rust request models and handlers.
JSON structure and embedded script syntax were checked locally. No live REST
responses were verified while preparing them; no server was listening on local
ports 8080 or 8090.
