Work on PAULI-FIXTURES-1-GENERATOR-DENSITY-OPTION.

Read the repository rules and plan. Check the oracle generator, preserve default fixture bytes, add isolated density output, and verify the project gate. No plan or fixture data changes are authorized.

Inspected all six fixture families. The index has no generator symbols, so the generator was read directly after the required CodeGraph query. No Python tests exist in tools/oracle. The generator uses exact discrete cases; exhaustive tableau rows dominate the file, so scaling only samples cannot meet the file-level minimum. Wrote the required owner question before changing generator behavior. System Python lacks numpy; no network installation was attempted.

The generator has no continuous grids and uses exact comparisons. The tableau family combines 11,544 exhaustive cases with 568 sampled valid and 144 mutated cases. Scaling sampled counts tenfold produces 18,664 rows, short of the specified 61,280-row minimum. NEEDS_OWNER.json records two interpretations; no generator or fixture changes were made. The current Python lacks numpy, so real oracle regeneration cannot run. The project gate is running.

Validation: nice -n 10 tools/gate.sh exited 0 with final line GATE GREEN. Work is paused for the density interpretation recorded in NEEDS_OWNER.json.
