# WorldWideView Data-Source Packages

Each subdirectory is a repo-ready source package. A package becomes a standalone private repository by copying/splitting its directory or by running `tools/materialize_source_repos.py`.

- `core/`: curated first-party global feeds and reference datasets.
- `generated/`: generated ArcGIS FeatureServer long-tail catalog (1000 packages at the current synchronization target).
- `community/`: optional mount point for independently maintained private source repositories.

The runtime recursively discovers `plugin.json`/`wwv-plugin.json` files beneath roots listed in `WWV_DATA_SOURCE_DIRS` (default `data-sources`). See `docs/data-source-ecosystem.md` for activation, update, and repository-provisioning details.
