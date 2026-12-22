Implement Java jar native packaging and Maven workflow within the assigned scope.
Read the repository plan and existing Java binding before changing code.
Add focused loader, metadata and workflow checks, then run the offline project gate.
The baseline loader test fails because its error omits the platform; implement platform resources and cleanup next.
Implemented native extraction with an unload-before-delete shutdown hook; added Maven metadata and offline jar replay scripts.
