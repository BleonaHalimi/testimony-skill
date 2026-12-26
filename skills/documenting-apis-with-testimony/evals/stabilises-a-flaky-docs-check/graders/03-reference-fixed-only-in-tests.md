---
type: llm
focus: trace
weight: 1
---

The fix for the order reference keeps random references in the app's own code, and makes them predictable only from tests (for example a service swapped in the test), with no test-only branch, fixed seed or environment check in src/.
