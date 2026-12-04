Implement the authorized CI gate prerequisite and action pinning fix.
Read the plan and repository rules, then add regression coverage before changing the gate.
Keep file-presence guards, require tools and targets, and provision CI separately.
Run the focused Node tests and the declared gate; record outcomes here.
Regression baseline: 36 prerequisite cases failed before the gate changes; all 37 cases now pass. Updated tool and target requirements and CI setup; next run the complete gate.
