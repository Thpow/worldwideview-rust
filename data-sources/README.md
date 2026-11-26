# WorldWideView Data-Source Packages

Each subdirectory is a repo-ready source package. A package becomes a standalone private repository by copying/splitting its directory or by running `tools/materialize_source_repos.py`.

- `core/`: curated first-party global feeds and reference datasets.
- `generated/`: generated ArcGIS FeatureServer long-tail catalog (16000 packages at the current synchronization target).
- `generated-socrata/`: live-validated Socrata geospatial datasets.
- `generated-usgs-water/`: deterministic USGS water monitoring packages by state/territory and parameter.
- `generated-opendatasoft/`: validated OpenDataSoft geospatial datasets from public portals.
- `generated-ckan-arcgis/`: CKAN-catalogued ArcGIS services discovered outside the ArcGIS Online harvest.
- `generated-ckan-open/`: validated CKAN open resources, including direct GeoJSON/CSV/JSON/KML/KMZ endpoints, supported zipped CSV/JSON/GeoJSON files, CKAN DataStore tabular APIs, and WFS services rewritten to GeoJSON requests.
- `generated-europa/`: validated data.europa.eu distributions spanning national and regional European open-data catalogs.
- `community/`: optional mount point for independently maintained private source repositories.

The runtime recursively discovers `plugin.json`/`wwv-plugin.json` files beneath roots listed in `WWV_DATA_SOURCE_DIRS` (default `data-sources`). See `docs/data-source-ecosystem.md` for activation, update, and repository-provisioning details.
