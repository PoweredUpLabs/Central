# Vault fixtures (tagged releases)

Each subdirectory is a vault data dir for a prior tagged release
(`vYY.MM.DDbX`). Sprint 58 (`ENG.OPS.050.201.BLD`) opens the previous fixture and
runs `check_integrity`.

CI (or the acceptance test) generates a fixture when one is missing. Commit the
`.central-fixture` marker with the vault files when cutting a real release tag.
