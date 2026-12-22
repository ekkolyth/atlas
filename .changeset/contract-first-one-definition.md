---
"@ekkolyth/atlas": patch
---

Stop contract-first counting a TypeScript type shared across a plain `fetch` route as one definition. There, both sides import one schema that describes the JSON as sent, and a test parses the handler's real response with it; the TypeScript testing rule and the testing skill's T2 check now say the same. Step 5 now runs only the checks that work on the shape alone before building, and the producer's own tests are written while building the producer
