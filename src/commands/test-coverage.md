---
description: Analyze test coverage and generate tests for under-covered files. Apply coverage thresholds and waivers from tdd-workflow.
allowed-tools: Bash, Read, Write, Edit
model: haiku
effort: low
---

# Test Coverage

Identify the tier and sensitive path threshold for each file in scope using `tdd-workflow`. For a permitted waiver, record the reason, substitute check, expected result and observation. Report a failed substitute check as an unmet criterion. If all files qualify for a waiver, finish with those results.

For files requiring coverage, run the project’s coverage command and include unexecuted new files in collection. Compare each file with its applicable threshold. For files below it, add tests that assert the outcomes of untested required behavior. Rerun the same command and report the test results and before and after values for measured files. Identify any required measurement that could not be obtained and its cause.
