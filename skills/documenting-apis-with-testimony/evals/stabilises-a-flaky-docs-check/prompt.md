---
tags: [testimony]
max_turns: 30
timeout_seconds: 900
allowed_tools: [Read, Glob, Grep, Skill, Write, Edit]
---

our laravel rust shop uses testimony for the api docs and `cargo testimony check` fails in CI on like every other run, nobody changed the api. i pasted the check output and the two handlers. can you fix it so the check stops failing? write what you'd change (code + why) to answer.md

Input files: check-output.txt, orders.rs, password_resets.rs
