Work on PAULI-FIXTURES-1-GENERATOR-DENSITY-OPTION.

Read the repository rules and plan. Check the oracle generator, preserve default fixture bytes, add isolated density output, and verify the project gate. No plan or fixture data changes are authorized.

Inspected all six fixture families. The index has no generator symbols, so the generator was read directly after the required CodeGraph query. No Python tests exist in tools/oracle. The generator uses exact discrete cases; exhaustive tableau rows dominate the file, so scaling only samples cannot meet the file-level minimum. Wrote the required owner question before changing generator behavior. System Python lacks numpy; no network installation was attempted.
