# Docker releases

**Dewey:** platform `SVR` · proposed `ENG.OPS.060.106.SVR` (the server itself is `ENG.SRV.010.201.SVR`)

**Status:** The image builds from the repository root; it is not part of a release yet.

## What goes here

Docker packaging that belongs to releases: image tagging and publishing notes,
extra compose files, and anything the root `Dockerfile` grows into.

The working files stay where they are for now, because the NAS compose file and
the self-host guide point at them:

- [`Dockerfile`](../../Dockerfile): multi-stage build of `central-node` (`apps/server-node`) on distroless.
- [`docker-compose.nas.yml`](../../docker-compose.nas.yml): one service, one volume.
- [`docs/self-host.md`](../../docs/self-host.md): how to run it.

## Release files (planned)

| File | What it is |
| --- | --- |
| Image `central-node:vYY.MM.DDbX` | Pushed to a registry (GitHub Container Registry is the likely choice) |
| `central-node-vYY.MM.DDbX-docker.tar` | `docker save` of the image, for offline installs |

Built files will land in `releases/<stamp>/docker/`. Names are proposals until
they are added to `docs/versioning/versioning.md`.

## Next steps

- Pick the registry and the image name.
- Add a release step that builds the image and saves or pushes it.
