# app

Composition root. Session owns connection, inventory and enrollment coordination. It excludes conflicting operations until the matching enrollment worker has stopped, re-reads status on completion, and requires acknowledgement of an unexpected profile. No worker implementation, daemon operations or GUI yet. Inventory errors remain isolated.
